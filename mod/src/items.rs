use crate::persist::{
    item_id, read_apoth_enchants, read_gear, read_gem_with_id, write_gear, write_gem,
};
use apotheosis_core::{GearData, GearKind, Gem, GemKind, Rarity, Rng};
use mod_api::{Host, Identifier, ItemStack, ServerHost};

pub fn make_stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let ident = Identifier::parse(id).ok()?;
    let key = host.item_key(&ident)?;
    ItemStack::new(key, count)
}

pub fn empty_main_slots(host: &dyn ServerHost, player: mod_api::PlayerRef) -> usize {
    let Some(slots) = player.inventory_slots(host) else {
        return 0;
    };
    let mut occupied = [false; 36];
    for (slot, _) in &slots {
        if *slot < 36 {
            occupied[*slot as usize] = true;
        }
    }
    occupied.iter().filter(|taken| !**taken).count()
}

pub fn give_stack(
    host: &mut dyn ServerHost,
    player: mod_api::PlayerRef,
    mut stack: ItemStack,
) -> bool {
    let Some(slots) = player.inventory_slots(host) else {
        return false;
    };
    let limit = host.max_stack_size(stack.item()).unwrap_or(64).max(1);
    let mut occupied: [Option<ItemStack>; 36] = [const { None }; 36];
    for (slot, held) in slots {
        if slot < 36 {
            occupied[slot as usize] = Some(held);
        }
    }
    let mut probe_new = stack.clone();
    let probe_ok = probe_new.set_count(1).is_ok();
    if probe_ok {
        for (slot, held) in occupied.iter().enumerate() {
            let Some(existing) = held else { continue };
            if existing.count() >= limit {
                continue;
            }
            let mut probe_old = existing.clone();
            if probe_old.set_count(1).is_ok() && probe_old == probe_new {
                let add = (limit - existing.count()).min(stack.count());
                let mut merged = existing.clone();
                if merged.set_count(existing.count() + add).is_ok()
                    && player
                        .set_inventory_slot(host, slot as u32, Some(merged))
                        .is_ok()
                {
                    if add >= stack.count() {
                        return true;
                    }
                    let _ = stack.set_count(stack.count() - add);
                }
            }
        }
    }
    for (slot, held) in occupied.iter().enumerate() {
        if held.is_none() {
            return player
                .set_inventory_slot(host, slot as u32, Some(stack))
                .is_ok();
        }
    }
    false
}

pub fn affix_stack(stack: &mut ItemStack, kind: GearKind, rarity: Rarity, seed: u64) -> bool {
    let mut rng = Rng::new(seed);
    let gear = GearData::roll(kind, rarity, &mut rng);
    write_gear(stack, &gear)
}

pub fn gem_stack(host: &dyn Host, kind: GemKind, rarity: Rarity) -> Option<ItemStack> {
    let mut stack = make_stack(host, kind.item_id(), 1)?;
    if write_gem(&mut stack, Gem { kind, rarity }) {
        Some(stack)
    } else {
        None
    }
}

pub fn tooltip_lines(host: &dyn Host, stack: &ItemStack) -> Vec<(String, u32)> {
    let mut lines = Vec::new();
    if let Some(gear) = read_gear(stack) {
        lines.extend(gear.tooltip_lines());
    } else {
        let id = item_id(host, stack);
        if let Some(gem) = read_gem_with_id(&id, stack) {
            lines.push((
                format!(
                    "{} ({})",
                    gem.kind.display_name(),
                    gem.rarity.display_name()
                ),
                gem.rarity.color(),
            ));
            lines.push((
                format!("+{:.1} {}", gem.bonus(), gem.kind.stat().as_str()),
                0xD0D0D0,
            ));
        } else if let Some(charm) = apotheosis_core::charm_for_item(&id) {
            lines.push(("Passive Potion Charm".to_owned(), 0x55FFAA));
            lines.push((
                format!("Grants {} while in inventory", charm.display_name.replace("Charm of ", "")),
                0xC8C8D8,
            ));
        } else if id == "apotheosis:ender_lead" {
            lines.push(("Garden Utility".to_owned(), 0x33DDAA));
            lines.push(("Ender-infused lead for passive mobs".to_owned(), 0xC8C8D8));
        }
    }
    let enchs = read_apoth_enchants(stack);
    if !enchs.entries.is_empty() {
        lines.extend(enchs.tooltip_lines());
    }
    lines
}

pub fn count_item(host: &dyn Host, stack: &ItemStack, id: &str) -> u32 {
    if item_id(host, stack) == id {
        stack.count()
    } else {
        0
    }
}
