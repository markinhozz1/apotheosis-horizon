use crate::persist::item_id;
use apotheosis_core::{
    GARDEN_MAX_HEIGHT, Rng, SpawnerConfig, SpawnerModifier, charm_for_item,
};
use mod_api::{
    ActiveEffect, ActiveSpawner, BlockDropsEvent, BlockUpdateFlags, ConfigPath, Flow, Hand, Host,
    ItemDrop, ItemKey, ItemStack, LevelHost, LogicalSide, RightClickBlockEvent, ServerHost,
    SpawnerActiveEvent, Tag, Text,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

const SPAWNERS_FILE: &str = "spawners";

thread_local! {
    static SPAWNER_KEY: Cell<Option<ItemKey>> = const { Cell::new(None) };
    static SPAWNERS: RefCell<HashMap<[i32; 3], SpawnerConfig>> = RefCell::new(HashMap::new());
    static CHARM_TICK: Cell<u32> = const { Cell::new(0) };
    static GARDEN_TICK: Cell<u32> = const { Cell::new(0) };
    static GARDEN_SEQ: Cell<u64> = const { Cell::new(1) };
}

pub fn set_spawner_item_key(key: ItemKey) {
    SPAWNER_KEY.with(|k| k.set(Some(key)));
}

pub fn load_spawners(host: &dyn ServerHost) {
    let mut map = HashMap::new();
    if let Ok(path) = ConfigPath::new(SPAWNERS_FILE)
        && let Ok(bytes) = host.world_data_files().read(&path)
        && let Ok(text) = std::str::from_utf8(&bytes)
    {
        for line in text.lines() {
            if let Some((coords, cfg_str)) = line.split_once('=') {
                let c: Vec<i32> = coords.split(',').filter_map(|s| s.parse().ok()).collect();
                if c.len() == 3
                    && let Some(cfg) = SpawnerConfig::decode(cfg_str)
                {
                    map.insert([c[0], c[1], c[2]], cfg);
                }
            }
        }
    }
    SPAWNERS.with(|s| *s.borrow_mut() = map);
}

pub fn clear_spawners() {
    SPAWNERS.with(|s| s.borrow_mut().clear());
}

fn save_spawners(host: &dyn ServerHost) {
    let serialized = SPAWNERS.with(|s| {
        s.borrow()
            .iter()
            .map(|([x, y, z], cfg)| format!("{x},{y},{z}={}", cfg.encode()))
            .collect::<Vec<_>>()
            .join("\n")
    });
    if let Ok(path) = ConfigPath::new(SPAWNERS_FILE) {
        let _ = host.world_data_files().write(&path, serialized.as_bytes());
    }
}

pub fn handle_spawner_active(_host: &dyn Host, event: &mut SpawnerActiveEvent<'_>) {
    let ActiveSpawner::Block { pos } = event.spawner else {
        return;
    };
    let ignore = SPAWNERS.with(|s| {
        s.borrow()
            .get(&[pos.x, pos.y, pos.z])
            .is_some_and(|cfg| cfg.ignore_players)
    });
    if ignore {
        event.active = true;
    }
}

pub fn handle_right_click_block(
    host: &mut dyn ServerHost,
    event: &mut RightClickBlockEvent<'_>,
) -> Flow {
    if event.click.side != LogicalSide::Server || event.click.hand != Hand::Main {
        return Flow::Continue;
    }
    let Some(player) = host.acting_player() else {
        return Flow::Continue;
    };
    let Some(level) = player.level(host) else {
        return Flow::Continue;
    };
    let pos = event.click.pos;
    let Some(state) = level.block_state(host, pos) else {
        return Flow::Continue;
    };
    if state.block().id(host) != "minecraft:spawner" {
        return Flow::Continue;
    }
    let Some(stack) = event.click.stack else {
        return Flow::Continue;
    };
    let held_id = item_id(host, stack);
    let Some(modifier) = SpawnerModifier::from_item_id(&held_id) else {
        return Flow::Continue;
    };

    let (applied, cfg) = SPAWNERS.with(|s| {
        let mut map = s.borrow_mut();
        let entry = map.entry(pos).or_default();
        let ok = entry.apply(modifier);
        (ok, *entry)
    });
    if !applied {
        let _ = player.tell(
            host,
            Text::literal(format!(
                "[Apotheosis] Spawner already has maximum {}!",
                modifier.label()
            )),
        );
        return Flow::Cancel;
    }
    save_spawners(host);

    // Consume 1 modifier item from the selected hotbar slot
    if let Some(slot) = player.selected_slot(host) {
        if stack.count() <= 1 {
            let _ = player.set_inventory_slot(host, slot as u32, None);
        } else {
            let mut next = stack.clone();
            if next.set_count(stack.count() - 1).is_ok() {
                let _ = player.set_inventory_slot(host, slot as u32, Some(next));
            }
        }
    }
    let _ = player.tell(
        host,
        Text::literal(format!(
            "[Apotheosis] Applied {} to Spawner (IgnorePlayers={}, Redstone={}, NoAI={}, Speed=+{}, Count=+{}).",
            modifier.label(),
            cfg.ignore_players,
            cfg.redstone_control,
            cfg.no_ai,
            cfg.speed_tier,
            cfg.count_bonus
        )),
    );
    Flow::Cancel
}

pub fn handle_block_drops(_level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    let Some(spawner_key) = SPAWNER_KEY.with(|k| k.get()) else {
        return;
    };
    let Some(tool) = event.tool else {
        return;
    };
    if !has_silk_touch(tool) {
        return;
    }
    // Check if the broken block is a spawner by checking if its position was tracked or by block drops
    // We can check if drops are empty and block is spawner via block_entity presence + state
    // Safest: check if this block is in SPAWNERS or check if block_entity is Some and drops empty
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    let tracked = SPAWNERS.with(|s| s.borrow_mut().remove(&pos).is_some());
    if tracked || (event.block_entity.is_some() && event.drops.is_empty()) {
        if let Some(stack) = ItemStack::new(spawner_key, 1) {
            let at = [
                event.pos.x as f64 + 0.5,
                event.pos.y as f64 + 0.5,
                event.pos.z as f64 + 0.5,
            ];
            event.drops.push(ItemDrop::new(stack, at, [0.0, 0.1, 0.0], 10));
        }
    }
}

fn has_silk_touch(stack: &ItemStack) -> bool {
    let Some(comps) = stack.components() else {
        return false;
    };
    for (k, v) in comps.as_nbt() {
        if k.to_string_lossy() == "minecraft:silk_touch" || nbt_contains_silk_touch(v) {
            return true;
        }
    }
    false
}

fn nbt_contains_silk_touch(tag: &Tag) -> bool {
    match tag {
        Tag::Compound(map) => {
            for (k, v) in map {
                if k.to_string_lossy() == "minecraft:silk_touch" {
                    return true;
                }
                if nbt_contains_silk_touch(v) {
                    return true;
                }
            }
            false
        }
        Tag::List(items) => items.iter().any(nbt_contains_silk_touch),
        _ => false,
    }
}

/// Every 40 ticks (2s), grants passive potion effects for any Apotheosis Potion Charm in a player's inventory.
pub fn tick_potion_charms(host: &mut dyn ServerHost) {
    let run = CHARM_TICK.with(|c| {
        let next = c.get().wrapping_add(1);
        if next >= 40 {
            c.set(0);
            true
        } else {
            c.set(next);
            false
        }
    });
    if !run {
        return;
    }

    let players = host.players().server_players();
    for player in players {
        let Some(slots) = player.inventory_slots(host) else {
            continue;
        };
        let Some(living) = host.living(player.entity()) else {
            continue;
        };
        for (_, stack) in slots {
            let id = item_id(host, &stack);
            if let Some(charm) = charm_for_item(&id)
                && let Some(key) = host.effect_key(charm.effect_id)
            {
                let effect = ActiveEffect::new(key, 260, charm.amplifier, true, false, true);
                let _ = living.add_effect(host, &effect);
            }
        }
    }
}

/// Every 120 ticks (6s), encourages nearby cactus & sugar cane to grow beyond vanilla's 3-block cap (up to 8 blocks).
pub fn tick_garden_growth(host: &mut dyn ServerHost) {
    let run = GARDEN_TICK.with(|c| {
        let next = c.get().wrapping_add(1);
        if next >= 120 {
            c.set(0);
            true
        } else {
            c.set(next);
            false
        }
    });
    if !run {
        return;
    }
    let seq = GARDEN_SEQ.with(|c| {
        let n = c.get().wrapping_add(1);
        c.set(n);
        n
    });
    let mut rng = Rng::new(seq.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;

    let players = host.players().server_players();
    for player in players {
        let Some(level) = player.level(host) else {
            continue;
        };
        let Some([px, py, pz]) = player.entity().position(host) else {
            continue;
        };
        for _ in 0..12 {
            let dx = rng.next_bounded(17) as i32 - 8;
            let dy = rng.next_bounded(9) as i32 - 3;
            let dz = rng.next_bounded(17) as i32 - 8;
            let pos = [px as i32 + dx, py as i32 + dy, pz as i32 + dz];
            let Some(state) = level.block_state(host, pos) else {
                continue;
            };
            let id = state.block().id(host);
            if id != "minecraft:cactus" && id != "minecraft:sugar_cane" {
                continue;
            }
            let above = [pos[0], pos[1] + 1, pos[2]];
            let Some(above_state) = level.block_state(host, above) else {
                continue;
            };
            if above_state.block().id(host) != "minecraft:air" {
                continue;
            }
            // Count stalk height below
            let mut height = 1;
            while height < GARDEN_MAX_HEIGHT {
                let below = [pos[0], pos[1] - height, pos[2]];
                if level
                    .block_state(host, below)
                    .is_some_and(|st| st.block().id(host) == id)
                {
                    height += 1;
                } else {
                    break;
                }
            }
            if height < GARDEN_MAX_HEIGHT && rng.chance(0.45) {
                let _ = level.set_block(host, above, state, flags);
            }
        }
    }
}
