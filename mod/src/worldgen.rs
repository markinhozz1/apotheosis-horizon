use crate::persist::{mark_region_visited, region_was_visited};
use apotheosis_core::{Rng, StructureKind, is_natural_terrain_block, structure_blocks};
use mod_api::{BlockUpdateFlags, HostBlockStates, LevelRef, ServerHost, Text};
use std::cell::Cell;

thread_local! {
    static EXPLORE_TICK: Cell<u32> = const { Cell::new(0) };
}

/// Returns `true` only when every block position the structure would touch is
/// loaded, contains no block entity, and holds air or natural terrain.
/// This prevents world exploration structures from overwriting player builds.
pub fn is_area_natural(
    host: &dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    kind: StructureKind,
) -> bool {
    for ([dx, dy, dz], _) in structure_blocks(kind) {
        let pos = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
        let Some(state) = level.block_state(host, pos) else {
            return false;
        };
        if host.block_entity(level, pos).is_some()
            || host.block_states().has_block_entity(state) == Some(true)
        {
            return false;
        }
        let id = state.block().id(host);
        if !is_natural_terrain_block(&id) {
            return false;
        }
    }
    true
}

pub fn place_structure_checked(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    kind: StructureKind,
) -> usize {
    if !is_area_natural(host, level, origin, kind) {
        return 0;
    }
    place_structure(host, level, origin, kind)
}

pub fn place_structure(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    kind: StructureKind,
) -> usize {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let mut placed = 0usize;
    for ([dx, dy, dz], block_id) in structure_blocks(kind) {
        let Some(state) = host.block_state_id(block_id) else {
            continue;
        };
        let pos = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
        if level.set_block(host, pos, state, flags) == Ok(true) {
            placed += 1;
        }
    }
    placed
}

/// Every 200 ticks (10s), checks each player's 16-chunk region (256x256 blocks).
/// The first time a region is explored, rolls a deterministic chance to place a
/// Boss Tower or underground Rogue Spawner Dungeon nearby.
pub fn tick_world_exploration(host: &mut dyn ServerHost) {
    let run = EXPLORE_TICK.with(|c| {
        let next = c.get().wrapping_add(1);
        if next >= 200 {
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
        let Some(level) = player.level(host) else {
            continue;
        };
        let Some([px, py, pz]) = player.entity().position(host) else {
            continue;
        };
        let rx = (px as i32).div_euclid(256);
        let rz = (pz as i32).div_euclid(256);
        if region_was_visited(rx, rz) {
            continue;
        }
        mark_region_visited(host, rx, rz);

        let seed = ((rx as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
            ^ ((rz as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
            ^ 0xA907_E051;
        let mut rng = Rng::new(seed);
        if !rng.chance(0.45) {
            continue;
        }
        let kind = if rng.chance(0.55) {
            StructureKind::BossTower
        } else {
            StructureKind::RogueDungeon
        };
        let ox = px as i32 + if rng.chance(0.5) { 42 } else { -42 };
        let oz = pz as i32 + if rng.chance(0.5) { 36 } else { -36 };
        let oy = match kind {
            StructureKind::BossTower => (py as i32).clamp(62, 120),
            StructureKind::RogueDungeon => 24,
        };
        let count = place_structure_checked(host, level, [ox, oy, oz], kind);
        if count > 0 {
            let label = match kind {
                StructureKind::BossTower => "Apotheotic Boss Tower",
                StructureKind::RogueDungeon => "Rogue Spawner Dungeon",
            };
            let _ = player.tell(
                host,
                Text::literal(format!(
                    "[Apotheosis] A {label} was discovered near [{ox}, {oy}, {oz}]!"
                )),
            );
        }
    }
}
