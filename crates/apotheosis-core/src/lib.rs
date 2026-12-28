//! Pure Rust core rules for Apotheosis (Phase 1 + 2 + 3 / v0.4.0).

pub const SIMPLE_REFORGE_MAX: Rarity = Rarity::Rare;
pub const FULL_REFORGE_MAX: Rarity = Rarity::Mythic;
pub const MAX_SOCKETS_HARD_CAP: usize = 4;

// ---------------------------------------------------------------------------
// Spawner, Potion Charms & Garden Module (Phase 4 / v1.0.0)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpawnerConfig {
    pub ignore_players: bool,
    pub redstone_control: bool,
    pub no_ai: bool,
    pub speed_tier: u8,
    pub count_bonus: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnerModifier {
    IgnorePlayers,
    RedstoneControl,
    NoAi,
    SpeedBoost,
    CountBoost,
}

impl SpawnerModifier {
    pub fn from_item_id(id: &str) -> Option<Self> {
        match id {
            "minecraft:nether_star" => Some(SpawnerModifier::IgnorePlayers),
            "minecraft:comparator" => Some(SpawnerModifier::RedstoneControl),
            "minecraft:chorus_fruit" => Some(SpawnerModifier::NoAi),
            "minecraft:sugar" | "minecraft:clock" => Some(SpawnerModifier::SpeedBoost),
            "minecraft:fermented_spider_eye" => Some(SpawnerModifier::CountBoost),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SpawnerModifier::IgnorePlayers => "Ignore Players",
            SpawnerModifier::RedstoneControl => "Redstone Control",
            SpawnerModifier::NoAi => "No AI",
            SpawnerModifier::SpeedBoost => "Spawn Speed +1",
            SpawnerModifier::CountBoost => "Spawn Count +1",
        }
    }
}

impl SpawnerConfig {
    pub fn apply(&mut self, modifier: SpawnerModifier) -> bool {
        match modifier {
            SpawnerModifier::IgnorePlayers => {
                if self.ignore_players {
                    return false;
                }
                self.ignore_players = true;
                true
            }
            SpawnerModifier::RedstoneControl => {
                self.redstone_control = !self.redstone_control;
                true
            }
            SpawnerModifier::NoAi => {
                if self.no_ai {
                    return false;
                }
                self.no_ai = true;
                true
            }
            SpawnerModifier::SpeedBoost => {
                if self.speed_tier >= 5 {
                    return false;
                }
                self.speed_tier += 1;
                true
            }
            SpawnerModifier::CountBoost => {
                if self.count_bonus >= 4 {
                    return false;
                }
                self.count_bonus += 1;
                true
            }
        }
    }

    pub fn encode(&self) -> String {
        format!(
            "{},{},{},{},{}",
            if self.ignore_players { 1 } else { 0 },
            if self.redstone_control { 1 } else { 0 },
            if self.no_ai { 1 } else { 0 },
            self.speed_tier,
            self.count_bonus
        )
    }

    pub fn decode(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split(',').collect();
        if parts.len() != 5 {
            return None;
        }
        Some(Self {
            ignore_players: parts[0] == "1",
            redstone_control: parts[1] == "1",
            no_ai: parts[2] == "1",
            speed_tier: parts[3].parse().ok()?,
            count_bonus: parts[4].parse().ok()?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PotionCharmSpec {
    pub item_id: &'static str,
    pub effect_id: &'static str,
    pub amplifier: i32,
    pub display_name: &'static str,
}

pub const POTION_CHARMS: [PotionCharmSpec; 6] = [
    PotionCharmSpec {
        item_id: "apotheosis:charm_haste",
        effect_id: "minecraft:haste",
        amplifier: 1,
        display_name: "Charm of Haste",
    },
    PotionCharmSpec {
        item_id: "apotheosis:charm_strength",
        effect_id: "minecraft:strength",
        amplifier: 0,
        display_name: "Charm of Strength",
    },
    PotionCharmSpec {
        item_id: "apotheosis:charm_resistance",
        effect_id: "minecraft:resistance",
        amplifier: 0,
        display_name: "Charm of Resistance",
    },
    PotionCharmSpec {
        item_id: "apotheosis:charm_regeneration",
        effect_id: "minecraft:regeneration",
        amplifier: 0,
        display_name: "Charm of Regeneration",
    },
    PotionCharmSpec {
        item_id: "apotheosis:charm_fire_resistance",
        effect_id: "minecraft:fire_resistance",
        amplifier: 0,
        display_name: "Charm of Fire Resistance",
    },
    PotionCharmSpec {
        item_id: "apotheosis:charm_night_vision",
        effect_id: "minecraft:night_vision",
        amplifier: 0,
        display_name: "Charm of Night Vision",
    },
];

pub fn charm_for_item(item_id: &str) -> Option<PotionCharmSpec> {
    POTION_CHARMS.iter().copied().find(|c| c.item_id == item_id)
}

pub const GARDEN_MAX_HEIGHT: i32 = 8;

// ---------------------------------------------------------------------------
// Enchanting Module: Eterna / Quanta / Arcana & Apotheosis Enchantments
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShelfSpec {
    pub eterna: f32,
    pub max_eterna: f32,
    pub quanta: f32,
    pub arcana: f32,
    pub power_bonus: f32,
}

pub fn shelf_spec_for_block(block_id: &str) -> Option<ShelfSpec> {
    match block_id {
        "minecraft:bookshelf" => Some(ShelfSpec {
            eterna: 1.0,
            max_eterna: 15.0,
            quanta: 0.0,
            arcana: 0.0,
            power_bonus: 1.0,
        }),
        "apotheosis:hellshelf" => Some(ShelfSpec {
            eterna: 1.5,
            max_eterna: 22.5,
            quanta: 1.5,
            arcana: 1.0,
            power_bonus: 1.5,
        }),
        "apotheosis:blazing_hellshelf" => Some(ShelfSpec {
            eterna: 2.5,
            max_eterna: 30.0,
            quanta: 3.0,
            arcana: 2.0,
            power_bonus: 2.5,
        }),
        "apotheosis:seashelf" => Some(ShelfSpec {
            eterna: 1.5,
            max_eterna: 22.5,
            quanta: 0.5,
            arcana: 2.5,
            power_bonus: 1.5,
        }),
        "apotheosis:crystal_seashelf" => Some(ShelfSpec {
            eterna: 2.5,
            max_eterna: 30.0,
            quanta: 1.5,
            arcana: 4.5,
            power_bonus: 2.5,
        }),
        "apotheosis:endshelf" => Some(ShelfSpec {
            eterna: 3.5,
            max_eterna: 40.0,
            quanta: 2.5,
            arcana: 4.0,
            power_bonus: 3.5,
        }),
        "apotheosis:draconic_endshelf" => Some(ShelfSpec {
            eterna: 5.0,
            max_eterna: 50.0,
            quanta: 5.0,
            arcana: 6.0,
            power_bonus: 5.0,
        }),
        "apotheosis:melonshelf" => Some(ShelfSpec {
            eterna: 1.0,
            max_eterna: 20.0,
            quanta: -5.0,
            arcana: 1.0,
            power_bonus: 1.0,
        }),
        "apotheosis:beeshelf" => Some(ShelfSpec {
            eterna: 1.5,
            max_eterna: 25.0,
            quanta: 6.0,
            arcana: 2.0,
            power_bonus: 1.5,
        }),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnchantTableStats {
    pub eterna: f32,
    pub quanta: f32,
    pub arcana: f32,
}

impl EnchantTableStats {
    pub fn from_blocks<'a>(blocks: impl IntoIterator<Item = &'a str>) -> Self {
        let mut eterna = 0.0f32;
        let mut quanta = 15.0f32; // vanilla base quanta
        let mut arcana = 0.0f32;
        let mut specs: Vec<ShelfSpec> = blocks
            .into_iter()
            .filter_map(shelf_spec_for_block)
            .collect();
        // Apply lower-cap shelves first (vanilla Apotheosis ordering)
        specs.sort_by(|a, b| a.max_eterna.total_cmp(&b.max_eterna));
        for s in specs {
            if eterna < s.max_eterna {
                eterna = (eterna + s.eterna).min(s.max_eterna);
            }
            quanta += s.quanta;
            arcana += s.arcana;
        }
        Self {
            eterna: eterna.clamp(0.0, 50.0),
            quanta: quanta.clamp(0.0, 100.0),
            arcana: arcana.clamp(0.0, 100.0),
        }
    }

    /// Computes scaled enchanting offer level (up to 100 at 50 Eterna).
    pub fn offer_level(self, row: usize, vanilla_level: i32) -> i32 {
        if self.eterna <= 15.0 {
            return vanilla_level;
        }
        let max_level = (self.eterna * 2.0).round() as i32;
        let scaled = match row {
            0 => (max_level / 3).max(1),
            1 => ((max_level * 2) / 3).max(2),
            _ => max_level.max(3),
        };
        scaled.max(vanilla_level).min(100)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ApothEnchant {
    Capturing,
    Scavenger,
    KnowledgeOfTheAges,
    BerserkersFury,
    MinersFervor,
    ReflectiveDefenses,
    BoonOfTheEarth,
    LifeMending,
}

impl ApothEnchant {
    pub const ALL: [ApothEnchant; 8] = [
        ApothEnchant::Capturing,
        ApothEnchant::Scavenger,
        ApothEnchant::KnowledgeOfTheAges,
        ApothEnchant::BerserkersFury,
        ApothEnchant::MinersFervor,
        ApothEnchant::ReflectiveDefenses,
        ApothEnchant::BoonOfTheEarth,
        ApothEnchant::LifeMending,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ApothEnchant::Capturing => "capturing",
            ApothEnchant::Scavenger => "scavenger",
            ApothEnchant::KnowledgeOfTheAges => "knowledge",
            ApothEnchant::BerserkersFury => "berserkers_fury",
            ApothEnchant::MinersFervor => "miners_fervor",
            ApothEnchant::ReflectiveDefenses => "reflective",
            ApothEnchant::BoonOfTheEarth => "boon_of_the_earth",
            ApothEnchant::LifeMending => "life_mending",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            ApothEnchant::Capturing => "Capturing",
            ApothEnchant::Scavenger => "Scavenger",
            ApothEnchant::KnowledgeOfTheAges => "Knowledge of the Ages",
            ApothEnchant::BerserkersFury => "Berserker's Fury",
            ApothEnchant::MinersFervor => "Miner's Fervor",
            ApothEnchant::ReflectiveDefenses => "Reflective Defenses",
            ApothEnchant::BoonOfTheEarth => "Boon of the Earth",
            ApothEnchant::LifeMending => "Life Mending",
        }
    }

    pub fn max_level(self) -> u8 {
        match self {
            ApothEnchant::Capturing => 5,
            ApothEnchant::Scavenger => 3,
            ApothEnchant::KnowledgeOfTheAges => 3,
            ApothEnchant::BerserkersFury => 3,
            ApothEnchant::MinersFervor => 5,
            ApothEnchant::ReflectiveDefenses => 5,
            ApothEnchant::BoonOfTheEarth => 5,
            ApothEnchant::LifeMending => 3,
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "capturing" => Some(ApothEnchant::Capturing),
            "scavenger" => Some(ApothEnchant::Scavenger),
            "knowledge" | "knowledge_of_the_ages" => Some(ApothEnchant::KnowledgeOfTheAges),
            "berserkers_fury" | "berserker" => Some(ApothEnchant::BerserkersFury),
            "miners_fervor" | "fervor" => Some(ApothEnchant::MinersFervor),
            "reflective" | "reflective_defenses" => Some(ApothEnchant::ReflectiveDefenses),
            "boon" | "boon_of_the_earth" => Some(ApothEnchant::BoonOfTheEarth),
            "life_mending" | "mending" => Some(ApothEnchant::LifeMending),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApothEnchants {
    pub entries: Vec<(ApothEnchant, u8)>,
}

impl ApothEnchants {
    pub fn level(&self, ench: ApothEnchant) -> u8 {
        self.entries
            .iter()
            .find(|(e, _)| *e == ench)
            .map(|(_, lvl)| *lvl)
            .unwrap_or(0)
    }

    pub fn add_or_upgrade(&mut self, ench: ApothEnchant, level: u8) {
        let clamped = level.clamp(1, ench.max_level());
        if let Some((_, existing)) = self.entries.iter_mut().find(|(e, _)| *e == ench) {
            if *existing == clamped && *existing < ench.max_level() {
                *existing += 1;
            } else if clamped > *existing {
                *existing = clamped;
            }
        } else {
            self.entries.push((ench, clamped));
        }
    }

    pub fn tooltip_lines(&self) -> Vec<(String, u32)> {
        self.entries
            .iter()
            .map(|(e, lvl)| {
                (
                    format!("{} {}", e.display_name(), roman(*lvl)),
                    0xC47AFF,
                )
            })
            .collect()
    }

    pub fn encode(&self) -> String {
        self.entries
            .iter()
            .map(|(e, l)| format!("{}:{}", e.as_str(), l))
            .collect::<Vec<_>>()
            .join(",")
    }

    pub fn decode(text: &str) -> Self {
        let mut entries = Vec::new();
        for part in text.split(',') {
            if let Some((k, v)) = part.split_once(':')
                && let Some(e) = ApothEnchant::parse(k)
                && let Ok(lvl) = v.parse::<u8>()
                && lvl >= 1
            {
                entries.push((e, lvl.min(e.max_level())));
            }
        }
        Self { entries }
    }
}

pub fn roll_apoth_enchant(kind: Option<GearKind>, stats: EnchantTableStats, rng: &mut Rng) -> (ApothEnchant, u8) {
    let pool: &[ApothEnchant] = match kind {
        Some(GearKind::Weapon | GearKind::Ranged) => &[
            ApothEnchant::Capturing,
            ApothEnchant::Scavenger,
            ApothEnchant::KnowledgeOfTheAges,
            ApothEnchant::BerserkersFury,
        ],
        Some(GearKind::Armor | GearKind::Shield) => &[
            ApothEnchant::ReflectiveDefenses,
            ApothEnchant::LifeMending,
            ApothEnchant::BerserkersFury,
        ],
        Some(GearKind::Tool) => &[
            ApothEnchant::MinersFervor,
            ApothEnchant::BoonOfTheEarth,
            ApothEnchant::LifeMending,
        ],
        None => &ApothEnchant::ALL,
    };
    let ench = pool[rng.next_bounded(pool.len() as u64) as usize];
    let power_ratio = ((stats.eterna + stats.arcana * 0.5) / 80.0).clamp(0.1, 1.0);
    let max_l = ench.max_level();
    let lvl = ((max_l as f32 * power_ratio).ceil() as u8).clamp(1, max_l);
    (ench, lvl)
}

fn roman(n: u8) -> &'static str {
    match n {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        5 => "V",
        _ => "V+",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Mythic,
}

impl Rarity {
    pub const ALL: [Rarity; 5] = [
        Rarity::Common,
        Rarity::Uncommon,
        Rarity::Rare,
        Rarity::Epic,
        Rarity::Mythic,
    ];

    pub fn index(self) -> usize {
        match self {
            Rarity::Common => 0,
            Rarity::Uncommon => 1,
            Rarity::Rare => 2,
            Rarity::Epic => 3,
            Rarity::Mythic => 4,
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            Rarity::Common => Some(Rarity::Uncommon),
            Rarity::Uncommon => Some(Rarity::Rare),
            Rarity::Rare => Some(Rarity::Epic),
            Rarity::Epic => Some(Rarity::Mythic),
            Rarity::Mythic => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Rarity::Common => "common",
            Rarity::Uncommon => "uncommon",
            Rarity::Rare => "rare",
            Rarity::Epic => "epic",
            Rarity::Mythic => "mythic",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Rarity::Common => "Common",
            Rarity::Uncommon => "Uncommon",
            Rarity::Rare => "Rare",
            Rarity::Epic => "Epic",
            Rarity::Mythic => "Mythic",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "common" => Some(Rarity::Common),
            "uncommon" => Some(Rarity::Uncommon),
            "rare" => Some(Rarity::Rare),
            "epic" => Some(Rarity::Epic),
            "mythic" => Some(Rarity::Mythic),
            _ => None,
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Rarity::Common => 0x808080,
            Rarity::Uncommon => 0x33FF33,
            Rarity::Rare => 0x5555FF,
            Rarity::Epic => 0xBB00BB,
            Rarity::Mythic => 0xED7014,
        }
    }

    pub fn material_path(self) -> &'static str {
        match self {
            Rarity::Common => "mysterious_scrap_metal",
            Rarity::Uncommon => "timeworn_fabric",
            Rarity::Rare => "luminous_crystal_shard",
            Rarity::Epic => "arcane_sands",
            Rarity::Mythic => "godforged_pearl",
        }
    }

    pub fn material_id(self) -> &'static str {
        match self {
            Rarity::Common => "apotheosis:mysterious_scrap_metal",
            Rarity::Uncommon => "apotheosis:timeworn_fabric",
            Rarity::Rare => "apotheosis:luminous_crystal_shard",
            Rarity::Epic => "apotheosis:arcane_sands",
            Rarity::Mythic => "apotheosis:godforged_pearl",
        }
    }

    pub fn from_material_id(id: &str) -> Option<Self> {
        match id {
            "apotheosis:mysterious_scrap_metal" => Some(Rarity::Common),
            "apotheosis:timeworn_fabric" => Some(Rarity::Uncommon),
            "apotheosis:luminous_crystal_shard" => Some(Rarity::Rare),
            "apotheosis:arcane_sands" => Some(Rarity::Epic),
            "apotheosis:godforged_pearl" => Some(Rarity::Mythic),
            _ => None,
        }
    }

    pub fn stat_multiplier(self) -> f32 {
        match self {
            Rarity::Common => 1.0,
            Rarity::Uncommon => 1.4,
            Rarity::Rare => 1.9,
            Rarity::Epic => 2.6,
            Rarity::Mythic => 3.5,
        }
    }

    pub fn max_sockets(self) -> usize {
        match self {
            Rarity::Common => 0,
            Rarity::Uncommon => 1,
            Rarity::Rare => 2,
            Rarity::Epic => 3,
            Rarity::Mythic => 4,
        }
    }

    pub fn secondary_affix_count(self) -> usize {
        match self {
            Rarity::Common => 0,
            Rarity::Uncommon => 1,
            Rarity::Rare => 1,
            Rarity::Epic => 2,
            Rarity::Mythic => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorldTier {
    Haven,
    Frontier,
    Ascent,
    Summit,
    Pinnacle,
}

impl WorldTier {
    pub const ALL: [WorldTier; 5] = [
        WorldTier::Haven,
        WorldTier::Frontier,
        WorldTier::Ascent,
        WorldTier::Summit,
        WorldTier::Pinnacle,
    ];

    pub fn index(self) -> usize {
        match self {
            WorldTier::Haven => 0,
            WorldTier::Frontier => 1,
            WorldTier::Ascent => 2,
            WorldTier::Summit => 3,
            WorldTier::Pinnacle => 4,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            WorldTier::Haven => "haven",
            WorldTier::Frontier => "frontier",
            WorldTier::Ascent => "ascent",
            WorldTier::Summit => "summit",
            WorldTier::Pinnacle => "pinnacle",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            WorldTier::Haven => "Haven",
            WorldTier::Frontier => "Frontier",
            WorldTier::Ascent => "Ascent",
            WorldTier::Summit => "Summit",
            WorldTier::Pinnacle => "Pinnacle",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            WorldTier::Haven => 0x80C880,
            WorldTier::Frontier => 0x55AAFF,
            WorldTier::Ascent => 0xAA66FF,
            WorldTier::Summit => 0xFF8833,
            WorldTier::Pinnacle => 0xFF4444,
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "haven" => Some(WorldTier::Haven),
            "frontier" => Some(WorldTier::Frontier),
            "ascent" => Some(WorldTier::Ascent),
            "summit" => Some(WorldTier::Summit),
            "pinnacle" => Some(WorldTier::Pinnacle),
            _ => None,
        }
    }

    pub fn loot_chance(self) -> f32 {
        match self {
            WorldTier::Haven => 0.08,
            WorldTier::Frontier => 0.14,
            WorldTier::Ascent => 0.22,
            WorldTier::Summit => 0.30,
            WorldTier::Pinnacle => 0.40,
        }
    }

    pub fn mob_damage_scale(self) -> f32 {
        match self {
            WorldTier::Haven => 1.0,
            WorldTier::Frontier => 1.25,
            WorldTier::Ascent => 1.55,
            WorldTier::Summit => 1.95,
            WorldTier::Pinnacle => 2.50,
        }
    }

    pub fn boss_spawn_chance(self) -> f32 {
        match self {
            WorldTier::Haven => 0.03,
            WorldTier::Frontier => 0.05,
            WorldTier::Ascent => 0.07,
            WorldTier::Summit => 0.09,
            WorldTier::Pinnacle => 0.12,
        }
    }

    pub fn roll_rarity(self, roll: f32) -> Rarity {
        let p = roll.clamp(0.0, 0.999_999);
        let weights: [f32; 5] = match self {
            WorldTier::Haven => [0.65, 0.28, 0.07, 0.0, 0.0],
            WorldTier::Frontier => [0.40, 0.38, 0.18, 0.04, 0.0],
            WorldTier::Ascent => [0.20, 0.35, 0.30, 0.13, 0.02],
            WorldTier::Summit => [0.08, 0.22, 0.36, 0.26, 0.08],
            WorldTier::Pinnacle => [0.02, 0.10, 0.28, 0.38, 0.22],
        };
        let mut acc = 0.0;
        for (i, &w) in weights.iter().enumerate() {
            acc += w;
            if p < acc {
                return Rarity::ALL[i];
            }
        }
        Rarity::Mythic
    }
}

pub fn encode_world_tier(tier: WorldTier) -> String {
    tier.as_str().to_owned()
}

pub fn decode_world_tier(bytes: &[u8]) -> WorldTier {
    std::str::from_utf8(bytes)
        .ok()
        .and_then(WorldTier::parse)
        .unwrap_or(WorldTier::Haven)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldProgression {
    pub bosses_killed: u32,
    pub mobs_killed: u32,
    pub wither_killed: bool,
    pub dragon_killed: bool,
}

impl WorldProgression {
    pub fn is_unlocked(&self, tier: WorldTier) -> bool {
        match tier {
            WorldTier::Haven => true,
            WorldTier::Frontier => self.bosses_killed >= 1 || self.mobs_killed >= 15,
            WorldTier::Ascent => self.bosses_killed >= 3 || self.mobs_killed >= 60,
            WorldTier::Summit => self.bosses_killed >= 6 || self.wither_killed,
            WorldTier::Pinnacle => self.bosses_killed >= 10 || self.dragon_killed,
        }
    }

    pub fn requirement_text(tier: WorldTier) -> &'static str {
        match tier {
            WorldTier::Haven => "Unlocked by default",
            WorldTier::Frontier => "Defeat 1 Boss or 15 Mobs",
            WorldTier::Ascent => "Defeat 3 Bosses or 60 Mobs",
            WorldTier::Summit => "Defeat 6 Bosses or the Wither",
            WorldTier::Pinnacle => "Defeat 10 Bosses or Ender Dragon",
        }
    }

    pub fn highest_unlocked(&self) -> WorldTier {
        let mut best = WorldTier::Haven;
        for tier in WorldTier::ALL {
            if self.is_unlocked(tier) {
                best = tier;
            }
        }
        best
    }

    pub fn encode(&self) -> String {
        format!(
            "v1|{}|{}|{}|{}",
            self.bosses_killed,
            self.mobs_killed,
            if self.wither_killed { 1 } else { 0 },
            if self.dragon_killed { 1 } else { 0 }
        )
    }

    pub fn decode(bytes: &[u8]) -> Self {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return Self::default();
        };
        let mut parts = text.trim().split('|');
        if parts.next() != Some("v1") {
            return Self::default();
        }
        let bosses_killed = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let mobs_killed = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let wither_killed = parts.next() == Some("1");
        let dragon_killed = parts.next() == Some("1");
        Self {
            bosses_killed,
            mobs_killed,
            wither_killed,
            dragon_killed,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BossSpec {
    pub name: String,
    pub rarity: Rarity,
    pub max_health: f64,
    pub attack_damage: f64,
    pub armor: f64,
    pub knockback_res: f64,
    pub weapon_id: &'static str,
    pub helmet_id: &'static str,
    pub chest_id: &'static str,
    pub legs_id: &'static str,
    pub boots_id: &'static str,
}

const BOSS_NAMES: [&str; 12] = [
    "Malakor", "Vexaris", "Kragthar", "Seraphina", "Dreadnought", "Mordecai",
    "Valyria", "Thornbane", "Ignis", "Azrael", "Nyxara", "Aurelius",
];

const BOSS_TITLES: [&str; 10] = [
    "the Undying", "the Ravager", "Bane of Kings", "the Warbringer", "Soulreaver",
    "the Ironclad", "Harbinger of Ruin", "the Cursed", "the Ascendant", "the Eternal",
];

pub fn boss_tag(rarity: Rarity) -> &'static str {
    match rarity {
        Rarity::Common => "apotheosis:boss_common",
        Rarity::Uncommon => "apotheosis:boss_uncommon",
        Rarity::Rare => "apotheosis:boss_rare",
        Rarity::Epic => "apotheosis:boss_epic",
        Rarity::Mythic => "apotheosis:boss_mythic",
    }
}

pub fn parse_boss_tag(tag: &str) -> Option<Rarity> {
    match tag {
        "apotheosis:boss_common" => Some(Rarity::Common),
        "apotheosis:boss_uncommon" => Some(Rarity::Uncommon),
        "apotheosis:boss_rare" => Some(Rarity::Rare),
        "apotheosis:boss_epic" => Some(Rarity::Epic),
        "apotheosis:boss_mythic" => Some(Rarity::Mythic),
        _ => None,
    }
}

pub fn is_boss_eligible_mob(kind: &str) -> bool {
    matches!(
        kind,
        "minecraft:zombie"
            | "minecraft:husk"
            | "minecraft:drowned"
            | "minecraft:skeleton"
            | "minecraft:stray"
            | "minecraft:wither_skeleton"
            | "minecraft:pillager"
            | "minecraft:vindicator"
            | "minecraft:piglin_brute"
    )
}

pub fn roll_boss(tier: WorldTier, rng: &mut Rng) -> BossSpec {
    let rolled = tier.roll_rarity((rng.next_f32() * 0.75 + 0.25).min(0.999));
    let rarity = if rolled < Rarity::Uncommon {
        Rarity::Uncommon
    } else {
        rolled
    };
    let m = rarity.stat_multiplier() as f64;
    let name = format!(
        "[{}] {} {}",
        rarity.display_name(),
        BOSS_NAMES[rng.next_bounded(BOSS_NAMES.len() as u64) as usize],
        BOSS_TITLES[rng.next_bounded(BOSS_TITLES.len() as u64) as usize]
    );
    let (weapon_id, helmet_id, chest_id, legs_id, boots_id) = match rarity {
        Rarity::Common | Rarity::Uncommon => (
            "minecraft:iron_sword", "minecraft:iron_helmet", "minecraft:iron_chestplate",
            "minecraft:iron_leggings", "minecraft:iron_boots",
        ),
        Rarity::Rare | Rarity::Epic => (
            "minecraft:diamond_sword", "minecraft:diamond_helmet", "minecraft:diamond_chestplate",
            "minecraft:diamond_leggings", "minecraft:diamond_boots",
        ),
        Rarity::Mythic => (
            "minecraft:netherite_sword", "minecraft:netherite_helmet", "minecraft:netherite_chestplate",
            "minecraft:netherite_leggings", "minecraft:netherite_boots",
        ),
    };
    BossSpec {
        name,
        rarity,
        max_health: (35.0 * m).round(),
        attack_damage: (4.5 * m).round(),
        armor: (6.0 * m).min(24.0).round(),
        knockback_res: (0.25 * m).min(0.85),
        weapon_id,
        helmet_id,
        chest_id,
        legs_id,
        boots_id,
    }
}

pub fn chest_loot_bonus_chance(table_id: &str, tier: WorldTier) -> f32 {
    if !table_id.starts_with("minecraft:chests/") {
        return 0.0;
    }
    let base = if table_id.contains("end_city")
        || table_id.contains("bastion")
        || table_id.contains("ancient_city")
    {
        0.55
    } else if table_id.contains("stronghold")
        || table_id.contains("nether_bridge")
        || table_id.contains("woodland_mansion")
    {
        0.40
    } else if table_id.contains("simple_dungeon")
        || table_id.contains("mineshaft")
        || table_id.contains("desert_pyramid")
        || table_id.contains("jungle_temple")
        || table_id.contains("buried_treasure")
        || table_id.contains("pillager_outpost")
    {
        0.30
    } else {
        0.15
    };
    (base + tier.index() as f32 * 0.08).min(0.90)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructureKind {
    BossTower,
    RogueDungeon,
}

impl StructureKind {
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "tower" | "boss_tower" => Some(StructureKind::BossTower),
            "dungeon" | "rogue_dungeon" => Some(StructureKind::RogueDungeon),
            _ => None,
        }
    }
}

pub fn is_natural_terrain_block(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:air"
            | "minecraft:cave_air"
            | "minecraft:void_air"
            | "minecraft:water"
            | "minecraft:lava"
            | "minecraft:stone"
            | "minecraft:deepslate"
            | "minecraft:granite"
            | "minecraft:diorite"
            | "minecraft:andesite"
            | "minecraft:tuff"
            | "minecraft:calcite"
            | "minecraft:dripstone_block"
            | "minecraft:bedrock"
            | "minecraft:netherrack"
            | "minecraft:end_stone"
            | "minecraft:basalt"
            | "minecraft:smooth_basalt"
            | "minecraft:blackstone"
            | "minecraft:dirt"
            | "minecraft:coarse_dirt"
            | "minecraft:rooted_dirt"
            | "minecraft:grass_block"
            | "minecraft:podzol"
            | "minecraft:mycelium"
            | "minecraft:mud"
            | "minecraft:clay"
            | "minecraft:gravel"
            | "minecraft:sand"
            | "minecraft:red_sand"
            | "minecraft:sandstone"
            | "minecraft:red_sandstone"
            | "minecraft:terracotta"
            | "minecraft:snow"
            | "minecraft:snow_block"
            | "minecraft:ice"
            | "minecraft:packed_ice"
            | "minecraft:blue_ice"
            | "minecraft:moss_block"
            | "minecraft:short_grass"
            | "minecraft:tall_grass"
            | "minecraft:fern"
            | "minecraft:large_fern"
            | "minecraft:dead_bush"
            | "minecraft:dandelion"
            | "minecraft:poppy"
            | "minecraft:seagrass"
            | "minecraft:tall_seagrass"
            | "minecraft:kelp"
            | "minecraft:kelp_plant"
            | "minecraft:brown_mushroom"
            | "minecraft:red_mushroom"
            | "minecraft:vine"
            | "minecraft:glow_lichen"
            | "minecraft:moss_carpet"
            | "minecraft:coal_ore"
            | "minecraft:deepslate_coal_ore"
            | "minecraft:iron_ore"
            | "minecraft:deepslate_iron_ore"
            | "minecraft:copper_ore"
            | "minecraft:deepslate_copper_ore"
            | "minecraft:gold_ore"
            | "minecraft:deepslate_gold_ore"
            | "minecraft:redstone_ore"
            | "minecraft:deepslate_redstone_ore"
            | "minecraft:emerald_ore"
            | "minecraft:deepslate_emerald_ore"
            | "minecraft:lapis_ore"
            | "minecraft:deepslate_lapis_ore"
            | "minecraft:diamond_ore"
            | "minecraft:deepslate_diamond_ore"
    )
}

pub fn structure_blocks(kind: StructureKind) -> Vec<([i32; 3], &'static str)> {
    let mut blocks = Vec::new();
    match kind {
        StructureKind::BossTower => {
            for dx in -3i32..=3 {
                for dz in -3i32..=3 {
                    let edge = dx.abs() == 3 || dz.abs() == 3;
                    let corner = dx.abs() == 3 && dz.abs() == 3;
                    blocks.push(([dx, 0, dz], if edge { "minecraft:deepslate_bricks" } else { "minecraft:stone_bricks" }));
                    for dy in 1..=7 {
                        let door = dz == -3 && dx == 0 && (dy == 1 || dy == 2);
                        let window = !corner && edge && (dx == 0 || dz == 0) && dy == 4;
                        if corner {
                            blocks.push(([dx, dy, dz], "minecraft:deepslate_bricks"));
                        } else if edge {
                            if door {
                                blocks.push(([dx, dy, dz], "minecraft:air"));
                            } else if window {
                                blocks.push(([dx, dy, dz], "minecraft:iron_bars"));
                            } else {
                                let brick = if (dx + dy + dz) % 3 == 0 {
                                    "minecraft:mossy_stone_bricks"
                                } else {
                                    "minecraft:stone_bricks"
                                };
                                blocks.push(([dx, dy, dz], brick));
                            }
                        } else {
                            blocks.push(([dx, dy, dz], "minecraft:air"));
                        }
                    }
                    blocks.push(([dx, 8, dz], "minecraft:deepslate_tiles"));
                    if edge && ((dx + dz) & 1 == 0) {
                        blocks.push(([dx, 9, dz], "minecraft:deepslate_bricks"));
                    }
                }
            }
            blocks.push(([0, 1, 0], "minecraft:spawner"));
            blocks.push(([0, 1, 2], "minecraft:chest"));
            blocks.push(([-2, 1, -2], "minecraft:lantern"));
            blocks.push(([2, 1, -2], "minecraft:lantern"));
            blocks.push(([0, 9, 0], "minecraft:crying_obsidian"));
            blocks.push(([0, 10, 0], "minecraft:lantern"));
        }
        StructureKind::RogueDungeon => {
            for dx in -3i32..=3 {
                for dz in -3i32..=3 {
                    let edge = dx.abs() == 3 || dz.abs() == 3;
                    blocks.push(([dx, 0, dz], if (dx + dz) % 2 == 0 { "minecraft:cobbled_deepslate" } else { "minecraft:mossy_cobblestone" }));
                    for dy in 1..=3 {
                        if edge {
                            blocks.push(([dx, dy, dz], "minecraft:deepslate_bricks"));
                        } else {
                            blocks.push(([dx, dy, dz], "minecraft:air"));
                        }
                    }
                    blocks.push(([dx, 4, dz], "minecraft:deepslate_bricks"));
                }
            }
            blocks.push(([0, 1, 0], "minecraft:spawner"));
            blocks.push(([-2, 1, 2], "minecraft:chest"));
            blocks.push(([2, 1, -2], "minecraft:chest"));
            blocks.push(([-2, 2, -2], "minecraft:torch"));
            blocks.push(([2, 2, 2], "minecraft:torch"));
        }
    }
    blocks
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GearKind {
    Weapon,
    Ranged,
    Armor,
    Shield,
    Tool,
}

impl GearKind {
    pub fn as_str(self) -> &'static str {
        match self {
            GearKind::Weapon => "weapon",
            GearKind::Ranged => "ranged",
            GearKind::Armor => "armor",
            GearKind::Shield => "shield",
            GearKind::Tool => "tool",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "weapon" | "melee" => Some(GearKind::Weapon),
            "ranged" | "bow" => Some(GearKind::Ranged),
            "armor" => Some(GearKind::Armor),
            "shield" => Some(GearKind::Shield),
            "tool" => Some(GearKind::Tool),
            _ => None,
        }
    }

    pub fn try_from_item_id(id: &str) -> Option<Self> {
        let name = id.strip_prefix("minecraft:").unwrap_or(id);
        if name.ends_with("_sword") || name == "trident" || name == "mace" {
            return Some(GearKind::Weapon);
        }
        if name == "bow" || name == "crossbow" {
            return Some(GearKind::Ranged);
        }
        if name == "shield" {
            return Some(GearKind::Shield);
        }
        if name.ends_with("_helmet")
            || name.ends_with("_chestplate")
            || name.ends_with("_leggings")
            || name.ends_with("_boots")
            || name == "turtle_helmet"
        {
            return Some(GearKind::Armor);
        }
        if name.ends_with("_pickaxe")
            || name.ends_with("_axe")
            || name.ends_with("_shovel")
            || name.ends_with("_hoe")
        {
            return Some(GearKind::Tool);
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AffixKind {
    AttackDamage,
    CritChance,
    CritDamage,
    LifeSteal,
    ArmorDefense,
    DamageReduction,
    MiningSpeed,
    ArrowDamage,
}

impl AffixKind {
    pub fn as_str(self) -> &'static str {
        match self {
            AffixKind::AttackDamage => "dmg",
            AffixKind::CritChance => "crit_c",
            AffixKind::CritDamage => "crit_d",
            AffixKind::LifeSteal => "lifesteal",
            AffixKind::ArmorDefense => "def",
            AffixKind::DamageReduction => "dr",
            AffixKind::MiningSpeed => "mine",
            AffixKind::ArrowDamage => "arrow",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "dmg" => Some(AffixKind::AttackDamage),
            "crit_c" => Some(AffixKind::CritChance),
            "crit_d" => Some(AffixKind::CritDamage),
            "lifesteal" => Some(AffixKind::LifeSteal),
            "def" => Some(AffixKind::ArmorDefense),
            "dr" => Some(AffixKind::DamageReduction),
            "mine" => Some(AffixKind::MiningSpeed),
            "arrow" => Some(AffixKind::ArrowDamage),
            _ => None,
        }
    }

    pub fn format_value(self, value: f32) -> String {
        match self {
            AffixKind::AttackDamage => format!("+{value:.1} Attack Damage"),
            AffixKind::CritChance => format!("+{value:.0}% Crit Chance"),
            AffixKind::CritDamage => format!("+{value:.0}% Crit Damage"),
            AffixKind::LifeSteal => format!("+{value:.0}% Life Steal"),
            AffixKind::ArmorDefense => format!("+{value:.1} Armor Defense"),
            AffixKind::DamageReduction => format!("+{value:.0}% Damage Reduction"),
            AffixKind::MiningSpeed => format!("+{value:.1} Mining Speed"),
            AffixKind::ArrowDamage => format!("+{value:.1} Arrow Damage"),
        }
    }

    pub fn max_for_rarity(self, rarity: Rarity) -> f32 {
        let m = rarity.stat_multiplier();
        match self {
            AffixKind::AttackDamage => round1(3.2 * m),
            AffixKind::CritChance => round1((10.0 * m).min(55.0)),
            AffixKind::CritDamage => round1((18.0 * m).min(95.0)),
            AffixKind::LifeSteal => round1((4.0 * m).min(20.0)),
            AffixKind::ArmorDefense => round1(2.4 * m),
            AffixKind::DamageReduction => round1((4.0 * m).min(18.0)),
            AffixKind::MiningSpeed => round1(2.2 * m),
            AffixKind::ArrowDamage => round1(3.0 * m),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affix {
    pub kind: AffixKind,
    pub value: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GemStat {
    Damage,
    Defense,
    MiningSpeed,
    CritChance,
    CritDamage,
    LifeSteal,
    ArrowDamage,
}

impl GemStat {
    pub fn as_str(self) -> &'static str {
        match self {
            GemStat::Damage => "Attack Damage",
            GemStat::Defense => "Armor Defense",
            GemStat::MiningSpeed => "Mining Speed",
            GemStat::CritChance => "% Crit Chance",
            GemStat::CritDamage => "% Crit Damage",
            GemStat::LifeSteal => "% Life Steal",
            GemStat::ArrowDamage => "Arrow Damage",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GemKind {
    Combatant,
    Guardian,
    Earth,
    Brawler,
    Tyrannical,
    Vampiric,
    Marksman,
}

impl GemKind {
    pub const ALL: [GemKind; 7] = [
        GemKind::Combatant,
        GemKind::Guardian,
        GemKind::Earth,
        GemKind::Brawler,
        GemKind::Tyrannical,
        GemKind::Vampiric,
        GemKind::Marksman,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            GemKind::Combatant => "combatant",
            GemKind::Guardian => "guardian",
            GemKind::Earth => "earth",
            GemKind::Brawler => "brawler",
            GemKind::Tyrannical => "tyrannical",
            GemKind::Vampiric => "vampiric",
            GemKind::Marksman => "marksman",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            GemKind::Combatant => "Gem of the Combatant",
            GemKind::Guardian => "Guardian Gem",
            GemKind::Earth => "Gem of the Earth",
            GemKind::Brawler => "Brawler's Gem",
            GemKind::Tyrannical => "Tyrannical Gem",
            GemKind::Vampiric => "Vampiric Gem",
            GemKind::Marksman => "Marksman's Gem",
        }
    }

    pub fn item_id(self) -> &'static str {
        match self {
            GemKind::Combatant => "apotheosis:gem_combatant",
            GemKind::Guardian => "apotheosis:gem_guardian",
            GemKind::Earth => "apotheosis:gem_earth",
            GemKind::Brawler => "apotheosis:gem_brawler",
            GemKind::Tyrannical => "apotheosis:gem_tyrannical",
            GemKind::Vampiric => "apotheosis:gem_vampiric",
            GemKind::Marksman => "apotheosis:gem_marksman",
        }
    }

    pub fn from_item_id(id: &str) -> Option<Self> {
        match id {
            "apotheosis:gem_combatant" => Some(GemKind::Combatant),
            "apotheosis:gem_guardian" => Some(GemKind::Guardian),
            "apotheosis:gem_earth" => Some(GemKind::Earth),
            "apotheosis:gem_brawler" => Some(GemKind::Brawler),
            "apotheosis:gem_tyrannical" => Some(GemKind::Tyrannical),
            "apotheosis:gem_vampiric" => Some(GemKind::Vampiric),
            "apotheosis:gem_marksman" => Some(GemKind::Marksman),
            _ => None,
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "combatant" => Some(GemKind::Combatant),
            "guardian" => Some(GemKind::Guardian),
            "earth" => Some(GemKind::Earth),
            "brawler" => Some(GemKind::Brawler),
            "tyrannical" => Some(GemKind::Tyrannical),
            "vampiric" => Some(GemKind::Vampiric),
            "marksman" => Some(GemKind::Marksman),
            _ => None,
        }
    }

    pub fn stat(self) -> GemStat {
        match self {
            GemKind::Combatant => GemStat::Damage,
            GemKind::Guardian => GemStat::Defense,
            GemKind::Earth => GemStat::MiningSpeed,
            GemKind::Brawler => GemStat::CritChance,
            GemKind::Tyrannical => GemStat::CritDamage,
            GemKind::Vampiric => GemStat::LifeSteal,
            GemKind::Marksman => GemStat::ArrowDamage,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gem {
    pub kind: GemKind,
    pub rarity: Rarity,
}

impl Gem {
    pub fn bonus(self) -> f32 {
        let base = match self.kind {
            GemKind::Combatant => 1.5,
            GemKind::Guardian => 1.5,
            GemKind::Earth => 1.0,
            GemKind::Brawler => 5.0,
            GemKind::Tyrannical => 10.0,
            GemKind::Vampiric => 2.5,
            GemKind::Marksman => 1.8,
        };
        round1(base * self.rarity.stat_multiplier())
    }
}

const PREFIXES: [&str; 10] = [
    "Savage", "Runic", "Tempered", "Arcane", "Gilded",
    "Fierce", "Warded", "Astral", "Mythforged", "Sovereign",
];

const SUFFIXES: [&str; 10] = [
    "of the Titan", "of Fury", "of the Bastion", "of Ruin", "of Precision",
    "of the Vanguard", "of Dawn", "of the Abyss", "of Supremacy", "of Eternity",
];

#[derive(Clone, Debug, PartialEq)]
pub struct GearData {
    pub kind: GearKind,
    pub rarity: Rarity,
    pub base_bonus: f32,
    pub affixes: Vec<Affix>,
    pub sockets: usize,
    pub gems: Vec<Gem>,
    pub title: String,
}

impl GearData {
    pub fn roll(kind: GearKind, rarity: Rarity, rng: &mut Rng) -> Self {
        let mult = rarity.stat_multiplier();
        let jitter = 0.85 + rng.next_f32() * 0.35;
        let base = match kind {
            GearKind::Weapon => 2.0 * mult * jitter,
            GearKind::Ranged => 1.8 * mult * jitter,
            GearKind::Armor => 1.5 * mult * jitter,
            GearKind::Shield => 1.6 * mult * jitter,
            GearKind::Tool => 1.2 * mult * jitter,
        };
        let affixes = roll_secondary_affixes(kind, rarity, rng);
        let max_s = rarity.max_sockets();
        let sockets = if max_s == 0 {
            0
        } else {
            1 + (rng.next_bounded(max_s as u64) as usize)
        };
        let prefix = PREFIXES[rng.next_bounded(PREFIXES.len() as u64) as usize];
        let suffix = SUFFIXES[rng.next_bounded(SUFFIXES.len() as u64) as usize];
        let title = if rarity >= Rarity::Rare {
            format!("{prefix} {} {suffix}", rarity.display_name())
        } else {
            format!("{prefix} {}", rarity.display_name())
        };
        Self {
            kind,
            rarity,
            base_bonus: round1(base),
            affixes,
            sockets,
            gems: Vec::new(),
            title,
        }
    }

    pub fn damage_bonus(&self) -> f32 {
        let base = if self.kind == GearKind::Weapon { self.base_bonus } else { 0.0 };
        let affix_sum: f32 = self.affixes.iter().filter(|a| a.kind == AffixKind::AttackDamage).map(|a| a.value).sum();
        let gem_sum: f32 = self.gems.iter().filter(|g| g.kind == GemKind::Combatant).map(|g| g.bonus()).sum();
        base + affix_sum + gem_sum
    }

    pub fn arrow_damage_bonus(&self) -> f32 {
        let base = if self.kind == GearKind::Ranged { self.base_bonus } else { 0.0 };
        let affix_sum: f32 = self.affixes.iter().filter(|a| a.kind == AffixKind::ArrowDamage).map(|a| a.value).sum();
        let gem_sum: f32 = self.gems.iter().filter(|g| g.kind == GemKind::Marksman).map(|g| g.bonus()).sum();
        base + affix_sum + gem_sum
    }

    pub fn crit_chance(&self) -> f32 {
        let affix_sum: f32 = self.affixes.iter().filter(|a| a.kind == AffixKind::CritChance).map(|a| a.value).sum();
        let gem_sum: f32 = self.gems.iter().filter(|g| g.kind == GemKind::Brawler).map(|g| g.bonus()).sum();
        (affix_sum + gem_sum).min(100.0)
    }

    pub fn crit_damage(&self) -> f32 {
        let affix_sum: f32 = self.affixes.iter().filter(|a| a.kind == AffixKind::CritDamage).map(|a| a.value).sum();
        let gem_sum: f32 = self.gems.iter().filter(|g| g.kind == GemKind::Tyrannical).map(|g| g.bonus()).sum();
        affix_sum + gem_sum
    }

    pub fn life_steal(&self) -> f32 {
        let affix_sum: f32 = self.affixes.iter().filter(|a| a.kind == AffixKind::LifeSteal).map(|a| a.value).sum();
        let gem_sum: f32 = self.gems.iter().filter(|g| g.kind == GemKind::Vampiric).map(|g| g.bonus()).sum();
        (affix_sum + gem_sum).min(40.0)
    }

    pub fn defense_bonus(&self) -> f32 {
        let base = if matches!(self.kind, GearKind::Armor | GearKind::Shield) { self.base_bonus } else { 0.0 };
        let affix_sum: f32 = self.affixes.iter().filter(|a| a.kind == AffixKind::ArmorDefense).map(|a| a.value).sum();
        let gem_sum: f32 = self.gems.iter().filter(|g| g.kind == GemKind::Guardian).map(|g| g.bonus()).sum();
        base + affix_sum + gem_sum
    }

    pub fn damage_reduction(&self) -> f32 {
        let affix_sum: f32 = self.affixes.iter().filter(|a| a.kind == AffixKind::DamageReduction).map(|a| a.value).sum();
        affix_sum.min(25.0)
    }

    pub fn mining_bonus(&self) -> f32 {
        let base = if self.kind == GearKind::Tool { self.base_bonus } else { 0.0 };
        let affix_sum: f32 = self.affixes.iter().filter(|a| a.kind == AffixKind::MiningSpeed).map(|a| a.value).sum();
        let gem_sum: f32 = self.gems.iter().filter(|g| g.kind == GemKind::Earth).map(|g| g.bonus()).sum();
        base + affix_sum + gem_sum
    }

    pub fn tooltip_lines(&self) -> Vec<(String, u32)> {
        let mut lines = Vec::new();
        let header = if self.title.is_empty() {
            format!("{} Affix Item", self.rarity.display_name())
        } else {
            self.title.clone()
        };
        lines.push((header, self.rarity.color()));
        let stat_name = match self.kind {
            GearKind::Weapon => "Attack Damage",
            GearKind::Ranged => "Arrow Damage",
            GearKind::Armor | GearKind::Shield => "Armor Defense",
            GearKind::Tool => "Mining Speed",
        };
        lines.push((format!("+{:.1} {}", self.base_bonus, stat_name), 0x55AAFF));
        for affix in &self.affixes {
            lines.push((affix.kind.format_value(affix.value), 0x88CCFF));
        }
        for gem in &self.gems {
            lines.push((
                format!(
                    "[*] {} ({}) +{:.1} {}",
                    gem.kind.display_name(),
                    gem.rarity.display_name(),
                    gem.bonus(),
                    gem.kind.stat().as_str()
                ),
                gem.rarity.color(),
            ));
        }
        let empty = self.sockets.saturating_sub(self.gems.len());
        for _ in 0..empty {
            lines.push(("[ ] Empty Socket".to_owned(), 0x999999));
        }
        lines
    }

    pub fn encode(&self) -> String {
        let tenths = (self.base_bonus * 10.0).round() as i32;
        let gems = self.gems.iter().map(|g| format!("{}:{}", g.kind.as_str(), g.rarity.as_str())).collect::<Vec<_>>().join(",");
        let affixes = self.affixes.iter().map(|a| format!("{}:{}", a.kind.as_str(), (a.value * 10.0).round() as i32)).collect::<Vec<_>>().join(",");
        let safe_title = self.title.replace('|', " ");
        format!("v2|{}|{}|{}|{}|{}|{}|{}", self.kind.as_str(), self.rarity.as_str(), tenths, self.sockets, gems, affixes, safe_title)
    }

    pub fn decode(text: &str) -> Option<Self> {
        let mut parts = text.split('|');
        let ver = parts.next()?;
        if ver != "v1" && ver != "v2" {
            return None;
        }
        let kind = GearKind::parse(parts.next()?)?;
        let rarity = Rarity::parse(parts.next()?)?;
        let tenths: i32 = parts.next()?.parse().ok()?;
        let sockets: usize = parts.next()?.parse().ok()?;
        let gems_part = parts.next().unwrap_or("");
        let mut gems = Vec::new();
        if !gems_part.is_empty() {
            for entry in gems_part.split(',') {
                let (k, r) = entry.split_once(':')?;
                gems.push(Gem { kind: GemKind::parse(k)?, rarity: Rarity::parse(r)? });
            }
        }
        let mut affixes = Vec::new();
        let mut title = String::new();
        if ver == "v2" {
            let affixes_part = parts.next().unwrap_or("");
            if !affixes_part.is_empty() {
                for entry in affixes_part.split(',') {
                    let (k, v) = entry.split_once(':')?;
                    let val: i32 = v.parse().ok()?;
                    affixes.push(Affix { kind: AffixKind::parse(k)?, value: (val as f32) / 10.0 });
                }
            }
            title = parts.next().unwrap_or("").to_owned();
        }
        Some(Self { kind, rarity, base_bonus: (tenths as f32) / 10.0, affixes, sockets, gems, title })
    }
}

fn roll_secondary_affixes(kind: GearKind, rarity: Rarity, rng: &mut Rng) -> Vec<Affix> {
    let count = rarity.secondary_affix_count();
    if count == 0 {
        return Vec::new();
    }
    let pool: &[AffixKind] = match kind {
        GearKind::Weapon => &[AffixKind::CritChance, AffixKind::CritDamage, AffixKind::LifeSteal],
        GearKind::Ranged => &[AffixKind::CritChance, AffixKind::CritDamage, AffixKind::ArrowDamage],
        GearKind::Armor | GearKind::Shield => &[AffixKind::DamageReduction, AffixKind::ArmorDefense],
        GearKind::Tool => &[AffixKind::MiningSpeed, AffixKind::CritChance],
    };
    let mut chosen = Vec::new();
    let mult = rarity.stat_multiplier();
    for _ in 0..count {
        let pick = pool[rng.next_bounded(pool.len() as u64) as usize];
        if chosen.iter().any(|a: &Affix| a.kind == pick) {
            continue;
        }
        let jitter = 0.75 + rng.next_f32() * 0.45;
        let raw = match pick {
            AffixKind::AttackDamage => 1.5 * mult * jitter,
            AffixKind::CritChance => (7.0 * mult * jitter).min(50.0),
            AffixKind::CritDamage => (12.0 * mult * jitter).min(85.0),
            AffixKind::LifeSteal => (2.5 * mult * jitter).min(18.0),
            AffixKind::ArmorDefense => 1.2 * mult * jitter,
            AffixKind::DamageReduction => (2.8 * mult * jitter).min(15.0),
            AffixKind::MiningSpeed => 1.0 * mult * jitter,
            AffixKind::ArrowDamage => 1.4 * mult * jitter,
        };
        chosen.push(Affix { kind: pick, value: round1(raw) });
    }
    chosen
}

#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed } }
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as u32 as f32) / ((1u32 << 24) as f32)
    }
    pub fn chance(&mut self, probability: f32) -> bool {
        if probability <= 0.0 { false } else if probability >= 1.0 { true } else { self.next_f32() < probability }
    }
    pub fn next_bounded(&mut self, bound: u64) -> u64 {
        if bound <= 1 { 0 } else { self.next_u64() % bound }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SalvageError { NotSalvageable, OutputFull }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotView { pub item_id: Option<String>, pub count: u32, pub max_stack: u32 }

impl SlotView {
    pub fn empty(max_stack: u32) -> Self { Self { item_id: None, count: 0, max_stack } }
}

pub fn salvage_yield(gear: Option<&GearData>, gem: Option<Gem>) -> Result<Vec<(String, u32)>, SalvageError> {
    if let Some(gear) = gear {
        let mut out = vec![(gear.rarity.material_id().to_owned(), 2)];
        if !gear.gems.is_empty() {
            out.push(("apotheosis:gem_dust".to_owned(), gear.gems.len() as u32 * 2));
        }
        return Ok(out);
    }
    if let Some(gem) = gem {
        return Ok(vec![("apotheosis:gem_dust".to_owned(), (gem.rarity.index() as u32) + 2)]);
    }
    Err(SalvageError::NotSalvageable)
}

pub fn place_salvage(slots: &mut [SlotView], yields: &[(String, u32)]) -> Result<(), SalvageError> {
    let mut trial = slots.to_vec();
    for (id, amount) in yields {
        let mut remaining = *amount;
        for slot in &mut trial {
            if remaining == 0 { break; }
            if slot.item_id.as_deref() == Some(id.as_str()) && slot.count < slot.max_stack {
                let add = (slot.max_stack - slot.count).min(remaining);
                slot.count += add;
                remaining -= add;
            }
        }
        for slot in &mut trial {
            if remaining == 0 { break; }
            if slot.item_id.is_none() {
                let add = slot.max_stack.min(remaining);
                slot.item_id = Some(id.clone());
                slot.count = add;
                remaining -= add;
            }
        }
        if remaining > 0 { return Err(SalvageError::OutputFull); }
    }
    slots.clone_from_slice(&trial);
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReforgeCost { pub material_count: u32, pub sigils: u32, pub xp_levels: i32 }

pub fn reforge_cost(rarity: Rarity) -> ReforgeCost {
    match rarity {
        Rarity::Common => ReforgeCost { material_count: 1, sigils: 1, xp_levels: 3 },
        Rarity::Uncommon => ReforgeCost { material_count: 2, sigils: 1, xp_levels: 5 },
        Rarity::Rare => ReforgeCost { material_count: 3, sigils: 2, xp_levels: 8 },
        Rarity::Epic => ReforgeCost { material_count: 4, sigils: 3, xp_levels: 12 },
        Rarity::Mythic => ReforgeCost { material_count: 5, sigils: 4, xp_levels: 18 },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReforgeError {
    NotEquipment, RarityTooHigh, MissingMaterial, MissingSigil, MissingXp,
    NoEmptySocket, NotAGem, MaxSocketsReached, NoSocketedGems,
}

pub struct ReforgeRequest<'a> {
    pub gear_id: &'a str,
    pub current: Option<&'a GearData>,
    pub target: Rarity,
    pub materials_available: u32,
    pub sigils_available: u32,
    pub xp_levels: i32,
    pub table_max: Rarity,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReforgeOutcome { pub gear: GearData, pub displaced_gems: Vec<Gem> }

pub fn apply_reforge(req: ReforgeRequest<'_>, rng: &mut Rng) -> Result<ReforgeOutcome, ReforgeError> {
    let kind = GearKind::try_from_item_id(req.gear_id).ok_or(ReforgeError::NotEquipment)?;
    if req.target > req.table_max || req.current.is_some_and(|g| g.rarity > req.table_max) {
        return Err(ReforgeError::RarityTooHigh);
    }
    let cost = reforge_cost(req.target);
    if req.materials_available < cost.material_count { return Err(ReforgeError::MissingMaterial); }
    if req.sigils_available < cost.sigils { return Err(ReforgeError::MissingSigil); }
    if req.xp_levels < cost.xp_levels { return Err(ReforgeError::MissingXp); }
    let displaced_gems = req.current.map(|g| g.gems.clone()).unwrap_or_default();
    let gear = GearData::roll(kind, req.target, rng);
    Ok(ReforgeOutcome { gear, displaced_gems })
}

pub fn socket_gem(gear: &mut GearData, gem: Gem) -> Result<(), ReforgeError> {
    if gear.gems.len() >= gear.sockets { return Err(ReforgeError::NoEmptySocket); }
    gear.gems.push(gem);
    Ok(())
}

pub fn add_socket(gear: &mut GearData) -> Result<(), ReforgeError> {
    if gear.sockets >= MAX_SOCKETS_HARD_CAP { return Err(ReforgeError::MaxSocketsReached); }
    gear.sockets += 1;
    Ok(())
}

pub fn withdraw_gems(gear: &mut GearData) -> Result<Vec<Gem>, ReforgeError> {
    if gear.gems.is_empty() { return Err(ReforgeError::NoSocketedGems); }
    Ok(std::mem::take(&mut gear.gems))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GemCutCost { pub dust: u32, pub material_count: u32, pub material_rarity: Rarity }

pub fn gem_cut_cost(current: Rarity) -> Option<GemCutCost> {
    let next = current.next()?;
    Some(GemCutCost { dust: (current.index() as u32 + 1) * 3, material_count: (current.index() as u32) + 2, material_rarity: next })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GemCutError { Mismatch, AlreadyMaxRarity, MissingDust, MissingMaterial }

pub fn apply_gem_cut(gem_a: Gem, gem_b: Gem, dust_available: u32, material_rarity: Option<Rarity>, materials_available: u32) -> Result<(Gem, GemCutCost), GemCutError> {
    if gem_a != gem_b { return Err(GemCutError::Mismatch); }
    let next = gem_a.rarity.next().ok_or(GemCutError::AlreadyMaxRarity)?;
    let cost = gem_cut_cost(gem_a.rarity).ok_or(GemCutError::AlreadyMaxRarity)?;
    if dust_available < cost.dust { return Err(GemCutError::MissingDust); }
    if material_rarity != Some(cost.material_rarity) || materials_available < cost.material_count {
        return Err(GemCutError::MissingMaterial);
    }
    Ok((Gem { kind: gem_a.kind, rarity: next }, cost))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AugmentMode { Upgrade, Reroll }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AugmentError { MissingSigil, MissingXp, AlreadyMaxed, NoSecondaryAffixes }

pub fn augment_xp_cost(rarity: Rarity) -> i32 {
    match rarity {
        Rarity::Common => 2, Rarity::Uncommon => 4, Rarity::Rare => 6, Rarity::Epic => 10, Rarity::Mythic => 14,
    }
}

pub fn apply_augment(gear: &mut GearData, mode: AugmentMode, sigils_available: u32, xp_levels: i32, rng: &mut Rng) -> Result<i32, AugmentError> {
    if sigils_available < 1 { return Err(AugmentError::MissingSigil); }
    let xp_cost = augment_xp_cost(gear.rarity);
    if xp_levels < xp_cost { return Err(AugmentError::MissingXp); }
    match mode {
        AugmentMode::Upgrade => {
            let mut improved = false;
            let base_cap = match gear.kind {
                GearKind::Weapon => AffixKind::AttackDamage.max_for_rarity(gear.rarity),
                GearKind::Ranged => AffixKind::ArrowDamage.max_for_rarity(gear.rarity),
                GearKind::Armor | GearKind::Shield => AffixKind::ArmorDefense.max_for_rarity(gear.rarity),
                GearKind::Tool => AffixKind::MiningSpeed.max_for_rarity(gear.rarity),
            };
            if gear.base_bonus < base_cap {
                gear.base_bonus = round1((gear.base_bonus * 1.15).min(base_cap));
                improved = true;
            }
            for affix in &mut gear.affixes {
                let cap = affix.kind.max_for_rarity(gear.rarity);
                if affix.value < cap {
                    affix.value = round1((affix.value * 1.15).min(cap));
                    improved = true;
                }
            }
            if !improved { return Err(AugmentError::AlreadyMaxed); }
            Ok(xp_cost)
        }
        AugmentMode::Reroll => {
            if gear.rarity.secondary_affix_count() == 0 { return Err(AugmentError::NoSecondaryAffixes); }
            gear.affixes = roll_secondary_affixes(gear.kind, gear.rarity, rng);
            Ok(xp_cost)
        }
    }
}

fn round1(v: f32) -> f32 { (v * 10.0).round() / 10.0 }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eterna_quanta_arcana_and_enchant_levels() {
        let mut blocks = vec!["apotheosis:draconic_endshelf"; 10];
        blocks.push("apotheosis:melonshelf");
        let stats = EnchantTableStats::from_blocks(blocks);
        assert_eq!(stats.eterna, 50.0);
        assert_eq!(stats.offer_level(2, 30), 100);
        assert!(stats.arcana > 50.0);
    }

    #[test]
    fn apoth_enchants_roundtrip_and_upgrade() {
        let mut enchs = ApothEnchants::default();
        enchs.add_or_upgrade(ApothEnchant::MinersFervor, 2);
        enchs.add_or_upgrade(ApothEnchant::MinersFervor, 2);
        assert_eq!(enchs.level(ApothEnchant::MinersFervor), 3);
        let enc = enchs.encode();
        assert_eq!(ApothEnchants::decode(&enc), enchs);
    }

    #[test]
    fn progression_and_boss_and_gear_still_pass() {
        let mut rng = Rng::new(42);
        let gear = GearData::roll(GearKind::Weapon, Rarity::Mythic, &mut rng);
        assert_eq!(GearData::decode(&gear.encode()), Some(gear));
        let boss = roll_boss(WorldTier::Pinnacle, &mut rng);
        assert!(boss.rarity >= Rarity::Uncommon);
        let mut prog = WorldProgression::default();
        prog.bosses_killed = 3;
        assert!(prog.is_unlocked(WorldTier::Ascent));
    }

    #[test]
    fn natural_terrain_rejects_builds_and_containers() {
        assert!(is_natural_terrain_block("minecraft:air"));
        assert!(is_natural_terrain_block("minecraft:stone"));
        assert!(is_natural_terrain_block("minecraft:deepslate"));
        assert!(is_natural_terrain_block("minecraft:grass_block"));
        assert!(is_natural_terrain_block("minecraft:iron_ore"));
        assert!(!is_natural_terrain_block("minecraft:oak_planks"));
        assert!(!is_natural_terrain_block("minecraft:cobblestone"));
        assert!(!is_natural_terrain_block("minecraft:stone_bricks"));
        assert!(!is_natural_terrain_block("minecraft:chest"));
        assert!(!is_natural_terrain_block("minecraft:barrel"));
        assert!(!is_natural_terrain_block("minecraft:glass"));
        assert!(!is_natural_terrain_block("apotheosis:reforging_table"));
    }
}
