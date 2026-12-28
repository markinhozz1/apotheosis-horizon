use apotheosis_core::{
    ApothEnchants, GearData, Gem, GemKind, Rarity, WorldProgression, WorldTier, decode_world_tier,
    encode_world_tier,
};
use mod_api::{Compound, ConfigPath, Host, ItemStack, ServerHost, Tag};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

const GEAR_KEY: &str = "apotheosis";
const GEM_KEY: &str = "apotheosis_gem";
const ENCH_KEY: &str = "apotheosis_ench";
const TIER_FILE: &str = "world_tier";
const PROG_FILE: &str = "progression";
const REGIONS_FILE: &str = "regions";

#[derive(Clone, Copy, Default)]
struct EquipState {
    damage: f32,
    arrow_damage: f32,
    crit_chance: f32,
    crit_damage: f32,
    mining: f32,
    head: f32,
    chest: f32,
    legs: f32,
    feet: f32,
    offhand_def: f32,
    dr_head: f32,
    dr_chest: f32,
    dr_legs: f32,
    dr_feet: f32,
    dr_offhand: f32,
}

thread_local! {
    static TIER: RefCell<WorldTier> = const { RefCell::new(WorldTier::Haven) };
    static PROGRESSION: RefCell<WorldProgression> = RefCell::new(WorldProgression::default());
    static VISITED_REGIONS: RefCell<HashSet<(i32, i32)>> = RefCell::new(HashSet::new());
    static EQUIP: RefCell<HashMap<u32, EquipState>> = RefCell::new(HashMap::new());
    static PLAYERS: RefCell<HashMap<u32, ()>> = RefCell::new(HashMap::new());
    static PLAYER_ENTITY: RefCell<HashMap<u128, u32>> = RefCell::new(HashMap::new());
}

pub struct CustomData;

impl mod_api::Component for CustomData {
    type Value = Compound;
    fn id(&self) -> &str {
        "minecraft:custom_data"
    }
    fn decode(&self, value: &Tag) -> Option<Self::Value> {
        match value {
            Tag::Compound(compound) => Some(compound.clone()),
            _ => None,
        }
    }
    fn encode(&self, value: Self::Value) -> Tag {
        Tag::Compound(value)
    }
}

pub fn current_tier() -> WorldTier {
    TIER.with(|tier| *tier.borrow())
}

pub fn set_cached_tier(tier: WorldTier) {
    TIER.with(|slot| *slot.borrow_mut() = tier);
}

pub fn current_progression() -> WorldProgression {
    PROGRESSION.with(|p| *p.borrow())
}

pub fn reset_world_state() {
    set_cached_tier(WorldTier::Haven);
    PROGRESSION.with(|p| *p.borrow_mut() = WorldProgression::default());
    VISITED_REGIONS.with(|r| r.borrow_mut().clear());
}

pub fn load_progression(host: &dyn ServerHost) -> WorldProgression {
    let prog = ConfigPath::new(PROG_FILE)
        .ok()
        .and_then(|path| host.world_data_files().read(&path).ok())
        .map(|bytes| WorldProgression::decode(&bytes))
        .unwrap_or_default();
    PROGRESSION.with(|p| *p.borrow_mut() = prog);
    prog
}

pub fn save_progression(host: &dyn ServerHost, prog: WorldProgression) -> bool {
    PROGRESSION.with(|p| *p.borrow_mut() = prog);
    let Ok(path) = ConfigPath::new(PROG_FILE) else {
        return false;
    };
    host.world_data_files()
        .write(&path, prog.encode().as_bytes())
        .is_ok()
}

pub fn load_regions(host: &dyn ServerHost) {
    let mut set = HashSet::new();
    if let Ok(path) = ConfigPath::new(REGIONS_FILE)
        && let Ok(bytes) = host.world_data_files().read(&path)
        && let Ok(text) = std::str::from_utf8(&bytes)
    {
        for line in text.lines() {
            if let Some((a, b)) = line.split_once(',')
                && let (Ok(x), Ok(z)) = (a.parse::<i32>(), b.parse::<i32>())
            {
                set.insert((x, z));
            }
        }
    }
    VISITED_REGIONS.with(|r| *r.borrow_mut() = set);
}

pub fn region_was_visited(rx: i32, rz: i32) -> bool {
    VISITED_REGIONS.with(|r| r.borrow().contains(&(rx, rz)))
}

pub fn mark_region_visited(host: &dyn ServerHost, rx: i32, rz: i32) {
    let serialized = VISITED_REGIONS.with(|r| {
        let mut set = r.borrow_mut();
        set.insert((rx, rz));
        set.iter()
            .map(|(x, z)| format!("{x},{z}"))
            .collect::<Vec<_>>()
            .join("\n")
    });
    if let Ok(path) = ConfigPath::new(REGIONS_FILE) {
        let _ = host.world_data_files().write(&path, serialized.as_bytes());
    }
}

pub fn load_world_tier(host: &dyn ServerHost) -> WorldTier {
    let Ok(path) = ConfigPath::new(TIER_FILE) else {
        set_cached_tier(WorldTier::Haven);
        return WorldTier::Haven;
    };
    match host.world_data_files().read(&path) {
        Ok(bytes) => {
            let tier = decode_world_tier(&bytes);
            if WorldTier::parse(std::str::from_utf8(&bytes).unwrap_or("")) != Some(tier)
                && !bytes.is_empty()
            {
                log_warn(host, "world tier save was missing or corrupt; using Haven");
            }
            set_cached_tier(tier);
            tier
        }
        Err(_) => {
            set_cached_tier(WorldTier::Haven);
            WorldTier::Haven
        }
    }
}

pub fn save_world_tier(host: &dyn ServerHost, tier: WorldTier) -> bool {
    let Ok(path) = ConfigPath::new(TIER_FILE) else {
        return false;
    };
    let bytes = encode_world_tier(tier);
    match host.world_data_files().write(&path, bytes.as_bytes()) {
        Ok(()) => {
            set_cached_tier(tier);
            true
        }
        Err(_) => {
            log_warn(host, "could not write world tier");
            false
        }
    }
}

pub fn log_warn(host: &dyn ServerHost, line: &str) {
    let _ = host
        .messages()
        .console_log("apotheosis", mod_api::ConsoleLevel::Warn, line);
}

pub fn log_info(host: &dyn ServerHost, line: &str) {
    let _ = host
        .messages()
        .console_log("apotheosis", mod_api::ConsoleLevel::Info, line);
}

fn compound_string(compound: &Compound, key: &str) -> Option<String> {
    for (entry, value) in compound {
        if entry.to_string_lossy() == key
            && let Tag::String(text) = value
        {
            return Some(text.to_string_lossy());
        }
    }
    None
}

pub fn read_gear(stack: &ItemStack) -> Option<GearData> {
    let compound = stack.get(&CustomData)?;
    GearData::decode(&compound_string(&compound, GEAR_KEY)?)
}

pub fn write_gear(stack: &mut ItemStack, gear: &GearData) -> bool {
    let mut compound = stack.get(&CustomData).unwrap_or_default();
    compound.insert(GEAR_KEY.into(), Tag::String(gear.encode().as_str().into()));
    stack.set(&CustomData, compound).is_ok()
}

pub fn write_gem(stack: &mut ItemStack, gem: Gem) -> bool {
    let mut compound = stack.get(&CustomData).unwrap_or_default();
    compound.insert(GEM_KEY.into(), Tag::String(gem.rarity.as_str().into()));
    stack.set(&CustomData, compound).is_ok()
}

pub fn read_apoth_enchants(stack: &ItemStack) -> ApothEnchants {
    let Some(compound) = stack.get(&CustomData) else {
        return ApothEnchants::default();
    };
    let Some(text) = compound_string(&compound, ENCH_KEY) else {
        return ApothEnchants::default();
    };
    ApothEnchants::decode(&text)
}

pub fn write_apoth_enchants(stack: &mut ItemStack, enchs: &ApothEnchants) -> bool {
    let mut compound = stack.get(&CustomData).unwrap_or_default();
    compound.insert(ENCH_KEY.into(), Tag::String(enchs.encode().as_str().into()));
    stack.set(&CustomData, compound).is_ok()
}

pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

pub fn read_gem_with_id(id: &str, stack: &ItemStack) -> Option<Gem> {
    let kind = GemKind::from_item_id(id)?;
    if let Some(compound) = stack.get(&CustomData)
        && let Some(text) = compound_string(&compound, GEM_KEY)
        && let Some(rarity) = Rarity::parse(&text)
    {
        return Some(Gem { kind, rarity });
    }
    Some(Gem {
        kind,
        rarity: Rarity::Rare,
    })
}

pub fn remember_player(entity: u32) {
    PLAYERS.with(|map| {
        map.borrow_mut().insert(entity, ());
    });
}

pub fn remember_player_uuid(uuid: u128, entity: u32) {
    remember_player(entity);
    PLAYER_ENTITY.with(|map| {
        map.borrow_mut().insert(uuid, entity);
    });
}

pub fn forget_player_uuid(uuid: u128) {
    let entity = PLAYER_ENTITY.with(|map| map.borrow_mut().remove(&uuid));
    if let Some(entity) = entity {
        forget_entity(entity);
    }
}

pub fn forget_entity(entity: u32) {
    EQUIP.with(|map| {
        map.borrow_mut().remove(&entity);
    });
    PLAYERS.with(|map| {
        map.borrow_mut().remove(&entity);
    });
}

pub fn clear_entity_caches() {
    EQUIP.with(|map| map.borrow_mut().clear());
    PLAYERS.with(|map| map.borrow_mut().clear());
    PLAYER_ENTITY.with(|map| map.borrow_mut().clear());
}

#[cfg(test)]
pub fn cached_entities() -> usize {
    EQUIP.with(|map| map.borrow().len())
}

pub fn is_player_entity(entity: u32) -> bool {
    PLAYERS.with(|map| map.borrow().contains_key(&entity))
}

pub fn remember_slot(entity: u32, slot: &str, gear: Option<&GearData>) {
    let damage = gear.map(GearData::damage_bonus).unwrap_or(0.0);
    let arrow_damage = gear.map(GearData::arrow_damage_bonus).unwrap_or(0.0);
    let crit_chance = gear.map(GearData::crit_chance).unwrap_or(0.0);
    let crit_damage = gear.map(GearData::crit_damage).unwrap_or(0.0);
    let mining = gear.map(GearData::mining_bonus).unwrap_or(0.0);
    let defense = gear.map(GearData::defense_bonus).unwrap_or(0.0);
    let dr = gear.map(GearData::damage_reduction).unwrap_or(0.0);
    EQUIP.with(|map| {
        let mut borrowed = map.borrow_mut();
        let state = borrowed.entry(entity).or_default();
        match slot {
            "mainhand" => {
                state.damage = damage;
                state.arrow_damage = arrow_damage;
                state.crit_chance = crit_chance;
                state.crit_damage = crit_damage;
                state.mining = mining;
            }
            "offhand" => {
                state.offhand_def = defense;
                state.dr_offhand = dr;
            }
            "head" => {
                state.head = defense;
                state.dr_head = dr;
            }
            "chest" => {
                state.chest = defense;
                state.dr_chest = dr;
            }
            "legs" => {
                state.legs = defense;
                state.dr_legs = dr;
            }
            "feet" => {
                state.feet = defense;
                state.dr_feet = dr;
            }
            _ => {}
        }
    });
}

pub fn defense_of(entity: u32) -> f32 {
    EQUIP.with(|map| {
        map.borrow()
            .get(&entity)
            .map(|s| (s.head + s.chest + s.legs + s.feet + s.offhand_def).min(30.0))
            .unwrap_or(0.0)
    })
}

pub fn damage_reduction_of(entity: u32) -> f32 {
    EQUIP.with(|map| {
        map.borrow()
            .get(&entity)
            .map(|s| (s.dr_head + s.dr_chest + s.dr_legs + s.dr_feet + s.dr_offhand).min(50.0))
            .unwrap_or(0.0)
    })
}

pub fn weapon_of(entity: u32) -> f32 {
    EQUIP.with(|map| {
        map.borrow()
            .get(&entity)
            .map(|state| state.damage)
            .unwrap_or(0.0)
    })
}

pub fn arrow_of(entity: u32) -> f32 {
    EQUIP.with(|map| {
        map.borrow()
            .get(&entity)
            .map(|state| state.arrow_damage)
            .unwrap_or(0.0)
    })
}

pub fn crit_of(entity: u32) -> (f32, f32) {
    EQUIP.with(|map| {
        map.borrow()
            .get(&entity)
            .map(|state| (state.crit_chance, state.crit_damage))
            .unwrap_or((0.0, 0.0))
    })
}

pub fn mining_of(entity: u32) -> f32 {
    EQUIP.with(|map| {
        map.borrow()
            .get(&entity)
            .map(|state| state.mining)
            .unwrap_or(0.0)
    })
}
