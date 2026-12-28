use crate::enchanting::scan_table_stats;
use crate::items::{affix_stack, gem_stack, give_stack, make_stack};
use crate::persist::{
    current_progression, load_world_tier, read_apoth_enchants, save_world_tier,
    write_apoth_enchants,
};
use crate::tier_screen::request_open_tier_screen;
use crate::worldgen::place_structure;
use apotheosis_core::{ApothEnchant, GearKind, GemKind, Rarity, StructureKind, WorldTier};
use mod_api::{
    Command, CommandArgumentValue, CommandSource, Flow, RegisterCommandsEvent, RunModCommandEvent,
    ServerHost, Text,
};

pub fn register(event: &mut RegisterCommandsEvent<'_>) {
    event.commands.push(Command::new("apotheosis"));
    event.commands.push(Command::new("apotheosis info"));
    event.commands.push(Command::new("apotheosis menu"));
    event.commands.push(Command::new("apotheosis tiers"));
    event.commands.push(Command::new("apotheosis progress"));
    event.commands.push(Command::new("apotheosis enchant_stats"));
    event.commands.push(Command::op(
        "apotheosis give_enchant <enchant:word> [level:word]",
        2,
    ));
    event.commands.push(Command::op(
        "apotheosis give_charm <charm:word>",
        2,
    ));
    event.commands.push(Command::new("apotheosis tier"));
    event.commands.push(Command::new("apotheosis tier get"));
    event
        .commands
        .push(Command::op("apotheosis tier set <tier:word>", 2));
    event.commands.push(Command::op(
        "apotheosis structure <kind:word>",
        2,
    ));
    event.commands.push(Command::op(
        "apotheosis give_affix [rarity:word] [kind:word]",
        2,
    ));
    event.commands.push(Command::op(
        "apotheosis give_gem [gem:word] [rarity:word]",
        2,
    ));
}

pub fn run(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    if event.command.literals.first().map(String::as_str) != Some("apotheosis") {
        return Flow::Continue;
    }
    let sub = event
        .command
        .literals
        .get(1)
        .map(String::as_str)
        .unwrap_or("info");
    let message = match sub {
        "info" => info(host),
        "menu" | "tiers" => {
            request_open_tier_screen();
            "Opening Apotheosis World Tiers menu...".to_owned()
        }
        "progress" => progress(),
        "enchant_stats" => enchant_stats(host, event),
        "give_enchant" => give_enchant(host, event),
        "give_charm" => give_charm(host, event),
        "tier" => tier(host, event),
        "structure" => structure(host, event),
        "give_affix" => give_affix(host, event),
        "give_gem" => give_gem(host, event),
        other => format!(
            "Unknown subcommand '{other}'. Use info, menu, tiers, progress, tier, structure, give_affix, or give_gem."
        ),
    };
    reply(host, event.source, &message);
    Flow::Cancel
}

fn info(host: &dyn ServerHost) -> String {
    let tier = load_world_tier(host);
    let prog = current_progression();
    format!(
        "Apotheosis v1.0.1 (Full Suite: Adventure, Bosses, Worldgen, Enchanting, Spawner, Potion Charms & Garden). World tier: {} ({} bosses, {} mobs).",
        tier.display_name(),
        prog.bosses_killed,
        prog.mobs_killed
    )
}

fn give_charm(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(player) = command_player(host, event) else {
        return "This command needs a player.".to_owned();
    };
    let Some(name) = optional_word(event, "charm") else {
        return "Usage: /apotheosis give_charm <haste|strength|resistance|regeneration|fire_resistance|night_vision>".to_owned();
    };
    let id = format!("apotheosis:charm_{}", name.trim().to_ascii_lowercase());
    if apotheosis_core::charm_for_item(&id).is_none() {
        return format!("Unknown charm '{name}'. Use haste, strength, resistance, regeneration, fire_resistance, or night_vision.");
    }
    let Some(stack) = make_stack(host, &id, 1) else {
        return "Could not create charm item.".to_owned();
    };
    if give_stack(host, player, stack) {
        format!("Gave {id}.")
    } else {
        "Inventory is full.".to_owned()
    }
}

fn enchant_stats(host: &dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(player) = command_player(host, event) else {
        return "This command needs a player.".to_owned();
    };
    let Some(level) = player.level(host) else {
        return "Player level unavailable.".to_owned();
    };
    let Some([px, py, pz]) = player.entity().position(host) else {
        return "Player position unavailable.".to_owned();
    };
    let stats = scan_table_stats(host, level, [px as i32, py as i32, pz as i32]);
    format!(
        "Nearby Enchanting Stats: Eterna {:.1}/50.0 | Quanta {:.1}% | Arcana {:.1}% (Max Enchant Level: {})",
        stats.eterna,
        stats.quanta,
        stats.arcana,
        stats.offer_level(2, 30)
    )
}

fn give_enchant(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(player) = command_player(host, event) else {
        return "This command needs a player.".to_owned();
    };
    let Some(name) = optional_word(event, "enchant") else {
        return "Usage: /apotheosis give_enchant <capturing|scavenger|knowledge|berserker|fervor|reflective|boon|mending> [level]".to_owned();
    };
    let Some(ench) = ApothEnchant::parse(&name) else {
        return format!("Unknown enchantment '{name}'.");
    };
    let level: u8 = optional_word(event, "level")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1)
        .clamp(1, ench.max_level());
    let Some(mut book) = make_stack(host, "minecraft:enchanted_book", 1) else {
        return "Could not create enchanted book.".to_owned();
    };
    let mut enchs = read_apoth_enchants(&book);
    enchs.add_or_upgrade(ench, level);
    if !write_apoth_enchants(&mut book, &enchs) {
        return "Could not write enchantment data.".to_owned();
    }
    if give_stack(host, player, book) {
        format!("Gave {} (level {}) book.", ench.display_name(), level)
    } else {
        "Inventory is full.".to_owned()
    }
}

fn progress() -> String {
    let prog = current_progression();
    format!(
        "Progression: Bosses={}, Mobs={}, Wither={}, Dragon={}. Highest unlocked tier: {}.",
        prog.bosses_killed,
        prog.mobs_killed,
        if prog.wither_killed { "yes" } else { "no" },
        if prog.dragon_killed { "yes" } else { "no" },
        prog.highest_unlocked().display_name()
    )
}

fn structure(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(player) = command_player(host, event) else {
        return "This command needs a player.".to_owned();
    };
    let Some(name) = optional_word(event, "kind") else {
        return "Usage: /apotheosis structure <tower|dungeon>".to_owned();
    };
    let Some(kind) = StructureKind::parse(&name) else {
        return format!("Unknown structure '{name}'. Use tower or dungeon.");
    };
    let Some(level) = player.level(host) else {
        return "Player level unavailable.".to_owned();
    };
    let Some([px, py, pz]) = player.entity().position(host) else {
        return "Player position unavailable.".to_owned();
    };
    let origin = [px as i32 + 8, py as i32, pz as i32];
    let placed = place_structure(host, level, origin, kind);
    format!(
        "Placed {:?} ({placed} blocks) at [{}, {}, {}].",
        kind, origin[0], origin[1], origin[2]
    )
}

fn tier(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let action = event
        .command
        .literals
        .get(2)
        .map(String::as_str)
        .unwrap_or("get");
    match action {
        "get" => {
            let tier = load_world_tier(host);
            format!("World tier is {}.", tier.display_name())
        }
        "set" => {
            let Some(CommandArgumentValue::String(name)) = event.command.argument("tier") else {
                return "Usage: /apotheosis tier set <haven|frontier|ascent|summit|pinnacle>"
                    .to_owned();
            };
            let Some(tier) = WorldTier::parse(name) else {
                return format!(
                    "Unknown world tier '{name}'. Use haven, frontier, ascent, summit, or pinnacle."
                );
            };
            if save_world_tier(host, tier) {
                format!("World tier set to {}.", tier.display_name())
            } else {
                "Could not save the world tier.".to_owned()
            }
        }
        other => format!("Unknown tier action '{other}'. Use get or set."),
    }
}

fn give_affix(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(player) = command_player(host, event) else {
        return "This command needs a player.".to_owned();
    };
    let rarity = match optional_word(event, "rarity") {
        None => Rarity::Rare,
        Some(text) => match Rarity::parse(&text) {
            Some(rarity) => rarity,
            None => {
                return format!(
                    "Unknown rarity '{text}'. Use common, uncommon, rare, epic, or mythic."
                );
            }
        },
    };
    let kind = match optional_word(event, "kind") {
        None => GearKind::Weapon,
        Some(text) => match GearKind::parse(&text) {
            Some(kind) => kind,
            None => {
                return "Unknown kind. Use weapon, ranged, armor, shield, or tool.".to_owned();
            }
        },
    };
    let item = match kind {
        GearKind::Weapon => "minecraft:diamond_sword",
        GearKind::Ranged => "minecraft:bow",
        GearKind::Armor => "minecraft:diamond_chestplate",
        GearKind::Shield => "minecraft:shield",
        GearKind::Tool => "minecraft:diamond_pickaxe",
    };
    let Some(mut stack) = make_stack(host, item, 1) else {
        return "Could not create the equipment stack.".to_owned();
    };
    let seed = player.uuid() as u64 ^ (rarity.index() as u64).rotate_left(7);
    if !affix_stack(&mut stack, kind, rarity, seed) {
        return "Could not write affix data onto the item.".to_owned();
    }
    if give_stack(host, player, stack) {
        format!(
            "Gave a {} {} ({}).",
            rarity.display_name(),
            kind.as_str(),
            item
        )
    } else {
        "Inventory is full.".to_owned()
    }
}

fn give_gem(host: &mut dyn ServerHost, event: &RunModCommandEvent<'_>) -> String {
    let Some(player) = command_player(host, event) else {
        return "This command needs a player.".to_owned();
    };
    let kind = match optional_word(event, "gem") {
        None => GemKind::Combatant,
        Some(text) => match GemKind::parse(&text) {
            Some(kind) => kind,
            None => {
                return "Unknown gem. Use combatant, guardian, earth, brawler, tyrannical, vampiric, or marksman.".to_owned();
            }
        },
    };
    let rarity = match optional_word(event, "rarity") {
        None => Rarity::Rare,
        Some(text) => match Rarity::parse(&text) {
            Some(rarity) => rarity,
            None => {
                return format!(
                    "Unknown rarity '{text}'. Use common, uncommon, rare, epic, or mythic."
                );
            }
        },
    };
    let Some(stack) = gem_stack(host, kind, rarity) else {
        return "Could not create the gem stack.".to_owned();
    };
    if give_stack(host, player, stack) {
        format!("Gave a {} {}.", rarity.display_name(), kind.display_name())
    } else {
        "Inventory is full.".to_owned()
    }
}

fn optional_word(event: &RunModCommandEvent<'_>, name: &str) -> Option<String> {
    match event.command.argument(name) {
        Some(CommandArgumentValue::String(text)) => Some(text.clone()),
        _ => None,
    }
}

fn command_player(
    host: &dyn ServerHost,
    event: &RunModCommandEvent<'_>,
) -> Option<mod_api::PlayerRef> {
    if let Some(player) = event.command.player() {
        return Some(player);
    }
    match event.source {
        CommandSource::Player { player, .. } => Some(*player),
        _ => host.acting_player(),
    }
}

fn reply(host: &mut dyn ServerHost, source: &CommandSource, line: &str) {
    let text = Text::literal(line.to_owned());
    if host.commands().feedback(text.clone()).is_err()
        && let CommandSource::Player { player, .. } = source
    {
        let _ = player.tell(host, text);
    }
}
