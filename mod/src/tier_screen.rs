use crate::persist::{current_progression, current_tier, save_world_tier};
use apotheosis_core::WorldTier;
use mod_api::{
    ClientHost, Flow, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenRenderPostEvent, ServerHost, Text,
};
use std::cell::Cell;

pub const TIER_SCREEN_ID: &str = "apotheosis:world_tiers";

thread_local! {
    static OPEN_REQUESTED: Cell<bool> = const { Cell::new(false) };
    static CLOSE_REQUESTED: Cell<bool> = const { Cell::new(false) };
    static PENDING_TIER: Cell<Option<WorldTier>> = const { Cell::new(None) };
    static LAST_SCREEN_SIZE: Cell<[f32; 2]> = const { Cell::new([640.0, 360.0]) };
}

pub fn request_open_tier_screen() {
    OPEN_REQUESTED.with(|f| f.set(true));
}

pub fn client_tick(host: &mut dyn ClientHost) {
    if CLOSE_REQUESTED.with(|f| f.replace(false)) {
        host.mod_screen_close(TIER_SCREEN_ID);
    }
    if OPEN_REQUESTED.with(|f| f.replace(false)) {
        let _ = host.mod_screen_open(TIER_SCREEN_ID);
    }
}

pub fn server_tick(host: &mut dyn ServerHost) {
    let Some(target) = PENDING_TIER.with(|p| p.take()) else {
        return;
    };
    let prog = current_progression();
    if !prog.is_unlocked(target) {
        return;
    }
    if save_world_tier(host, target) {
        let _ = host.messages().broadcast(Text::literal(format!(
            "[Apotheosis] World Tier switched to {}!",
            target.display_name()
        )));
    }
}

pub fn render(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    if host.mod_screen() != Some(TIER_SCREEN_ID) {
        return;
    }
    let [sw, sh] = event.draw.size();
    LAST_SCREEN_SIZE.with(|s| s.set([sw, sh]));
    let pw = 320.0f32;
    let ph = 224.0f32;
    let px = ((sw - pw) * 0.5).floor();
    let py = ((sh - ph) * 0.5).floor();

    // Dim backdrop + panel frame
    event.draw.fill([0.0, 0.0, sw, sh], 0xAA0A0812);
    event
        .draw
        .fill([px - 2.0, py - 2.0, pw + 4.0, ph + 4.0], 0xFFD4A03C);
    event.draw.fill([px, py, pw, ph], 0xF0181426);

    // Header
    event.draw.text(
        "Apotheosis - World Tiers",
        [px + 12.0, py + 10.0],
        0xFFFFD878,
        true,
    );
    let prog = current_progression();
    let stats = format!(
        "Bosses: {}  |  Mobs: {}  |  Wither: {}  |  Dragon: {}",
        prog.bosses_killed,
        prog.mobs_killed,
        if prog.wither_killed { "Yes" } else { "No" },
        if prog.dragon_killed { "Yes" } else { "No" }
    );
    event
        .draw
        .text(&stats, [px + 12.0, py + 24.0], 0xFFB8B4CC, false);

    // Close button
    let close_rect = [px + pw - 52.0, py + 8.0, 40.0, 14.0];
    event.draw.fill(close_rect, 0xFF6B2A32);
    event
        .draw
        .text("Close", [close_rect[0] + 6.0, close_rect[1] + 3.0], 0xFFFFFFFF, true);

    let active = current_tier();
    let [mx, my] = event.screen.mouse;

    for (idx, tier) in WorldTier::ALL.iter().copied().enumerate() {
        let cy = py + 40.0 + idx as f32 * 35.0;
        let card = [px + 12.0, cy, pw - 24.0, 30.0];
        let unlocked = prog.is_unlocked(tier);
        let is_active = tier == active;
        let hovered = in_rect([mx, my], card);

        let border = if is_active {
            0xFF00_0000 | tier.color()
        } else if unlocked && hovered {
            0xFFE0E0FF
        } else if unlocked {
            0xFF4A4666
        } else {
            0xFF2B273A
        };
        let bg = if is_active {
            0xFF2A2444
        } else if unlocked && hovered {
            0xFF26223C
        } else if unlocked {
            0xFF1F1B30
        } else {
            0xFF151220
        };
        event
            .draw
            .fill([card[0] - 1.0, card[1] - 1.0, card[2] + 2.0, card[3] + 2.0], border);
        event.draw.fill(card, bg);

        let status = if is_active {
            "[ACTIVE]"
        } else if unlocked {
            "[CLICK TO ACTIVATE]"
        } else {
            "[LOCKED]"
        };
        let title_col = if unlocked {
            0xFF00_0000 | tier.color()
        } else {
            0xFF706C80
        };
        let title = format!("{}  {}", tier.display_name(), status);
        event
            .draw
            .text(&title, [card[0] + 8.0, card[1] + 5.0], title_col, true);

        let sub = if unlocked {
            format!(
                "Loot: {:.0}%  |  Mob Dmg: x{:.2}  |  Boss Chance: {:.0}%",
                tier.loot_chance() * 100.0,
                tier.mob_damage_scale(),
                tier.boss_spawn_chance() * 100.0
            )
        } else {
            format!("Requires: {}", apotheosis_core::WorldProgression::requirement_text(tier))
        };
        event
            .draw
            .text(&sub, [card[0] + 8.0, card[1] + 17.0], 0xFFB0ACC4, false);
    }
}

pub fn mouse_pressed(
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonPressedPreEvent<'_>,
) -> Flow {
    if host.mod_screen() != Some(TIER_SCREEN_ID) {
        return Flow::Continue;
    }
    if event.button != 0 {
        return Flow::Cancel;
    }
    let [sw, sh] = LAST_SCREEN_SIZE.with(|s| s.get());
    let pw = 320.0f32;
    let ph = 224.0f32;
    let px = ((sw - pw) * 0.5).floor();
    let py = ((sh - ph) * 0.5).floor();
    let mouse = event.screen.mouse;

    let close_rect = [px + pw - 52.0, py + 8.0, 40.0, 14.0];
    if in_rect(mouse, close_rect) {
        CLOSE_REQUESTED.with(|f| f.set(true));
        return Flow::Cancel;
    }

    let prog = current_progression();
    for (idx, tier) in WorldTier::ALL.iter().copied().enumerate() {
        let cy = py + 40.0 + idx as f32 * 35.0;
        let card = [px + 12.0, cy, pw - 24.0, 30.0];
        if in_rect(mouse, card) {
            if prog.is_unlocked(tier) {
                PENDING_TIER.with(|p| p.set(Some(tier)));
                CLOSE_REQUESTED.with(|f| f.set(true));
            }
            return Flow::Cancel;
        }
    }
    Flow::Cancel
}

pub fn key_pressed(
    host: &dyn ClientHost,
    event: &mut ScreenKeyPressedPreEvent<'_>,
) -> Flow {
    if host.mod_screen() != Some(TIER_SCREEN_ID) {
        return Flow::Continue;
    }
    if event.key == "key.keyboard.escape" || event.key == "key.keyboard.e" {
        CLOSE_REQUESTED.with(|f| f.set(true));
        return Flow::Cancel;
    }
    Flow::Cancel
}

fn in_rect(at: [f32; 2], rect: [f32; 4]) -> bool {
    at[0] >= rect[0] && at[1] >= rect[1] && at[0] < rect[0] + rect[2] && at[1] < rect[1] + rect[3]
}
