use crate::items::count_item;
use crate::persist::{
    item_id, log_warn, read_apoth_enchants, read_gear, write_apoth_enchants, write_gear,
};
use apotheosis_core::{
    EnchantTableStats, GearKind, Rng, roll_apoth_enchant, shelf_spec_for_block,
};
use mod_api::{
    AnvilUpdateEvent, BlockEntityPart, BlockPart, EnchantPowerBonusEvent,
    EnchantmentLevelSetEvent, Flow, Host, HostSide, LevelRef, MenuButtonEvent, MenuContainer,
    MenuPart, MenuSlotRulesEvent, Screen, ScreenClickEvent, ScreenDrawEvent, ScreenEvent,
    ServerHost, Text,
};
use std::cell::Cell;

pub const LIBRARY_BLOCK: &str = "apotheosis:library_of_alexandria";
pub const LIBRARY_MENU: &str = "apotheosis:library_of_alexandria";
const IMBUE_BUTTON: i32 = 10;

pub const SHELF_BLOCKS: [(&str, f32); 8] = [
    ("hellshelf", 1.5),
    ("blazing_hellshelf", 2.5),
    ("seashelf", 1.5),
    ("crystal_seashelf", 2.5),
    ("endshelf", 3.5),
    ("draconic_endshelf", 5.0),
    ("melonshelf", 1.0),
    ("beeshelf", 1.5),
];

pub struct EnchantShelfPart(pub f32);

#[mod_api::horizon_part]
impl BlockPart for EnchantShelfPart {
    fn enchant_power_bonus(&self, _host: &dyn Host, event: &mut EnchantPowerBonusEvent) {
        event.power = self.0;
    }
}

pub struct LibraryMenu;
pub struct LibraryTable;

#[mod_api::horizon_part]
impl MenuPart for LibraryMenu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != LIBRARY_MENU || event.container != MenuContainer::Main {
            return;
        }
        let id = item_id(host, event.stack);
        match event.slot {
            0 => {
                event.may_place = GearKind::try_from_item_id(&id).is_some()
                    || id == "minecraft:book"
                    || id == "minecraft:enchanted_book";
                event.max_stack = 1;
            }
            1 => {
                event.may_place = id == "minecraft:lapis_lazuli";
            }
            _ => {}
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for LibraryTable {}

#[mod_api::horizon_part]
impl BlockEntityPart for LibraryTable {
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != LIBRARY_BLOCK {
            return None;
        }
        #[allow(clippy::needless_update)]
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots: vec![
                Some([36.0, 35.0]), // Gear or Book
                Some([68.0, 35.0]), // Lapis Lazuli
            ],
            inventory_y: 84.0,
            inventory_x: 8.0,
            own_labels: false,
            own_background: false,
            recipe_book: None,
            recipe_book_toggle: None,
            ..Screen::default()
        })
    }

    fn screen_draw(&self, _host: &dyn mod_api::ClientHost, event: &mut ScreenDrawEvent<'_>) {
        if event.block != LIBRARY_BLOCK {
            return;
        }
        let [ox, oy] = event.origin;
        event
            .draw
            .fill([ox + 101.0, oy + 34.0, 58.0, 16.0], 0xFF281840);
        event
            .draw
            .fill([ox + 102.0, oy + 35.0, 56.0, 14.0], 0xFF6B32A3);
        event
            .draw
            .text("Imbue", [ox + 115.0, oy + 38.0], 0xFFFFFFFF, true);
    }

    fn screen_click(
        &self,
        _host: &dyn mod_api::ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.block != LIBRARY_BLOCK {
            return None;
        }
        if event.at[0] >= 102.0
            && event.at[1] >= 35.0
            && event.at[0] < 158.0
            && event.at[1] < 49.0
        {
            Some(IMBUE_BUTTON)
        } else {
            None
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if event.context.id != IMBUE_BUTTON {
            return;
        }
        if let Err(reason) = run_library_imbue(host, event) {
            if let Some(player) = host.player(event.context.player) {
                let _ = player.tell(host, Text::literal(reason));
            } else {
                log_warn(host, &reason);
            }
        }
    }
}

fn run_library_imbue(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) -> Result<(), String> {
    let mut target = event
        .entity
        .items
        .first()
        .and_then(|s| s.clone())
        .ok_or_else(|| "Place equipment or a book in the left slot.".to_owned())?;
    let lapis = event
        .entity
        .items
        .get(1)
        .and_then(|s| s.as_ref())
        .map(|s| count_item(host, s, "minecraft:lapis_lazuli"))
        .unwrap_or(0);
    if lapis < 3 {
        return Err("Need at least 3 Lapis Lazuli to imbue an Apotheosis enchantment.".to_owned());
    }
    let player = host
        .player(event.context.player)
        .ok_or_else(|| "Player unavailable.".to_owned())?;
    let xp = player.experience(host).map(|i| i.level).unwrap_or(0);
    if xp < 5 {
        return Err("Need at least 5 experience levels to imbue.".to_owned());
    }

    let stats = if let Some(level) = player.level(host)
        && let Some([px, py, pz]) = player.entity().position(host)
    {
        scan_table_stats(host, level, [px as i32, py as i32, pz as i32])
    } else {
        EnchantTableStats {
            eterna: 20.0,
            quanta: 15.0,
            arcana: 15.0,
        }
    };

    let id = item_id(host, &target);
    let kind = GearKind::try_from_item_id(&id);
    let mut rng = Rng::new(next_ench_seed(event.context.player));
    let (ench, lvl) = roll_apoth_enchant(kind, stats, &mut rng);

    let mut existing = read_apoth_enchants(&target);
    existing.add_or_upgrade(ench, lvl);
    if !write_apoth_enchants(&mut target, &existing) {
        return Err("Could not write enchantment data onto the item.".to_owned());
    }
    if !player.give_levels(host, -5) {
        return Err("Could not deduct experience levels.".to_owned());
    }
    if let Some(slot) = event.entity.items.get_mut(1)
        && let Some(st) = slot.as_mut()
    {
        if st.count() <= 3 {
            *slot = None;
        } else {
            let _ = st.set_count(st.count() - 3);
        }
    }
    if let Some(slot) = event.entity.items.get_mut(0) {
        *slot = Some(target);
    }
    let _ = player.tell(
        host,
        Text::literal(format!(
            "[Apotheosis] Imbued {} (level {})!",
            ench.display_name(),
            existing.level(ench)
        )),
    );
    Ok(())
}

pub fn scan_table_stats(host: &dyn ServerHost, level: LevelRef, center: [i32; 3]) -> EnchantTableStats {
    let mut block_ids: Vec<String> = Vec::new();
    for dy in 0..=1 {
        for dx in -2i32..=2 {
            for dz in -2i32..=2 {
                if dx.abs() < 2 && dz.abs() < 2 {
                    continue;
                }
                let pos = [center[0] + dx, center[1] + dy, center[2] + dz];
                if let Some(state) = level.block_state(host, pos) {
                    let id = state.block().id(host);
                    if shelf_spec_for_block(&id).is_some() {
                        block_ids.push(id);
                    }
                }
            }
        }
    }
    let refs: Vec<&str> = block_ids.iter().map(String::as_str).collect();
    EnchantTableStats::from_blocks(refs)
}

pub fn handle_enchantment_level_set(
    host: &mut dyn ServerHost,
    event: &mut EnchantmentLevelSetEvent<'_>,
) {
    let Some(player) = host.player(event.offer.player) else {
        return;
    };
    let Some(level) = player.level(host) else {
        return;
    };
    let stats = scan_table_stats(host, level, event.pos);
    let row = event.offer.row.max(0) as usize;
    event.level = stats.offer_level(row, event.level);
}

pub fn handle_anvil_update(_host: HostSide, event: &mut AnvilUpdateEvent<'_>) -> Flow {
    let left_gear = read_gear(&event.update.left);
    let left_enchs = read_apoth_enchants(&event.update.left);
    let right_enchs = event
        .update
        .right
        .as_ref()
        .map(read_apoth_enchants)
        .unwrap_or_default();

    // 1) Remove vanilla "Too Expensive!" cap (>39 levels -> clamp to 39)
    if event.update.xp_cost >= 40 {
        event.update.xp_cost = 39;
    }

    // 2) If merging an item/book with Apotheosis enchantments and vanilla didn't produce an output,
    //    create a combined output directly!
    if event.update.output.is_none() && !right_enchs.entries.is_empty() {
        let mut combined = event.update.left.clone();
        let mut merged = left_enchs.clone();
        for (e, lvl) in &right_enchs.entries {
            merged.add_or_upgrade(*e, *lvl);
        }
        if write_apoth_enchants(&mut combined, &merged) {
            event.update.output = Some(combined);
            event.update.xp_cost = (right_enchs.entries.len() as i32 * 4).max(3);
            event.update.material_cost = 1;
        }
        return Flow::Continue;
    }

    // 3) Preserve Apotheosis affixes & merge Apotheosis enchantments onto vanilla anvil outputs
    if let Some(out) = event.update.output.as_mut() {
        if let Some(gear) = left_gear.as_ref()
            && read_gear(out).is_none()
        {
            let _ = write_gear(out, gear);
        }
        if !left_enchs.entries.is_empty() || !right_enchs.entries.is_empty() {
            let mut merged = left_enchs;
            for (e, lvl) in &right_enchs.entries {
                merged.add_or_upgrade(*e, *lvl);
            }
            let _ = write_apoth_enchants(out, &merged);
        }
    }
    Flow::Continue
}

fn next_ench_seed(player: u128) -> u64 {
    thread_local! {
        static ENCH_SEQ: Cell<u64> = const { Cell::new(1) };
    }
    let seq = ENCH_SEQ.with(|c| {
        let n = c.get().wrapping_add(1);
        c.set(n);
        n
    });
    (player as u64) ^ seq.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xE1C4
}
