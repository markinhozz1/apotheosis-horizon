//! Apotheosis Adventure Phase 2 (v0.3.0) for Horizon.

mod bosses;
mod commands;
mod enchanting;
mod items;
mod persist;
mod spawner_garden_potion;
mod tables;
mod tier_screen;
mod worldgen;

use apotheosis_core::{ApothEnchant, GearKind, Rng, WorldTier};
use mod_api::{
    AnvilUpdateEvent, BlockDropsEvent, ClientHost, ClientTickPostEvent, EnchantmentLevelSetEvent,
    FinalizeSpawnEvent, Flow, Hooks, Host, HostSide, ItemTooltipEvent, LevelHost, LevelLoadEvent,
    LevelUnloadEvent, LivingDamagePreEvent, LivingEquipmentChangeEvent, LivingIncomingDamageEvent,
    LootDropsEvent, MobDiedEvent, OnEquipEvent, PlayerBreakSpeedEvent, PlayerLoggedInEvent,
    PlayerLoggedOutEvent, RegisterCommandsEvent, Registrar, RegistrationContext,
    RightClickBlockEvent, RunModCommandEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent, ServerHost, ServerTickEvent,
    ServerTickPhase, SpawnerActiveEvent,
};
use persist::{
    arrow_of, crit_of, current_tier, damage_reduction_of, defense_of, load_progression,
    load_regions, load_world_tier, mining_of, read_apoth_enchants, read_gear, remember_slot,
    reset_world_state, weapon_of,
};
use tables::{
    AugmentingMenu, AugmentingTable, FullReforgeMenu, FullReforgeTable, GemCuttingMenu,
    GemCuttingTable, ReforgeMenu, ReforgeTable, SalvageMenu, SalvageTable,
};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let salvage_ty = r
            .block_entity_type("salvaging_table")
            .blocks(&["salvaging_table"])
            .build();
        let simple_reforge_ty = r
            .block_entity_type("simple_reforging_table")
            .blocks(&["simple_reforging_table"])
            .build();
        let full_reforge_ty = r
            .block_entity_type("reforging_table")
            .blocks(&["reforging_table"])
            .build();
        let gem_cut_ty = r
            .block_entity_type("gem_cutting_table")
            .blocks(&["gem_cutting_table"])
            .build();
        let augment_ty = r
            .block_entity_type("augmenting_table")
            .blocks(&["augmenting_table"])
            .build();

        let _ = r.block_entity_part(&salvage_ty, SalvageTable);
        let _ = r.block_entity_part(&simple_reforge_ty, ReforgeTable);
        let _ = r.block_entity_part(&full_reforge_ty, FullReforgeTable);
        let _ = r.block_entity_part(&gem_cut_ty, GemCuttingTable);
        let _ = r.block_entity_part(&augment_ty, AugmentingTable);

        r.menu_part(tables::SALVAGE_MENU, SalvageMenu);
        r.menu_part(tables::REFORGE_MENU, ReforgeMenu);
        r.menu_part(tables::FULL_REFORGE_MENU, FullReforgeMenu);
        r.menu_part(tables::GEM_CUT_MENU, GemCuttingMenu);
        r.menu_part(tables::AUGMENT_MENU, AugmentingMenu);

        let library_ty = r
            .block_entity_type("library_of_alexandria")
            .blocks(&["library_of_alexandria"])
            .build();
        let _ = r.block_entity_part(&library_ty, enchanting::LibraryTable);
        r.menu_part(enchanting::LIBRARY_MENU, enchanting::LibraryMenu);

        // Register block containers so right-clicking each station opens its custom menu
        // and supports hopper I/O routing.
        for (block_id, menu_id, slots, inputs, outputs) in [
            (
                tables::SALVAGE_BLOCK,
                tables::SALVAGE_MENU,
                5usize,
                vec![0usize],
                vec![1usize, 2, 3, 4],
            ),
            (
                tables::REFORGE_BLOCK,
                tables::REFORGE_MENU,
                4usize,
                vec![0usize, 1, 2, 3],
                vec![],
            ),
            (
                tables::FULL_REFORGE_BLOCK,
                tables::FULL_REFORGE_MENU,
                4usize,
                vec![0usize, 1, 2, 3],
                vec![],
            ),
            (
                tables::GEM_CUT_BLOCK,
                tables::GEM_CUT_MENU,
                5usize,
                vec![0usize, 1, 2, 3],
                vec![4usize],
            ),
            (
                tables::AUGMENT_BLOCK,
                tables::AUGMENT_MENU,
                2usize,
                vec![0usize, 1],
                vec![],
            ),
            (
                enchanting::LIBRARY_BLOCK,
                enchanting::LIBRARY_MENU,
                2usize,
                vec![0usize, 1],
                vec![],
            ),
        ] {
            let key = r.block_key(block_id);
            let all_slots: Vec<usize> = (0..slots).collect();
            r.block_container(
                &key,
                mod_api::ModContainer {
                    slots,
                    faces: std::array::from_fn(|_| all_slots.clone()),
                    inputs,
                    outputs,
                    menu: Some(menu_id.to_owned()),
                },
            );
        }
        for (shelf_id, power) in enchanting::SHELF_BLOCKS {
            let key = r.block_key(&format!("apotheosis:{shelf_id}"));
            let _ = r.block_part(key, enchanting::EnchantShelfPart(power));
        }
        spawner_garden_potion::set_spawner_item_key(r.item_key("minecraft:spawner"));
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        commands::register(event);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        commands::run(host, event)
    }

    fn level_load(&self, host: &mut dyn ServerHost, _event: &mut LevelLoadEvent<'_>) {
        let tier = load_world_tier(host);
        let prog = load_progression(host);
        load_regions(host);
        spawner_garden_potion::load_spawners(host);
        persist::log_info(
            host,
            &format!(
                "loaded world tier {} (bosses={}, mobs={})",
                tier.display_name(),
                prog.bosses_killed,
                prog.mobs_killed
            ),
        );
    }

    fn level_unload(&self, host: &mut dyn ServerHost, _event: &mut LevelUnloadEvent<'_>) {
        persist::clear_entity_caches();
        let players = host.players().server_players();
        if players.is_empty() {
            reset_world_state();
            spawner_garden_potion::clear_spawners();
        }
        for player in players {
            refresh_player_equipment(host, player.uuid());
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(
            event.phase,
            ServerTickPhase::ServerTickEnd {
                world_running: true
            }
        ) {
            return;
        }
        bosses::tick_bosses(host);
        tier_screen::server_tick(host);
        worldgen::tick_world_exploration(host);
        spawner_garden_potion::tick_potion_charms(host);
        spawner_garden_potion::tick_garden_growth(host);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        tier_screen::client_tick(host);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        tier_screen::render(host, event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        tier_screen::mouse_pressed(host, event)
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        tier_screen::key_pressed(host, event)
    }

    fn finalize_spawn(&self, host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
        bosses::handle_finalize_spawn(host, event);
        Flow::Continue
    }

    fn mob_died(&self, host: &mut dyn ServerHost, event: &mut MobDiedEvent<'_>) {
        bosses::handle_mob_died(host, event);
    }

    fn enchantment_level_set(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EnchantmentLevelSetEvent<'_>,
    ) {
        enchanting::handle_enchantment_level_set(host, event);
    }

    fn anvil_update(&self, host: HostSide, event: &mut AnvilUpdateEvent<'_>) -> Flow {
        enchanting::handle_anvil_update(host, event)
    }

    fn spawner_active(&self, host: &dyn Host, event: &mut SpawnerActiveEvent<'_>) {
        spawner_garden_potion::handle_spawner_active(host, event);
    }

    fn right_click_block(
        &self,
        host: HostSide,
        event: &mut RightClickBlockEvent<'_>,
    ) -> Flow {
        match host {
            HostSide::Server(server) => spawner_garden_potion::handle_right_click_block(server, event),
            HostSide::Client(_) => Flow::Continue,
        }
    }

    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        spawner_garden_potion::handle_block_drops(level, event);
        Flow::Continue
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        for (line, color) in items::tooltip_lines(host, event.stack) {
            event
                .lines
                .push((mod_api::Text::literal(line), 0xFF00_0000 | color));
        }
    }

    fn living_incoming_damage(
        &self,
        _level: &mut dyn mod_api::LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let mut damage = event.container.new_damage();
        if !damage.is_finite() {
            return Flow::Continue;
        }
        let mut crit_chance = 0.0f32;
        let mut crit_damage = 0.0f32;
        if let Some(weapon) = event.weapon {
            if let Some(gear) = read_gear(weapon) {
                damage += gear.damage_bonus() + gear.arrow_damage_bonus();
                crit_chance = gear.crit_chance();
                crit_damage = gear.crit_damage();
            }
            let enchs = read_apoth_enchants(weapon);
            let fury = enchs.level(ApothEnchant::BerserkersFury);
            if fury > 0 {
                damage += fury as f32 * 1.5;
            }
        } else if event.source.causing > 0 {
            let attacker = event.source.causing as u32;
            damage += weapon_of(attacker) + arrow_of(attacker);
            let (cc, cd) = crit_of(attacker);
            crit_chance = cc;
            crit_damage = cd;
        }
        if crit_chance > 0.0 && roll_combat_chance(crit_chance / 100.0) {
            let mult = 1.5 + (crit_damage / 100.0);
            damage *= mult;
        }
        if event.kind == "minecraft:player"
            && event.source.causing > 0
            && event.source.causing != event.entity
            && !persist::is_player_entity(event.source.causing as u32)
        {
            damage *= current_tier().mob_damage_scale();
        }
        if damage.is_finite() {
            event.container.set_new_damage(damage.max(0.0));
        }
        Flow::Continue
    }

    fn living_damage_pre(
        &self,
        _level: &mut dyn mod_api::LevelRandomHost,
        event: &mut LivingDamagePreEvent<'_>,
    ) {
        if event.entity < 0 {
            return;
        }
        let id = event.entity as u32;
        let defense = defense_of(id);
        let dr = damage_reduction_of(id);
        if defense <= 0.0 && dr <= 0.0 {
            return;
        }
        let mut reduced = (event.container.new_damage() - defense * 0.35).max(0.0);
        if dr > 0.0 {
            reduced *= 1.0 - (dr / 100.0).clamp(0.0, 0.5);
        }
        if reduced.is_finite() {
            event.container.set_new_damage(reduced.max(0.0));
        }
    }

    fn player_break_speed(&self, host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        let bonus = match host {
            HostSide::Server(server) => mining_from_player(server, event.player),
            HostSide::Client(_) => mining_of(event.player),
        };
        if bonus > 0.0 && event.new_speed.is_finite() {
            event.new_speed *= 1.0 + bonus * 0.15;
        }
        Flow::Continue
    }

    fn living_equipment_change(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LivingEquipmentChangeEvent<'_>,
    ) {
        if event.kind == "minecraft:player" {
            persist::remember_player(event.entity);
            for player in host.players().server_players() {
                if player.entity().id() == event.entity {
                    persist::remember_player_uuid(player.uuid(), event.entity);
                    break;
                }
            }
        }
        let gear = event.to.and_then(read_gear);
        remember_slot(event.entity, event.slot, gear.as_ref());
    }

    fn on_equip(&self, host: &mut dyn ServerHost, event: &mut OnEquipEvent<'_>) {
        let Some(player) = host.acting_player() else {
            return;
        };
        let entity = player.entity().id();
        persist::remember_player_uuid(player.uuid(), entity);
        let gear = event.new.and_then(read_gear);
        remember_slot(entity, event.slot, gear.as_ref());
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        refresh_player_equipment(host, event.player);
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        persist::forget_player_uuid(event.player);
    }

    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        let seed = loot_seed(event);
        bosses::handle_loot_drops(host, event, seed, roll_loot_equipment);
    }
}

pub(crate) fn refresh_player_equipment(host: &dyn ServerHost, uuid: u128) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    let entity = player.entity().id();
    persist::remember_player_uuid(uuid, entity);

    let mut mainhand = host
        .living(player.entity())
        .and_then(|living| living.hand_item(host, mod_api::Hand::Main))
        .and_then(|stack| read_gear(&stack));

    let Some(slots) = player.inventory_slots(host) else {
        persist::remember_slot(entity, "mainhand", mainhand.as_ref());
        return;
    };
    let selected = player.selected_slot(host);
    let mut feet = None;
    let mut legs = None;
    let mut chest = None;
    let mut head = None;
    let mut offhand = None;
    for (slot, stack) in slots {
        if selected == Some(slot as usize) {
            mainhand = read_gear(&stack);
            continue;
        }
        let gear = read_gear(&stack);
        match slot {
            36 => feet = gear,
            37 => legs = gear,
            38 => chest = gear,
            39 => head = gear,
            40 => offhand = gear,
            _ => {}
        }
    }
    persist::remember_slot(entity, "mainhand", mainhand.as_ref());
    persist::remember_slot(entity, "offhand", offhand.as_ref());
    persist::remember_slot(entity, "feet", feet.as_ref());
    persist::remember_slot(entity, "legs", legs.as_ref());
    persist::remember_slot(entity, "chest", chest.as_ref());
    persist::remember_slot(entity, "head", head.as_ref());
}

fn mining_from_player(host: &dyn ServerHost, entity: u32) -> f32 {
    for player in host.players().server_players() {
        if player.entity().id() == entity {
            if let Some(living) = host.living(player.entity())
                && let Some(stack) = living.hand_item(host, mod_api::Hand::Main)
            {
                let mut total = read_gear(&stack).map(|g| g.mining_bonus()).unwrap_or(0.0);
                let fervor = read_apoth_enchants(&stack).level(ApothEnchant::MinersFervor);
                if fervor > 0 {
                    total += fervor as f32 * 1.4;
                }
                return total;
            }
            return mining_of(entity);
        }
    }
    mining_of(entity)
}

fn roll_combat_chance(prob: f32) -> bool {
    use std::cell::Cell;
    thread_local! {
        static HIT_SEQ: Cell<u64> = const { Cell::new(0x517C_C1B7_2722_0A95) };
    }
    let seed = HIT_SEQ.with(|c| {
        let next = c.get().wrapping_add(0x9E37_79B9_7F4A_7C15);
        c.set(next);
        next
    });
    let mut rng = Rng::new(seed);
    rng.chance(prob)
}

fn roll_loot_equipment(tier: WorldTier, rng: &mut Rng) -> (&'static str, GearKind) {
    let use_netherite = tier == WorldTier::Pinnacle && rng.chance(0.35);
    let use_diamond = !use_netherite
        && match tier {
            WorldTier::Haven => false,
            WorldTier::Frontier => rng.chance(0.15),
            WorldTier::Ascent => rng.chance(0.45),
            WorldTier::Summit => rng.chance(0.75),
            WorldTier::Pinnacle => true,
        };
    match rng.next_bounded(11) {
        0 => (
            if use_netherite {
                "minecraft:netherite_sword"
            } else if use_diamond {
                "minecraft:diamond_sword"
            } else {
                "minecraft:iron_sword"
            },
            GearKind::Weapon,
        ),
        1 => ("minecraft:bow", GearKind::Ranged),
        2 => ("minecraft:crossbow", GearKind::Ranged),
        3 => ("minecraft:shield", GearKind::Shield),
        4 => (
            if use_netherite {
                "minecraft:netherite_helmet"
            } else if use_diamond {
                "minecraft:diamond_helmet"
            } else {
                "minecraft:iron_helmet"
            },
            GearKind::Armor,
        ),
        5 => (
            if use_netherite {
                "minecraft:netherite_chestplate"
            } else if use_diamond {
                "minecraft:diamond_chestplate"
            } else {
                "minecraft:iron_chestplate"
            },
            GearKind::Armor,
        ),
        6 => (
            if use_netherite {
                "minecraft:netherite_leggings"
            } else if use_diamond {
                "minecraft:diamond_leggings"
            } else {
                "minecraft:iron_leggings"
            },
            GearKind::Armor,
        ),
        7 => (
            if use_netherite {
                "minecraft:netherite_boots"
            } else if use_diamond {
                "minecraft:diamond_boots"
            } else {
                "minecraft:iron_boots"
            },
            GearKind::Armor,
        ),
        8 => (
            if use_netherite {
                "minecraft:netherite_pickaxe"
            } else if use_diamond {
                "minecraft:diamond_pickaxe"
            } else {
                "minecraft:iron_pickaxe"
            },
            GearKind::Tool,
        ),
        9 => (
            if use_netherite {
                "minecraft:netherite_axe"
            } else if use_diamond {
                "minecraft:diamond_axe"
            } else {
                "minecraft:iron_axe"
            },
            GearKind::Tool,
        ),
        _ => (
            if use_netherite {
                "minecraft:netherite_shovel"
            } else if use_diamond {
                "minecraft:diamond_shovel"
            } else {
                "minecraft:iron_shovel"
            },
            GearKind::Tool,
        ),
    }
}

#[cfg(test)]
mod tests;

fn loot_seed(event: &LootDropsEvent<'_>) -> u64 {
    use std::cell::Cell;
    thread_local! {
        static LOOT_SEQ: Cell<u64> = const { Cell::new(1) };
    }
    let seq = LOOT_SEQ.with(|c| {
        let next = c.get().wrapping_add(1);
        c.set(next);
        next
    });
    let [x, y, z] = event.context.origin;
    (x.to_bits())
        ^ y.to_bits().rotate_left(13)
        ^ z.to_bits().rotate_left(29)
        ^ seq.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ current_tier().index() as u64
}
