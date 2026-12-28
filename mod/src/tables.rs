use crate::items::{count_item, empty_main_slots, gem_stack, give_stack, make_stack};
use crate::persist::{item_id, log_warn, read_gear, read_gem_with_id, write_gear};
use apotheosis_core::{
    AugmentError, AugmentMode, FULL_REFORGE_MAX, GearKind, GemCutError, Rarity, ReforgeError,
    ReforgeRequest, Rng, SIMPLE_REFORGE_MAX, SalvageError, SlotView, add_socket, apply_augment,
    apply_gem_cut, apply_reforge, place_salvage, salvage_yield, socket_gem, withdraw_gems,
};
use mod_api::{
    BlockEntityPart, BlockPart, Flow, Host, ItemStack, MenuButtonEvent, MenuContainer, MenuPart,
    MenuQuickMoveEvent, MenuSlotRulesEvent, Screen, ScreenClickEvent, ScreenDrawEvent, ScreenEvent,
    ServerHost,
};

pub const SALVAGE_MENU: &str = "apotheosis:salvaging_table";
pub const REFORGE_MENU: &str = "apotheosis:simple_reforging_table";
pub const FULL_REFORGE_MENU: &str = "apotheosis:reforging_table";
pub const GEM_CUT_MENU: &str = "apotheosis:gem_cutting_table";
pub const AUGMENT_MENU: &str = "apotheosis:augmenting_table";

pub const SALVAGE_BLOCK: &str = "apotheosis:salvaging_table";
pub const REFORGE_BLOCK: &str = "apotheosis:simple_reforging_table";
pub const FULL_REFORGE_BLOCK: &str = "apotheosis:reforging_table";
pub const GEM_CUT_BLOCK: &str = "apotheosis:gem_cutting_table";
pub const AUGMENT_BLOCK: &str = "apotheosis:augmenting_table";

const SALVAGE_BUTTON: i32 = 1;
const REFORGE_BUTTON: i32 = 2;
const SOCKET_BUTTON: i32 = 3;
const ADD_SOCKET_BUTTON: i32 = 4;
const WITHDRAW_BUTTON: i32 = 5;
const GEM_CUT_BUTTON: i32 = 6;
const AUGMENT_UPGRADE_BUTTON: i32 = 7;
const AUGMENT_REROLL_BUTTON: i32 = 8;

pub struct SalvageMenu;
pub struct ReforgeMenu;
pub struct FullReforgeMenu;
pub struct GemCuttingMenu;
pub struct AugmentingMenu;

pub struct SalvageTable;
pub struct ReforgeTable;
pub struct FullReforgeTable;
pub struct GemCuttingTable;
pub struct AugmentingTable;

#[mod_api::horizon_part]
impl MenuPart for SalvageMenu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != SALVAGE_MENU || event.container != MenuContainer::Main {
            return;
        }
        if event.slot >= 1 && event.slot <= 4 {
            event.may_place = false;
        }
        if event.slot == 0 {
            event.may_place = salvageable(host, event.stack);
            event.max_stack = 1;
        }
    }
}

#[mod_api::horizon_part]
impl MenuPart for ReforgeMenu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != REFORGE_MENU || event.container != MenuContainer::Main {
            return;
        }
        apply_reforge_slot_rules(host, event);
    }
}

#[mod_api::horizon_part]
impl MenuPart for FullReforgeMenu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != FULL_REFORGE_MENU || event.container != MenuContainer::Main {
            return;
        }
        apply_reforge_slot_rules(host, event);
    }
}

#[mod_api::horizon_part]
impl MenuPart for GemCuttingMenu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != GEM_CUT_MENU || event.container != MenuContainer::Main {
            return;
        }
        let id = item_id(host, event.stack);
        match event.slot {
            0 | 1 => {
                event.may_place = read_gem_with_id(&id, event.stack).is_some();
                event.max_stack = 1;
            }
            2 => {
                event.may_place = id == "apotheosis:gem_dust";
            }
            3 => {
                event.may_place = is_material(&id);
            }
            4 => {
                event.may_place = false;
            }
            _ => {}
        }
    }
}

#[mod_api::horizon_part]
impl MenuPart for AugmentingMenu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != AUGMENT_MENU || event.container != MenuContainer::Main {
            return;
        }
        let id = item_id(host, event.stack);
        match event.slot {
            0 => {
                event.may_place = read_gear(event.stack).is_some();
                event.max_stack = 1;
            }
            1 => {
                event.may_place = id == "apotheosis:sigil_of_enhancement";
            }
            _ => {}
        }
    }
}

fn apply_reforge_slot_rules(host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
    let id = item_id(host, event.stack);
    match event.slot {
        0 => {
            event.may_place = is_equipment(&id);
            event.max_stack = 1;
        }
        1 => {
            event.may_place = is_material(&id);
        }
        2 => {
            event.may_place = is_reforge_sigil(&id);
        }
        3 => {
            event.may_place = read_gem_with_id(&id, event.stack).is_some();
            event.max_stack = 1;
        }
        _ => {}
    }
}

#[mod_api::horizon_part]
impl BlockPart for SalvageTable {}

#[mod_api::horizon_part]
impl BlockEntityPart for SalvageTable {
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != SALVAGE_BLOCK {
            return None;
        }
        #[allow(clippy::needless_update)]
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots: vec![
                Some([44.0, 35.0]),
                Some([98.0, 17.0]),
                Some([116.0, 17.0]),
                Some([98.0, 35.0]),
                Some([116.0, 35.0]),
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
        if event.block != SALVAGE_BLOCK {
            return;
        }
        let [ox, oy] = event.origin;
        draw_button(event, [ox + 60.0, oy + 56.0, 48.0, 14.0], 0xFF1E331E, 0xFF3A6A3A, "Salvage", 5.0);
    }

    fn screen_click(
        &self,
        _host: &dyn mod_api::ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.block != SALVAGE_BLOCK {
            return None;
        }
        if in_rect(event.at, [60.0, 56.0, 48.0, 14.0]) {
            Some(SALVAGE_BUTTON)
        } else {
            None
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if event.context.id != SALVAGE_BUTTON {
            return;
        }
        if let Err(reason) = run_salvage(host, event) {
            tell_clicker(host, event.context.player, &reason);
        }
    }

    fn menu_quick_move(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveEvent<'_>,
    ) -> Flow {
        if event.entity.id() != SALVAGE_BLOCK && event.entity.id() != "salvaging_table" {
            return Flow::Continue;
        }
        quick_move_salvage(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockPart for ReforgeTable {}

#[mod_api::horizon_part]
impl BlockEntityPart for ReforgeTable {
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != REFORGE_BLOCK {
            return None;
        }
        Some(reforge_screen_layout())
    }

    fn screen_draw(&self, _host: &dyn mod_api::ClientHost, event: &mut ScreenDrawEvent<'_>) {
        if event.block != REFORGE_BLOCK {
            return;
        }
        draw_reforge_buttons(event, 0xFF424285);
    }

    fn screen_click(
        &self,
        _host: &dyn mod_api::ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.block != REFORGE_BLOCK {
            return None;
        }
        reforge_button_hit(event.at)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        handle_reforge_button(host, event, SIMPLE_REFORGE_MAX);
    }

    fn menu_quick_move(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveEvent<'_>,
    ) -> Flow {
        if event.entity.id() != REFORGE_BLOCK && event.entity.id() != "simple_reforging_table" {
            return Flow::Continue;
        }
        quick_move_reforge(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockPart for FullReforgeTable {}

#[mod_api::horizon_part]
impl BlockEntityPart for FullReforgeTable {
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != FULL_REFORGE_BLOCK {
            return None;
        }
        Some(reforge_screen_layout())
    }

    fn screen_draw(&self, _host: &dyn mod_api::ClientHost, event: &mut ScreenDrawEvent<'_>) {
        if event.block != FULL_REFORGE_BLOCK {
            return;
        }
        draw_reforge_buttons(event, 0xFF8A421E);
    }

    fn screen_click(
        &self,
        _host: &dyn mod_api::ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.block != FULL_REFORGE_BLOCK {
            return None;
        }
        reforge_button_hit(event.at)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        handle_reforge_button(host, event, FULL_REFORGE_MAX);
    }

    fn menu_quick_move(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveEvent<'_>,
    ) -> Flow {
        if event.entity.id() != FULL_REFORGE_BLOCK && event.entity.id() != "reforging_table" {
            return Flow::Continue;
        }
        quick_move_reforge(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockPart for GemCuttingTable {}

#[mod_api::horizon_part]
impl BlockEntityPart for GemCuttingTable {
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != GEM_CUT_BLOCK {
            return None;
        }
        #[allow(clippy::needless_update)]
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots: vec![
                Some([26.0, 22.0]),  // Gem A
                Some([26.0, 48.0]),  // Gem B
                Some([62.0, 22.0]),  // Gem Dust
                Some([62.0, 48.0]),  // Rarity Material
                Some([134.0, 35.0]), // Upgraded Gem Output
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
        if event.block != GEM_CUT_BLOCK {
            return;
        }
        let [ox, oy] = event.origin;
        draw_button(event, [ox + 84.0, oy + 36.0, 44.0, 14.0], 0xFF1F3845, 0xFF2E6E8A, "Upgrade", 3.0);
    }

    fn screen_click(
        &self,
        _host: &dyn mod_api::ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.block != GEM_CUT_BLOCK {
            return None;
        }
        if in_rect(event.at, [84.0, 36.0, 44.0, 14.0]) {
            Some(GEM_CUT_BUTTON)
        } else {
            None
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if event.context.id != GEM_CUT_BUTTON {
            return;
        }
        if let Err(reason) = run_gem_cut(host, event) {
            tell_clicker(host, event.context.player, &reason);
        }
    }

    fn menu_quick_move(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveEvent<'_>,
    ) -> Flow {
        if event.entity.id() != GEM_CUT_BLOCK && event.entity.id() != "gem_cutting_table" {
            return Flow::Continue;
        }
        quick_move_gem_cut(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockPart for AugmentingTable {}

#[mod_api::horizon_part]
impl BlockEntityPart for AugmentingTable {
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if event.block != AUGMENT_BLOCK {
            return None;
        }
        #[allow(clippy::needless_update)]
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots: vec![
                Some([34.0, 35.0]), // Affix Gear
                Some([66.0, 35.0]), // Sigil of Enhancement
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
        if event.block != AUGMENT_BLOCK {
            return;
        }
        let [ox, oy] = event.origin;
        draw_button(event, [ox + 98.0, oy + 22.0, 56.0, 14.0], 0xFF331B4A, 0xFF6B32A3, "Upgrade", 9.0);
        draw_button(event, [ox + 98.0, oy + 44.0, 56.0, 14.0], 0xFF1F3845, 0xFF356A82, "Reroll", 12.0);
    }

    fn screen_click(
        &self,
        _host: &dyn mod_api::ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        if event.block != AUGMENT_BLOCK {
            return None;
        }
        if in_rect(event.at, [98.0, 22.0, 56.0, 14.0]) {
            Some(AUGMENT_UPGRADE_BUTTON)
        } else if in_rect(event.at, [98.0, 44.0, 56.0, 14.0]) {
            Some(AUGMENT_REROLL_BUTTON)
        } else {
            None
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let mode = match event.context.id {
            AUGMENT_UPGRADE_BUTTON => AugmentMode::Upgrade,
            AUGMENT_REROLL_BUTTON => AugmentMode::Reroll,
            _ => return,
        };
        if let Err(reason) = run_augment(host, event, mode) {
            tell_clicker(host, event.context.player, &reason);
        }
    }

    fn menu_quick_move(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveEvent<'_>,
    ) -> Flow {
        if event.entity.id() != AUGMENT_BLOCK && event.entity.id() != "augmenting_table" {
            return Flow::Continue;
        }
        quick_move_augment(host, event)
    }
}

fn reforge_screen_layout() -> Screen {
    #[allow(clippy::needless_update)]
    Screen {
        width: 176.0,
        height: 166.0,
        slots: vec![
            Some([26.0, 35.0]), // Gear
            Some([54.0, 17.0]), // Rarity Material
            Some([54.0, 53.0]), // Sigil (Rebirth / Socketing / Withdrawal)
            Some([82.0, 35.0]), // Gem
        ],
        inventory_y: 84.0,
        inventory_x: 8.0,
        own_labels: false,
        own_background: false,
        recipe_book: None,
        recipe_book_toggle: None,
        ..Screen::default()
    }
}

fn draw_button(
    event: &mut ScreenDrawEvent<'_>,
    rect: [f32; 4],
    border: u32,
    fill: u32,
    label: &str,
    text_dx: f32,
) {
    event
        .draw
        .fill([rect[0] - 1.0, rect[1] - 1.0, rect[2] + 2.0, rect[3] + 2.0], border);
    event.draw.fill(rect, fill);
    event
        .draw
        .text(label, [rect[0] + text_dx, rect[1] + 3.0], 0xFFFFFFFF, true);
}

fn draw_reforge_buttons(event: &mut ScreenDrawEvent<'_>, accent: u32) {
    let [ox, oy] = event.origin;
    draw_button(event, [ox + 110.0, oy + 14.0, 56.0, 14.0], 0xFF1F1F33, accent, "Reforge", 9.0);
    draw_button(event, [ox + 110.0, oy + 32.0, 56.0, 14.0], 0xFF1F333E, 0xFF3A657A, "Socket", 11.0);
    draw_button(event, [ox + 110.0, oy + 50.0, 26.0, 14.0], 0xFF1D3324, 0xFF2F6E42, "+Sk", 4.0);
    draw_button(event, [ox + 140.0, oy + 50.0, 26.0, 14.0], 0xFF3B1F24, 0xFF7D343E, "-Gm", 4.0);
}

fn reforge_button_hit(at: [f32; 2]) -> Option<i32> {
    if in_rect(at, [110.0, 14.0, 56.0, 14.0]) {
        Some(REFORGE_BUTTON)
    } else if in_rect(at, [110.0, 32.0, 56.0, 14.0]) {
        Some(SOCKET_BUTTON)
    } else if in_rect(at, [110.0, 50.0, 26.0, 14.0]) {
        Some(ADD_SOCKET_BUTTON)
    } else if in_rect(at, [140.0, 50.0, 26.0, 14.0]) {
        Some(WITHDRAW_BUTTON)
    } else {
        None
    }
}

fn handle_reforge_button(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>, max: Rarity) {
    let result = match event.context.id {
        REFORGE_BUTTON => run_reforge(host, event, max),
        SOCKET_BUTTON => run_socket(host, event),
        ADD_SOCKET_BUTTON => run_add_socket(host, event),
        WITHDRAW_BUTTON => run_withdraw_gems(host, event),
        _ => Ok(()),
    };
    if let Err(reason) = result {
        tell_clicker(host, event.context.player, &reason);
    }
}

fn reforge_seed(player: u128) -> u64 {
    use std::cell::Cell;
    thread_local! {
        static SEQ: Cell<u64> = const { Cell::new(1) };
    }
    let seq = SEQ.with(|cell| {
        let next = cell.get().wrapping_add(1);
        cell.set(next);
        next
    });
    (player as u64) ^ seq.rotate_left(17) ^ 0xA90
}

fn in_rect(at: [f32; 2], rect: [f32; 4]) -> bool {
    at[0] >= rect[0] && at[1] >= rect[1] && at[0] < rect[0] + rect[2] && at[1] < rect[1] + rect[3]
}

pub(crate) fn salvageable(host: &dyn Host, stack: &ItemStack) -> bool {
    if read_gear(stack).is_some() {
        return true;
    }
    read_gem_with_id(&item_id(host, stack), stack).is_some()
}

pub(crate) fn is_equipment(id: &str) -> bool {
    GearKind::try_from_item_id(id).is_some()
}

pub(crate) fn is_material(id: &str) -> bool {
    Rarity::from_material_id(id).is_some()
}

fn is_reforge_sigil(id: &str) -> bool {
    matches!(
        id,
        "apotheosis:sigil_of_rebirth"
            | "apotheosis:sigil_of_socketing"
            | "apotheosis:sigil_of_withdrawal"
    )
}

fn run_salvage(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) -> Result<(), String> {
    let input = event
        .entity
        .items
        .first()
        .and_then(|slot| slot.clone())
        .ok_or_else(|| "Place an affix item or gem in the left slot.".to_owned())?;
    let gear = read_gear(&input);
    let gem = read_gem_with_id(&item_id(host, &input), &input);
    let yielded = salvage_yield(gear.as_ref(), if gear.is_some() { None } else { gem })
        .map_err(|_| "That item cannot be salvaged.".to_owned())?;

    let mut views = Vec::new();
    for index in 1..5 {
        let slot = event.entity.items.get(index).and_then(|item| item.as_ref());
        views.push(match slot {
            Some(stack) => SlotView {
                item_id: Some(item_id(host, stack)),
                count: stack.count(),
                max_stack: 64,
            },
            None => SlotView::empty(64),
        });
    }
    place_salvage(&mut views, &yielded).map_err(|err| match err {
        SalvageError::OutputFull => {
            "The output slots are full. Clear them before salvaging.".to_owned()
        }
        SalvageError::NotSalvageable => "That item cannot be salvaged.".to_owned(),
    })?;

    if event.entity.items.len() < 5 {
        return Err("The salvaging table is missing its slots.".to_owned());
    }
    let mut outputs = Vec::new();
    for view in &views {
        outputs.push(match &view.item_id {
            Some(id) => Some(
                make_stack(host, id, view.count)
                    .ok_or_else(|| "Could not create a salvage output stack.".to_owned())?,
            ),
            None => None,
        });
    }
    event.entity.items[0] = None;
    for (offset, stack) in outputs.into_iter().enumerate() {
        event.entity.items[offset + 1] = stack;
    }
    Ok(())
}

fn run_reforge(
    host: &mut dyn ServerHost,
    event: &mut MenuButtonEvent<'_>,
    table_max: Rarity,
) -> Result<(), String> {
    let gear_stack = event
        .entity
        .items
        .first()
        .and_then(|slot| slot.clone())
        .ok_or_else(|| "Place a weapon, tool, bow, shield, or armor piece in the first slot.".to_owned())?;
    let gear_id = item_id(host, &gear_stack);
    if !is_equipment(&gear_id) {
        return Err("That item cannot be reforged.".to_owned());
    }
    let current = read_gear(&gear_stack);
    if current.as_ref().is_some_and(|gear| gear.rarity > table_max) {
        return Err(format!(
            "This table can only reforge up to {}.",
            table_max.display_name()
        ));
    }
    let material_stack = event
        .entity
        .items
        .get(1)
        .and_then(|slot| slot.as_ref())
        .ok_or_else(|| "Place a rarity material in the top slot.".to_owned())?;
    let material_id = item_id(host, material_stack);
    let Some(target) = Rarity::from_material_id(&material_id) else {
        return Err("Place a rarity material in the top slot.".to_owned());
    };
    let materials = count_item(host, material_stack, target.material_id());
    let sigils = event
        .entity
        .items
        .get(2)
        .and_then(|slot| slot.as_ref())
        .map(|stack| count_item(host, stack, "apotheosis:sigil_of_rebirth"))
        .unwrap_or(0);
    let player = host
        .player(event.context.player)
        .ok_or_else(|| "The reforging player is no longer available.".to_owned())?;
    let xp = player.experience(host).map(|info| info.level).unwrap_or(0);
    let cost = apotheosis_core::reforge_cost(target);
    let mut rng = Rng::new(reforge_seed(event.context.player));
    match apply_reforge(
        ReforgeRequest {
            gear_id: &gear_id,
            current: current.as_ref(),
            target,
            materials_available: materials,
            sigils_available: sigils,
            xp_levels: xp,
            table_max,
        },
        &mut rng,
    ) {
        Ok(outcome) => {
            if !outcome.displaced_gems.is_empty()
                && empty_main_slots(host, player) < outcome.displaced_gems.len()
            {
                return Err(
                    "Free inventory space so socketed gems can be returned before reforging."
                        .to_owned(),
                );
            }
            let mut updated = gear_stack;
            if !write_gear(&mut updated, &outcome.gear) {
                return Err("Could not write the new affixes.".to_owned());
            }
            let mut returned = Vec::new();
            for gem in &outcome.displaced_gems {
                let Some(stack) = gem_stack(host, gem.kind, gem.rarity) else {
                    return Err("Could not return a displaced gem.".to_owned());
                };
                returned.push(stack);
            }
            if !player.give_levels(host, -cost.xp_levels) {
                return Err("Could not take the experience cost.".to_owned());
            }
            consume_slot(event, 1, cost.material_count);
            consume_slot(event, 2, cost.sigils);
            if let Some(slot) = event.entity.items.get_mut(0) {
                *slot = Some(updated);
            }
            for stack in returned {
                let _ = give_stack(host, player, stack);
            }
            Ok(())
        }
        Err(err) => Err(reforge_message(err, target, table_max)),
    }
}

fn run_socket(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) -> Result<(), String> {
    let mut gear_stack = event
        .entity
        .items
        .first()
        .and_then(|slot| slot.clone())
        .ok_or_else(|| "Place an affix item in the first slot.".to_owned())?;
    let mut gear = read_gear(&gear_stack)
        .ok_or_else(|| "Reforge the item before socketing a gem.".to_owned())?;
    let gem_stack_in = event
        .entity
        .items
        .get(3)
        .and_then(|slot| slot.clone())
        .ok_or_else(|| "Place a gem in the gem slot.".to_owned())?;
    let gem = read_gem_with_id(&item_id(host, &gem_stack_in), &gem_stack_in)
        .ok_or_else(|| "That item is not a gem.".to_owned())?;
    socket_gem(&mut gear, gem).map_err(|_| "That item has no empty socket.".to_owned())?;
    if !write_gear(&mut gear_stack, &gear) {
        return Err("Could not write the socketed gem.".to_owned());
    }
    if let Some(slot) = event.entity.items.get_mut(0) {
        *slot = Some(gear_stack);
    }
    consume_slot(event, 3, 1);
    Ok(())
}

fn run_add_socket(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) -> Result<(), String> {
    let mut gear_stack = event
        .entity
        .items
        .first()
        .and_then(|slot| slot.clone())
        .ok_or_else(|| "Place an affix item in the first slot.".to_owned())?;
    let mut gear = read_gear(&gear_stack)
        .ok_or_else(|| "Reforge the item before adding a socket.".to_owned())?;
    let sigils = event
        .entity
        .items
        .get(2)
        .and_then(|s| s.as_ref())
        .map(|s| count_item(host, s, "apotheosis:sigil_of_socketing"))
        .unwrap_or(0);
    if sigils < 1 {
        return Err("Place a Sigil of Socketing in the sigil slot.".to_owned());
    }
    add_socket(&mut gear).map_err(|_| "Item already has the maximum number of sockets (4).".to_owned())?;
    if !write_gear(&mut gear_stack, &gear) {
        return Err("Could not update sockets on the item.".to_owned());
    }
    if let Some(slot) = event.entity.items.get_mut(0) {
        *slot = Some(gear_stack);
    }
    consume_slot(event, 2, 1);
    Ok(())
}

fn run_withdraw_gems(
    host: &mut dyn ServerHost,
    event: &mut MenuButtonEvent<'_>,
) -> Result<(), String> {
    let mut gear_stack = event
        .entity
        .items
        .first()
        .and_then(|slot| slot.clone())
        .ok_or_else(|| "Place an affix item in the first slot.".to_owned())?;
    let mut gear = read_gear(&gear_stack)
        .ok_or_else(|| "Only affix items can have gems withdrawn.".to_owned())?;
    let sigils = event
        .entity
        .items
        .get(2)
        .and_then(|s| s.as_ref())
        .map(|s| count_item(host, s, "apotheosis:sigil_of_withdrawal"))
        .unwrap_or(0);
    if sigils < 1 {
        return Err("Place a Sigil of Withdrawal in the sigil slot.".to_owned());
    }
    let player = host
        .player(event.context.player)
        .ok_or_else(|| "Player unavailable.".to_owned())?;
    let gems = withdraw_gems(&mut gear).map_err(|_| "That item has no socketed gems.".to_owned())?;
    if empty_main_slots(host, player) < gems.len() {
        return Err("Free inventory space to withdraw all socketed gems.".to_owned());
    }
    let mut stacks = Vec::new();
    for g in gems {
        let Some(st) = gem_stack(host, g.kind, g.rarity) else {
            return Err("Could not create extracted gem stack.".to_owned());
        };
        stacks.push(st);
    }
    if !write_gear(&mut gear_stack, &gear) {
        return Err("Could not update the item.".to_owned());
    }
    if let Some(slot) = event.entity.items.get_mut(0) {
        *slot = Some(gear_stack);
    }
    consume_slot(event, 2, 1);
    for st in stacks {
        let _ = give_stack(host, player, st);
    }
    Ok(())
}

fn run_gem_cut(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) -> Result<(), String> {
    if event.entity.items.get(4).and_then(|s| s.as_ref()).is_some() {
        return Err("Take the upgraded gem from the output slot first.".to_owned());
    }
    let s0 = event
        .entity
        .items
        .first()
        .and_then(|s| s.as_ref())
        .ok_or_else(|| "Place two identical gems in the left slots.".to_owned())?;
    let s1 = event
        .entity
        .items
        .get(1)
        .and_then(|s| s.as_ref())
        .ok_or_else(|| "Place a second identical gem in the bottom-left slot.".to_owned())?;
    let g0 = read_gem_with_id(&item_id(host, s0), s0)
        .ok_or_else(|| "First slot must contain a gem.".to_owned())?;
    let g1 = read_gem_with_id(&item_id(host, s1), s1)
        .ok_or_else(|| "Second slot must contain a gem.".to_owned())?;
    let dust = event
        .entity
        .items
        .get(2)
        .and_then(|s| s.as_ref())
        .map(|s| count_item(host, s, "apotheosis:gem_dust"))
        .unwrap_or(0);
    let mat_stack = event.entity.items.get(3).and_then(|s| s.as_ref());
    let (mat_rarity, mat_count) = match mat_stack {
        Some(st) => {
            let id = item_id(host, st);
            (Rarity::from_material_id(&id), st.count())
        }
        None => (None, 0),
    };
    let (upgraded, cost) = apply_gem_cut(g0, g1, dust, mat_rarity, mat_count).map_err(|e| match e {
        GemCutError::Mismatch => "Both gems must be the same type and rarity.".to_owned(),
        GemCutError::AlreadyMaxRarity => "Mythic gems are already at maximum rarity.".to_owned(),
        GemCutError::MissingDust => "Not enough Gem Dust for this upgrade.".to_owned(),
        GemCutError::MissingMaterial => {
            "Need the next rarity's material in the bottom-middle slot.".to_owned()
        }
    })?;
    let out_stack = gem_stack(host, upgraded.kind, upgraded.rarity)
        .ok_or_else(|| "Could not create upgraded gem.".to_owned())?;
    consume_slot(event, 0, 1);
    consume_slot(event, 1, 1);
    consume_slot(event, 2, cost.dust);
    consume_slot(event, 3, cost.material_count);
    if let Some(slot) = event.entity.items.get_mut(4) {
        *slot = Some(out_stack);
    }
    Ok(())
}

fn run_augment(
    host: &mut dyn ServerHost,
    event: &mut MenuButtonEvent<'_>,
    mode: AugmentMode,
) -> Result<(), String> {
    let mut gear_stack = event
        .entity
        .items
        .first()
        .and_then(|s| s.clone())
        .ok_or_else(|| "Place an affix item in the left slot.".to_owned())?;
    let mut gear = read_gear(&gear_stack)
        .ok_or_else(|| "Only affix items can be augmented.".to_owned())?;
    let sigils = event
        .entity
        .items
        .get(1)
        .and_then(|s| s.as_ref())
        .map(|s| count_item(host, s, "apotheosis:sigil_of_enhancement"))
        .unwrap_or(0);
    let player = host
        .player(event.context.player)
        .ok_or_else(|| "Player unavailable.".to_owned())?;
    let xp = player.experience(host).map(|info| info.level).unwrap_or(0);
    let mut rng = Rng::new(reforge_seed(event.context.player));
    let xp_cost = apply_augment(&mut gear, mode, sigils, xp, &mut rng).map_err(|e| match e {
        AugmentError::MissingSigil => "Place a Sigil of Enhancement in the sigil slot.".to_owned(),
        AugmentError::MissingXp => "Not enough experience levels to augment.".to_owned(),
        AugmentError::AlreadyMaxed => "All affixes on this item are already maxed for its rarity.".to_owned(),
        AugmentError::NoSecondaryAffixes => "Common items have no secondary affixes to reroll.".to_owned(),
    })?;
    if !write_gear(&mut gear_stack, &gear) {
        return Err("Could not write augmented affixes.".to_owned());
    }
    if !player.give_levels(host, -xp_cost) {
        return Err("Could not take the experience cost.".to_owned());
    }
    consume_slot(event, 1, 1);
    if let Some(slot) = event.entity.items.get_mut(0) {
        *slot = Some(gear_stack);
    }
    Ok(())
}

fn consume_slot(event: &mut MenuButtonEvent<'_>, index: usize, count: u32) {
    let Some(slot) = event.entity.items.get_mut(index) else {
        return;
    };
    let Some(stack) = slot.as_mut() else {
        return;
    };
    if stack.count() <= count {
        *slot = None;
    } else {
        let _ = stack.set_count(stack.count() - count);
    }
}

fn reforge_message(err: ReforgeError, target: Rarity, max: Rarity) -> String {
    match err {
        ReforgeError::NotEquipment => "That item cannot be reforged.".to_owned(),
        ReforgeError::RarityTooHigh => {
            format!("This table can only reforge up to {}.", max.display_name())
        }
        ReforgeError::MissingMaterial => format!(
            "Need more {} to reforge this item.",
            target.material_path().replace('_', " ")
        ),
        ReforgeError::MissingSigil => "Need a Sigil of Rebirth.".to_owned(),
        ReforgeError::MissingXp => "Not enough experience levels.".to_owned(),
        ReforgeError::NoEmptySocket => "That item has no empty socket.".to_owned(),
        ReforgeError::NotAGem => "That item is not a gem.".to_owned(),
        ReforgeError::MaxSocketsReached => "Item already has max sockets.".to_owned(),
        ReforgeError::NoSocketedGems => "Item has no socketed gems.".to_owned(),
    }
}

fn tell_clicker(host: &mut dyn ServerHost, uuid: u128, line: &str) {
    if let Some(player) = host.player(uuid) {
        let _ = player.tell(host, mod_api::Text::literal(line.to_owned()));
    } else {
        log_warn(host, line);
    }
}

fn quick_move_salvage(host: &mut dyn ServerHost, event: &mut MenuQuickMoveEvent<'_>) -> Flow {
    if event.slot < event.container_slots {
        return move_table_slot_to_player(host, event);
    }
    if !salvageable(host, event.stack) {
        return Flow::Cancel;
    }
    move_stack_into_table_slot(host, event, 0, 1)
}

fn quick_move_reforge(host: &mut dyn ServerHost, event: &mut MenuQuickMoveEvent<'_>) -> Flow {
    if event.slot < event.container_slots {
        return move_table_slot_to_player(host, event);
    }
    let id = item_id(host, event.stack);
    let dest = if is_equipment(&id) {
        Some((0, 1))
    } else if is_material(&id) {
        Some((1, stack_limit(host, event.stack)))
    } else if is_reforge_sigil(&id) {
        Some((2, stack_limit(host, event.stack)))
    } else if read_gem_with_id(&id, event.stack).is_some() {
        Some((3, 1))
    } else {
        None
    };
    let Some((slot, max_stack)) = dest else {
        return Flow::Cancel;
    };
    move_stack_into_table_slot(host, event, slot, max_stack)
}

fn quick_move_gem_cut(host: &mut dyn ServerHost, event: &mut MenuQuickMoveEvent<'_>) -> Flow {
    if event.slot < event.container_slots {
        return move_table_slot_to_player(host, event);
    }
    let id = item_id(host, event.stack);
    if read_gem_with_id(&id, event.stack).is_some() {
        let dest = if event.entity.items.first().and_then(|s| s.as_ref()).is_none() {
            0
        } else {
            1
        };
        return move_stack_into_table_slot(host, event, dest, 1);
    }
    if id == "apotheosis:gem_dust" {
        return move_stack_into_table_slot(host, event, 2, stack_limit(host, event.stack));
    }
    if is_material(&id) {
        return move_stack_into_table_slot(host, event, 3, stack_limit(host, event.stack));
    }
    Flow::Cancel
}

fn quick_move_augment(host: &mut dyn ServerHost, event: &mut MenuQuickMoveEvent<'_>) -> Flow {
    if event.slot < event.container_slots {
        return move_table_slot_to_player(host, event);
    }
    let id = item_id(host, event.stack);
    if read_gear(event.stack).is_some() {
        return move_stack_into_table_slot(host, event, 0, 1);
    }
    if id == "apotheosis:sigil_of_enhancement" {
        return move_stack_into_table_slot(host, event, 1, stack_limit(host, event.stack));
    }
    Flow::Cancel
}

fn move_table_slot_to_player(
    host: &mut dyn ServerHost,
    event: &mut MenuQuickMoveEvent<'_>,
) -> Flow {
    let Some(player) = host.players().acting_player() else {
        return Flow::Cancel;
    };
    let room = player_room_for(host, player, event.stack);
    if room == 0 {
        return Flow::Cancel;
    }
    if room >= event.stack.count() {
        return Flow::Continue;
    }
    let mut moving = event.stack.clone();
    if moving.set_count(room).is_err() {
        return Flow::Cancel;
    }
    let placed = insert_into_player(host, player, moving);
    if placed == 0 {
        return Flow::Cancel;
    }
    let leftover = event.stack.count().saturating_sub(placed);
    if leftover == 0 || event.stack.set_count(leftover).is_err() {
        return Flow::Cancel;
    }
    Flow::Cancel
}

fn move_stack_into_table_slot(
    host: &dyn Host,
    event: &mut MenuQuickMoveEvent<'_>,
    dest: usize,
    max_stack: u32,
) -> Flow {
    let room = table_room(host, event, dest, max_stack);
    if room == 0 {
        return Flow::Cancel;
    }
    if room >= event.stack.count() {
        return Flow::Continue;
    }
    let moved = room;
    let leftover = event.stack.count() - moved;
    if !place_into_table_slot(host, event, dest, moved, max_stack) {
        return Flow::Cancel;
    }
    if event.stack.set_count(leftover).is_err() {
        return Flow::Cancel;
    }
    Flow::Cancel
}

fn table_room(
    _host: &dyn Host,
    event: &MenuQuickMoveEvent<'_>,
    dest: usize,
    max_stack: u32,
) -> u32 {
    let Some(target) = event.entity.items.get(dest) else {
        return 0;
    };
    let room = match target {
        None => max_stack,
        Some(existing) if same_stack(existing, event.stack) => {
            max_stack.saturating_sub(existing.count())
        }
        Some(_) => 0,
    };
    room.min(event.stack.count())
}

fn place_into_table_slot(
    _host: &dyn Host,
    event: &mut MenuQuickMoveEvent<'_>,
    dest: usize,
    moved: u32,
    max_stack: u32,
) -> bool {
    let moving = event.stack.clone();
    let Some(target) = event.entity.items.get_mut(dest) else {
        return false;
    };
    match target {
        None => {
            let mut placed = moving;
            if placed.set_count(moved.min(max_stack)).is_err() {
                return false;
            }
            *target = Some(placed);
            true
        }
        Some(existing) => {
            if !same_stack(existing, &moving) {
                return false;
            }
            let next = existing.count().saturating_add(moved);
            if next > max_stack {
                return false;
            }
            existing.set_count(next).is_ok()
        }
    }
}

fn stack_limit(host: &dyn Host, stack: &ItemStack) -> u32 {
    host.max_stack_size(stack.item()).unwrap_or(64).max(1)
}

fn same_stack(left: &ItemStack, right: &ItemStack) -> bool {
    let mut a = left.clone();
    let mut b = right.clone();
    a.set_count(1).is_ok() && b.set_count(1).is_ok() && a == b
}

fn player_room_for(host: &dyn ServerHost, player: mod_api::PlayerRef, stack: &ItemStack) -> u32 {
    let Some(slots) = player.inventory_slots(host) else {
        return 0;
    };
    let limit = stack_limit(host, stack);
    let mut occupied = [false; 36];
    let mut room = 0u32;
    for (slot, held) in &slots {
        if *slot >= 36 {
            continue;
        }
        occupied[*slot as usize] = true;
        if same_stack(held, stack) {
            room = room.saturating_add(limit.saturating_sub(held.count()));
        }
    }
    let empty = occupied.iter().filter(|taken| !**taken).count() as u32;
    room.saturating_add(empty.saturating_mul(limit))
}

fn insert_into_player(
    host: &mut dyn ServerHost,
    player: mod_api::PlayerRef,
    mut stack: ItemStack,
) -> u32 {
    let Some(slots) = player.inventory_slots(host) else {
        return 0;
    };
    let limit = stack_limit(host, &stack);
    let want = stack.count();
    let mut placed = 0u32;
    let mut occupied = [const { None }; 36];
    for (slot, held) in slots {
        if slot < 36 {
            occupied[slot as usize] = Some(held);
        }
    }
    for (index, held) in occupied.iter().enumerate() {
        if placed >= want {
            break;
        }
        let Some(existing) = held else {
            continue;
        };
        if !same_stack(existing, &stack) || existing.count() >= limit {
            continue;
        }
        let add = (limit - existing.count()).min(want - placed);
        let mut updated = existing.clone();
        if updated.set_count(existing.count() + add).is_err() {
            continue;
        }
        if player
            .set_inventory_slot(host, index as u32, Some(updated))
            .is_ok()
        {
            placed += add;
        }
    }
    for (index, held) in occupied.iter().enumerate() {
        if placed >= want {
            break;
        }
        if held.is_some() {
            continue;
        }
        let add = limit.min(want - placed);
        if stack.set_count(add).is_err() {
            break;
        }
        if player
            .set_inventory_slot(host, index as u32, Some(stack.clone()))
            .is_ok()
        {
            placed += add;
        }
    }
    placed
}
