use crate::items::{affix_stack, gem_stack, make_stack};
use crate::persist::{
    current_progression, current_tier, save_progression,
};
use apotheosis_core::{
    GearKind, GemKind, Rng, WorldTier, boss_tag, chest_loot_bonus_chance,
    is_boss_eligible_mob, parse_boss_tag, roll_boss,
};
use mod_api::{
    EquipmentSlot, FinalizeSpawnEvent, Host, Identifier, LootDropsEvent, MobDiedEvent, ServerHost,
    Text,
};
use std::cell::{Cell, RefCell};

thread_local! {
    static BOSS_SEQ: Cell<u64> = const { Cell::new(1) };
    static BOSS_COOLDOWN_TICKS: Cell<u32> = const { Cell::new(0) };
    static PENDING_ANNOUNCE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn tick_bosses(host: &mut dyn ServerHost) {
    BOSS_COOLDOWN_TICKS.with(|c| {
        let v = c.get();
        if v > 0 {
            c.set(v - 1);
        }
    });
    let msgs: Vec<String> = PENDING_ANNOUNCE.with(|q| q.borrow_mut().drain(..).collect());
    for msg in msgs {
        let _ = host.messages().broadcast(Text::literal(msg));
    }
}

pub fn handle_finalize_spawn(host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) {
    if !is_boss_eligible_mob(event.kind) {
        return;
    }
    let on_cooldown = BOSS_COOLDOWN_TICKS.with(|c| c.get() > 0);
    if on_cooldown {
        return;
    }
    let tier = current_tier();
    let seq = BOSS_SEQ.with(|c| {
        let next = c.get().wrapping_add(1);
        c.set(next);
        next
    });
    let [x, y, z] = event.pos;
    let seed = x.to_bits()
        ^ y.to_bits().rotate_left(11)
        ^ z.to_bits().rotate_left(23)
        ^ seq.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut rng = Rng::new(seed);
    if !rng.chance(tier.boss_spawn_chance()) {
        return;
    }

    // 45-second cooldown between natural boss spawns so the world feels paced.
    BOSS_COOLDOWN_TICKS.with(|c| c.set(900));

    let boss = roll_boss(tier, &mut rng);
    let _ = event
        .edits
        .set_custom_name(event.mob, Some(Text::literal(boss.name.clone())));
    let _ = event.edits.add_tag(event.mob, boss_tag(boss.rarity));

    if let Ok(id) = Identifier::parse("minecraft:max_health") {
        let _ = event.edits.set_attribute_base(event.mob, &id, boss.max_health);
    }
    if let Ok(id) = Identifier::parse("minecraft:attack_damage") {
        let _ = event
            .edits
            .set_attribute_base(event.mob, &id, boss.attack_damage);
    }
    if let Ok(id) = Identifier::parse("minecraft:armor") {
        let _ = event.edits.set_attribute_base(event.mob, &id, boss.armor);
    }
    if let Ok(id) = Identifier::parse("minecraft:knockback_resistance") {
        let _ = event
            .edits
            .set_attribute_base(event.mob, &id, boss.knockback_res);
    }

    if let Some(mut weapon) = make_stack(host, boss.weapon_id, 1) {
        let _ = affix_stack(&mut weapon, GearKind::Weapon, boss.rarity, seed ^ 1);
        let _ = event
            .edits
            .set_equipment(event.mob, EquipmentSlot::MainHand, Some(weapon));
    }
    for (slot, item_id, salt) in [
        (EquipmentSlot::Head, boss.helmet_id, 2u64),
        (EquipmentSlot::Chest, boss.chest_id, 3u64),
        (EquipmentSlot::Legs, boss.legs_id, 4u64),
        (EquipmentSlot::Feet, boss.boots_id, 5u64),
    ] {
        if let Some(mut piece) = make_stack(host, item_id, 1) {
            let _ = affix_stack(&mut piece, GearKind::Armor, boss.rarity, seed ^ salt);
            let _ = event.edits.set_equipment(event.mob, slot, Some(piece));
        }
    }

    PENDING_ANNOUNCE.with(|q| {
        q.borrow_mut().push(format!(
            "[Apotheosis] Boss Invader {} appeared near [{}, {}, {}]!",
            boss.name, x as i32, y as i32, z as i32
        ));
    });
}

pub fn handle_mob_died(host: &mut dyn ServerHost, event: &mut MobDiedEvent<'_>) {
    if event.killer == 0 {
        return;
    }
    let mut prog = current_progression();
    let prev_best = prog.highest_unlocked();
    let mut changed = false;

    if is_boss_eligible_mob(event.kind) || event.kind == "minecraft:blaze" || event.kind == "minecraft:creeper" || event.kind == "minecraft:enderman" {
        prog.mobs_killed = prog.mobs_killed.saturating_add(1);
        changed = true;
    }
    if event.kind == "minecraft:wither" && !prog.wither_killed {
        prog.wither_killed = true;
        changed = true;
    }
    if event.kind == "minecraft:ender_dragon" && !prog.dragon_killed {
        prog.dragon_killed = true;
        changed = true;
    }

    if let Some(entity) = host.entity(event.entity)
        && let Some(tags) = entity.tags(host)
        && tags.iter().any(|t| parse_boss_tag(t).is_some())
    {
        prog.bosses_killed = prog.bosses_killed.saturating_add(1);
        changed = true;
    }

    if !changed {
        return;
    }
    let _ = save_progression(host, prog);
    let new_best = prog.highest_unlocked();
    if new_best > prev_best {
        let _ = host.messages().broadcast(Text::literal(format!(
            "[Apotheosis] World Tier unlocked: {}! Use /apotheosis menu to activate it.",
            new_best.display_name()
        )));
    }
}

pub fn handle_loot_drops(
    host: &mut dyn ServerHost,
    event: &mut LootDropsEvent<'_>,
    seed: u64,
    roll_equip: fn(WorldTier, &mut Rng) -> (&'static str, GearKind),
) {
    if event.context.used {
        return;
    }
    let tier = current_tier();
    let mut rng = Rng::new(seed);

    // 1) Structure / Dungeon Chest Loot Injection
    let table_id = event.context.table;
    let chest_chance = chest_loot_bonus_chance(table_id, tier);
    if chest_chance > 0.0 && event.context.entity.is_none() {
        if rng.chance(chest_chance) {
            let rarity = tier.roll_rarity(rng.next_f32());
            match rng.next_bounded(4) {
                0 => {
                    let kind = GemKind::ALL[rng.next_bounded(GemKind::ALL.len() as u64) as usize];
                    if let Some(st) = gem_stack(host, kind, rarity) {
                        event.drops.push(st);
                    }
                }
                1 => {
                    let sigil = match rng.next_bounded(4) {
                        0 => "apotheosis:sigil_of_rebirth",
                        1 => "apotheosis:sigil_of_socketing",
                        2 => "apotheosis:sigil_of_withdrawal",
                        _ => "apotheosis:sigil_of_enhancement",
                    };
                    if let Some(st) = make_stack(host, sigil, 1) {
                        event.drops.push(st);
                    }
                }
                2 => {
                    if let Some(st) = make_stack(host, rarity.material_id(), 2) {
                        event.drops.push(st);
                    }
                }
                _ => {
                    let (item, gear_kind) = roll_equip(tier, &mut rng);
                    if let Some(mut st) = make_stack(host, item, 1)
                        && affix_stack(&mut st, gear_kind, rarity, seed ^ 0xC4E5)
                    {
                        event.drops.push(st);
                    }
                }
            }
        }
        return;
    }

    // 2) Entity drops: check if this entity is an Apotheotic Boss for guaranteed loot!
    let Some((entity_id, _)) = event.context.entity else {
        return;
    };
    if let Some(entity) = host.entity(entity_id)
        && let Some(tags) = entity.tags(host)
        && let Some(boss_rarity) = tags.iter().find_map(|t| parse_boss_tag(t))
    {
        let (item, gear_kind) = roll_equip(tier, &mut rng);
        if let Some(mut stack) = make_stack(host, item, 1)
            && affix_stack(&mut stack, gear_kind, boss_rarity, seed ^ 0xB055)
        {
            event.drops.push(stack);
        }
        let gem_kind = GemKind::ALL[rng.next_bounded(GemKind::ALL.len() as u64) as usize];
        if let Some(gem) = gem_stack(host, gem_kind, boss_rarity) {
            event.drops.push(gem);
        }
        if let Some(mat) = make_stack(host, boss_rarity.material_id(), 2) {
            event.drops.push(mat);
        }
        return;
    }

    // 3) Standard mob drop scaled by World Tier
    if !rng.chance(tier.loot_chance()) {
        return;
    }
    let rarity = tier.roll_rarity(rng.next_f32());
    if rng.chance(0.35) {
        let kind = GemKind::ALL[rng.next_bounded(GemKind::ALL.len() as u64) as usize];
        if let Some(stack) = gem_stack(host, kind, rarity) {
            event.drops.push(stack);
        }
        return;
    }
    let (item, gear_kind) = roll_equip(tier, &mut rng);
    if let Some(mut stack) = make_stack(host, item, 1)
        && affix_stack(&mut stack, gear_kind, rarity, seed)
    {
        event.drops.push(stack);
    }
}
