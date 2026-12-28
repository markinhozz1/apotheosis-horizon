//! FakeHost coverage for command edges, cache cleanup, and table routing.
//!
//! `FakeHost` panics on `world_data_files`, `player_inventory_slots`, and
//! `living_hand_item`, so `/apotheosis info`, a successful `tier get`/`tier set`,
//! and `refresh_player_equipment` stay outside this file. Invalid command
//! arguments return before those calls.

use crate::Mod;
use crate::commands;
use crate::persist::{
    cached_entities, clear_entity_caches, defense_of, forget_player_uuid, is_player_entity,
    read_gem_with_id, remember_player_uuid, remember_slot, weapon_of,
};
use crate::tables::{is_equipment, is_material};
use apotheosis_core::{GearData, GearKind, GemKind, Rarity, Rng};
use mod_api::prelude::ItemsHost;
use mod_api::testing::FakeHost;
use mod_api::{
    CommandInvocation, CommandSource, DimensionKey, Flow, Hooks, Identifier, ItemStack,
    LevelUnloadEvent, LivingEquipmentChangeEvent, PermissionLevel, PlayerLoggedOutEvent,
    RegisterCommandsEvent, RunModCommandEvent, ServerHost,
};

fn feedback(host: &FakeHost) -> Vec<String> {
    host.commands
        .feedback
        .iter()
        .map(mod_api::Text::plain)
        .collect()
}

fn run_line(host: &mut FakeHost, literals: &[&str]) -> Flow {
    let invocation = CommandInvocation::new(
        literals.iter().map(|word| (*word).to_owned()).collect(),
        Vec::new(),
        DimensionKey::OVERWORLD,
        [0.0, 0.0, 0.0],
    );
    let source = CommandSource::Console {
        permission: PermissionLevel::Owners,
    };
    let mut event = RunModCommandEvent {
        source: &source,
        command: &invocation,
        cancelled: false,
    };
    let server: &mut dyn ServerHost = host;
    commands::run(server, &mut event)
}

fn resolve_test_items(host: &mut FakeHost) {
    host.registries
        .resolve_items([
            Identifier::parse("minecraft:stone").expect("stone id"),
            Identifier::parse("minecraft:iron_sword").expect("sword id"),
        ])
        .expect("resolve test items");
}

fn registered() -> Vec<(String, u8)> {
    let mut commands = Vec::new();
    commands::register(&mut RegisterCommandsEvent {
        commands: &mut commands,
    });
    commands
        .into_iter()
        .map(|command| (command.usage, command.level))
        .collect()
}

#[test]
fn commands_register_bare_usage_and_operator_gates() {
    let usages = registered();
    assert!(
        usages
            .iter()
            .any(|(usage, level)| usage == "apotheosis" && *level == 0)
    );
    assert!(
        usages
            .iter()
            .any(|(usage, level)| usage == "apotheosis info" && *level == 0)
    );
    assert!(
        usages
            .iter()
            .any(|(usage, level)| { usage == "apotheosis tier set <tier:word>" && *level == 2 })
    );
    assert!(usages.iter().any(|(usage, level)| {
        usage == "apotheosis give_affix [rarity:word] [kind:word]" && *level == 2
    }));
    assert!(usages.iter().any(|(usage, level)| {
        usage == "apotheosis give_gem [gem:word] [rarity:word]" && *level == 2
    }));
}

#[test]
fn invalid_command_arguments_reply_without_panicking() {
    let mut host = FakeHost::new();

    assert_eq!(
        run_line(&mut host, &["apotheosis", "tier", "set"]),
        Flow::Cancel
    );
    assert_eq!(
        run_line(&mut host, &["apotheosis", "tier", "bogus"]),
        Flow::Cancel
    );
    assert_eq!(run_line(&mut host, &["apotheosis", "bogus"]), Flow::Cancel);

    let lines = feedback(&host);
    assert!(
        lines
            .iter()
            .any(|line| line.contains("Usage: /apotheosis tier set")),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| line.contains("Unknown tier action 'bogus'")),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| line.contains("Unknown subcommand 'bogus'")),
        "{lines:?}"
    );
}

#[test]
fn unknown_tier_name_is_rejected_before_the_save() {
    let mut host = FakeHost::new();
    let invocation = CommandInvocation::new(
        vec!["apotheosis".to_owned(), "tier".to_owned(), "set".to_owned()],
        vec![mod_api::CommandArgument::new(
            "tier".to_owned(),
            mod_api::CommandArgumentValue::String("bogus".to_owned()),
        )],
        DimensionKey::OVERWORLD,
        [0.0, 0.0, 0.0],
    );
    let source = CommandSource::Console {
        permission: PermissionLevel::Owners,
    };
    let mut event = RunModCommandEvent {
        source: &source,
        command: &invocation,
        cancelled: false,
    };
    let server: &mut dyn ServerHost = &mut host;
    assert_eq!(commands::run(server, &mut event), Flow::Cancel);
    let lines = feedback(&host);
    assert!(
        lines
            .iter()
            .any(|line| line.contains("Unknown world tier 'bogus'")),
        "{lines:?}"
    );
}

#[test]
fn logout_and_level_unload_clear_equipment_caches() {
    clear_entity_caches();
    let mut rng = Rng::new(3);
    let gear = GearData::roll(GearKind::Weapon, Rarity::Rare, &mut rng);
    remember_player_uuid(11, 4);
    remember_slot(4, "mainhand", Some(&gear));
    remember_slot(4, "chest", Some(&gear));
    assert!(weapon_of(4) > 0.0);
    assert!(is_player_entity(4));

    let mut host = FakeHost::new();
    let server: &mut dyn ServerHost = &mut host;
    Mod.player_logged_out(
        server,
        &mut PlayerLoggedOutEvent {
            player: 11,
            name: "Alex",
        },
    );
    assert_eq!(weapon_of(4), 0.0);
    assert!(!is_player_entity(4));
    assert_eq!(cached_entities(), 0);

    let armor = GearData::roll(GearKind::Armor, Rarity::Rare, &mut rng);
    remember_slot(8, "chest", Some(&armor));
    assert!(defense_of(8) > 0.0);
    Mod.level_unload(
        server,
        &mut LevelUnloadEvent {
            dimension: "minecraft:the_nether",
        },
    );
    assert_eq!(defense_of(8), 0.0);
    assert_eq!(cached_entities(), 0);
    forget_player_uuid(11);
}

#[test]
fn equipment_change_records_mainhand_bonus() {
    clear_entity_caches();
    let mut host = FakeHost::new();
    resolve_test_items(&mut host);
    let level = host.level.level();
    host.players.join(21, 7, level);

    let stone = Identifier::parse("minecraft:iron_sword").expect("id");
    let key = host.item_key(&stone).expect("iron sword");
    let mut stack = ItemStack::new(key, 1).expect("stack");
    let mut rng = Rng::new(9);
    let gear = GearData::roll(GearKind::Weapon, Rarity::Rare, &mut rng);
    assert!(crate::persist::write_gear(&mut stack, &gear));

    let server: &mut dyn ServerHost = &mut host;
    Mod.living_equipment_change(
        server,
        &mut LivingEquipmentChangeEvent {
            entity: 7,
            kind: "minecraft:player",
            slot: "mainhand",
            from: None,
            to: Some(&stack),
        },
    );
    assert!(weapon_of(7) > 0.0);
    assert!(is_player_entity(7));

    Mod.player_logged_out(
        server,
        &mut PlayerLoggedOutEvent {
            player: 21,
            name: "Sam",
        },
    );
    assert_eq!(weapon_of(7), 0.0);
}

#[test]
fn gem_without_custom_data_defaults_to_rare() {
    let mut host = FakeHost::new();
    resolve_test_items(&mut host);
    let id = Identifier::parse("minecraft:stone").expect("id");
    let key = host.item_key(&id).expect("stone");
    let stack = ItemStack::new(key, 1).expect("stack");
    let gem = read_gem_with_id(GemKind::Combatant.item_id(), &stack).expect("gem");
    assert_eq!(gem.rarity, Rarity::Rare);
    assert!(read_gem_with_id("minecraft:dirt", &stack).is_none());
}

#[test]
fn table_routing_accepts_only_the_declared_inputs() {
    assert!(is_equipment("minecraft:iron_sword"));
    assert!(is_equipment("minecraft:iron_pickaxe"));
    assert!(is_equipment("minecraft:iron_chestplate"));
    assert!(!is_equipment("minecraft:dirt"));
    assert!(is_material("apotheosis:mysterious_scrap_metal"));
    assert!(!is_material("minecraft:iron_ingot"));
}
