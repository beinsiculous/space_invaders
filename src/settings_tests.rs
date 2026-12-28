//! The shared Settings menu as Toast Busters carries it: opened from both menus, its preferences felt
//! in play and kept across a restart, and out of a Party Room guest's reach.

use std::path::PathBuf;

use engine_core::prelude::*;
use engine_core::test_support::{with_settings_saved_in, GameHarness, InputEvent};

use crate::menu::{title_index, TitleItem};
use crate::test_support::{title_harness, FRAME};
use crate::types::*;

type Harness = GameHarness<SpaceInvadersGame>;

/// Player one's shipped key for `MoveLeft`, the first action the Controls tab lists.
const FIRST_ACTION_KEY: KeyCode = KeyCode::KeyA;

fn config() -> GameConfig {
    crate::game_config(&format!("{}/assets", env!("CARGO_MANIFEST_DIR")))
}

/// The game booted with its preferences saved in `directory`: twice over the same one is a restart.
fn booted_in(directory: &std::path::Path) -> Harness {
    let mut harness = GameHarness::new(SpaceInvadersGame::default(), with_settings_saved_in(config(), directory));
    harness.step(FRAME, &[]);
    harness
}

/// Two players, so player one's own keys are all that drive player one.
fn start_two_player_match(harness: &mut Harness) {
    harness.context(|game, ctx| {
        game.mode = GameMode::TwoPlayerCoop;
        game.start_level_immediately(ctx, crate::levels::LEVEL_WHITE_BREAD);
    });
    harness.step(FRAME, &[]);
}

fn in_a_match() -> Harness {
    let mut harness = title_harness();
    start_two_player_match(&mut harness);
    harness
}

/// Whether holding `key` for ten frames moves player one's cannon left.
fn first_action_answers(harness: &mut Harness, key: KeyCode) -> bool {
    let before = harness.game().players[0].x;
    harness.step(FRAME, &[InputEvent::KeyPressed(key)]);
    harness.steps(9, FRAME);
    harness.step(FRAME, &[InputEvent::KeyReleased(key)]);
    harness.game().players[0].x < before
}

fn highlight(harness: &mut Harness, item: TitleItem) {
    harness.game_mut().state = GameState::TitleScreen { selection: title_index(item) };
}

fn open_from_title(harness: &mut Harness) {
    highlight(harness, TitleItem::Settings);
    harness.tap(KeyCode::Enter);
}

fn open_from_pause(harness: &mut Harness) {
    harness.tap(KeyCode::Escape);
    harness.tap(KeyCode::ArrowDown);
    harness.tap(KeyCode::ArrowDown);
    harness.tap(KeyCode::Enter);
}

/// A directory of this test's own, empty.
fn scratch(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("space_invaders_settings_{name}_{}", std::process::id()));
    std::fs::remove_dir_all(&directory).ok();
    directory
}

#[test]
fn the_title_menu_opens_settings_with_this_games_action_names_and_escape_returns_to_it() {
    let mut harness = title_harness();
    open_from_title(&mut harness);
    assert!(harness.draws_text("SETTINGS"));

    harness.tap(KeyCode::Tab);
    harness.tap(KeyCode::Tab);
    for label in ["Move Left", "Move Right", "Fire"] {
        assert!(harness.draws_text(label), "the Controls tab names {label}");
    }

    harness.tap(KeyCode::Escape);
    assert!(!harness.draws_text("SETTINGS"));
    assert_eq!(harness.game().state, GameState::TitleScreen { selection: title_index(TitleItem::Settings) });
}

#[test]
fn the_pause_menu_opens_settings_and_the_match_stays_frozen_beneath_it() {
    let mut harness = in_a_match();
    open_from_pause(&mut harness);
    assert!(harness.draws_text("SETTINGS"));
    assert!(!first_action_answers(&mut harness, FIRST_ACTION_KEY), "the match is frozen");

    harness.tap(KeyCode::Escape);
    assert!(harness.draws_text("PAUSED"), "closing Settings returns to the pause menu");
    harness.tap(KeyCode::Escape);
    assert!(first_action_answers(&mut harness, FIRST_ACTION_KEY), "and resuming returns to the match");
}

#[test]
fn a_key_remapped_in_settings_drives_play_and_the_old_key_no_longer_does() {
    let mut harness = in_a_match();
    open_from_pause(&mut harness);
    harness.rebind_in_settings("Move Left", KeyCode::KeyI);
    harness.tap(KeyCode::Escape);
    harness.tap(KeyCode::Escape);

    assert!(!first_action_answers(&mut harness, FIRST_ACTION_KEY));
    assert!(first_action_answers(&mut harness, KeyCode::KeyI));
}

#[test]
fn preferences_and_a_remapped_key_survive_a_restart_and_apply_before_play() {
    let directory = scratch("restart");
    {
        let mut harness = booted_in(&directory);
        open_from_title(&mut harness);
        // The first Audio row is the per-game override switch, the second the master volume.
        harness.tap(KeyCode::ArrowDown);
        harness.tap(KeyCode::ArrowLeft);
        harness.rebind_in_settings("Move Left", KeyCode::KeyI);
        harness.context(|_, ctx| {
            ctx.settings.set_muted(true);
            ctx.settings.set_bloom_enabled(false);
            ctx.settings.set_screen_shake(ScreenShakeLevel::Off);
        });
        harness.step(FRAME, &[]);
    }

    let mut restarted = booted_in(&directory);
    assert!((restarted.audio().master_volume() - 0.95).abs() < 1e-3, "the saved volume reached the mixer");
    restarted.context(|_, ctx| {
        let effective = ctx.settings.effective();
        assert!(effective.muted && !effective.bloom_enabled);
        assert_eq!(ctx.settings.screen_shake_multiplier(), 0.0);
    });
    start_two_player_match(&mut restarted);
    assert!(first_action_answers(&mut restarted, KeyCode::KeyI), "the saved key still drives play");
    std::fs::remove_dir_all(&directory).ok();
}

#[test]
fn a_party_room_guest_can_open_settings_from_neither_menu() {
    let mut harness = title_harness();
    highlight(&mut harness, TitleItem::Settings);
    harness.tap_remote(PlayerId::P2, REMOTE_ACTION_1);
    assert!(!harness.draws_text("SETTINGS"));
    harness.game_mut().state = GameState::TitleScreen { selection: 0 };
    harness.tap_remote(PlayerId::P2, REMOTE_ACTION_1);
    assert!(!matches!(harness.game().state, GameState::TitleScreen { .. }), "the guest's press does arrive");

    start_two_player_match(&mut harness);
    harness.tap_remote(PlayerId::P2, REMOTE_ACTION_MENU);
    assert!(!harness.draws_text("PAUSED"), "a guest cannot pause the host");
}

#[test]
fn a_party_room_guest_cannot_steer_settings_the_host_has_open() {
    let mut harness = in_a_match();
    open_from_pause(&mut harness);
    harness.tap(KeyCode::ArrowDown);
    let preferences = |harness: &mut Harness| {
        harness.context(|_, ctx| {
            (ctx.settings.effective(), ctx.players.action_summary(PlayerId::P1, GameAction::MoveLeft))
        })
    };
    let before = preferences(&mut harness);

    for buttons in [
        REMOTE_ACTION_MOVE_LEFT,
        REMOTE_ACTION_MOVE_DOWN,
        REMOTE_ACTION_1,
        REMOTE_ACTION_CANCEL,
        REMOTE_ACTION_KNOWN_MASK,
    ] {
        harness.tap_remote(PlayerId::P2, buttons);
    }
    assert!(harness.draws_text("SETTINGS"), "still open");
    assert_eq!(preferences(&mut harness), before);
}

#[test]
fn the_play_again_prompt_names_the_key_as_now_bound() {
    let mut harness = title_harness();
    open_from_title(&mut harness);
    harness.rebind_in_settings("Fire", KeyCode::KeyI);
    harness.tap(KeyCode::Escape);
    harness.game_mut().state = GameState::GameOver { won: false };
    harness.step(FRAME, &[]);
    assert!(harness.draws_text("I or ENTER to play again"));
}

#[test]
fn f1_pressed_inside_settings_leaves_the_collider_overlay_alone() {
    let mut harness = in_a_match();
    let before = harness.game().debug_colliders;
    open_from_pause(&mut harness);
    harness.tap(KeyCode::F1);
    assert_eq!(harness.game().debug_colliders, before);
}

fn start_one_player_match(harness: &mut Harness) {
    harness.context(|game, ctx| {
        game.mode = GameMode::SinglePlayer;
        game.start_level_immediately(ctx, crate::levels::LEVEL_WHITE_BREAD);
    });
    harness.step(FRAME, &[]);
}

#[test]
fn a_key_swapped_onto_player_two_is_dead_for_a_lone_player_and_kept_for_two() {
    let mut harness = title_harness();
    start_one_player_match(&mut harness);
    open_from_pause(&mut harness);
    harness.rebind_in_settings("Move Left", KeyCode::ArrowLeft);
    harness.tap(KeyCode::Escape);
    harness.tap(KeyCode::Escape);

    assert!(first_action_answers(&mut harness, KeyCode::ArrowLeft));
    assert!(!(first_action_answers(&mut harness, FIRST_ACTION_KEY)), "the old key is gone");
    harness.context(|_, ctx| {
        assert!(ctx.players.prompt_label(PlayerId::P2, GameAction::MoveLeft) == "A", "player two has it");
    });
}

/// Ends the running match with player one's Up key swapped onto player two's fire.
fn end_with_fire_swapped(harness: &mut Harness) {
    harness.context(|game, ctx| {
        ctx.players
            .rebind_with_swap(PlayerId::P1, GameAction::MoveUp, PlayerSource::Keyboard(KeyCode::Enter))
            .expect("the swap is taken");
        game.state = GameState::GameOver { won: false };
    });
    harness.step(FRAME, &[]);
}

#[test]
fn a_swapped_out_key_restarts_a_match_for_two_and_not_for_one() {
    let mut harness = title_harness();
    start_one_player_match(&mut harness);
    end_with_fire_swapped(&mut harness);
    assert!(harness.draws_text("SPACE or A to play again"), "the pad's A, and not the W key");
    harness.tap(KeyCode::KeyW);
    assert!(matches!(harness.game().state, GameState::GameOver { .. }));
    harness.tap(KeyCode::Space);
    assert!(!matches!(harness.game().state, GameState::GameOver { .. }));

    start_two_player_match(&mut harness);
    end_with_fire_swapped(&mut harness);
    assert!(harness.draws_text("SPACE or W to play again"));
    harness.tap(KeyCode::KeyW);
    assert!(!matches!(harness.game().state, GameState::GameOver { .. }));
}

#[test]
fn party_room_input_cannot_open_players_or_change_local_gear() {
    let mut harness = title_harness();
    highlight(&mut harness, TitleItem::Players);
    harness.tap_remote(PlayerId::P2, REMOTE_ACTION_1);
    assert!(!harness.game().wardrobe.as_ref().unwrap().is_open());
    start_two_player_match(&mut harness);
    harness.tap(KeyCode::Escape);
    harness.tap(KeyCode::ArrowDown);
    harness.tap(KeyCode::Enter);
    assert!(harness.game().wardrobe.as_ref().unwrap().is_open());
    harness.choose_on_player_screen("Lid");
    harness.tap(KeyCode::ArrowDown);
    harness.tap_remote(PlayerId::P2, REMOTE_ACTION_1);
    harness.choose_on_player_screen("Close");
    let wardrobe = harness.game().wardrobe.as_ref().unwrap();
    assert!(!wardrobe.is_open());
    assert_eq!(wardrobe.equipped(0).icon(0), "strawberry_wide", "a guest's button chooses nothing here");
    assert!(harness.game().pause.is_active());
}

#[test]
fn controller_names_a_local_player_and_returns_to_the_same_title_row() {
    use GamepadButton::{DPadDown, DPadRight, Start, A};

    let mut harness = title_harness();
    let row = title_index(TitleItem::Players);
    let tap = |harness: &mut Harness, button| {
        harness.step(FRAME, &[InputEvent::GamepadButtonPressed(0, button)]);
        harness.step(FRAME, &[InputEvent::GamepadButtonReleased(0, button)]);
    };
    for _ in 0..row {
        tap(&mut harness, DPadDown);
    }
    tap(&mut harness, A);
    // Nothing is saved here, which it says first. The letters open on A, with B to its right.
    for button in [A, DPadRight, A, Start, Start, Start, Start, Start, A] {
        tap(&mut harness, button);
    }
    let game = harness.game();
    let wardrobe = game.wardrobe.as_ref().unwrap();
    assert_eq!(wardrobe.label(0).as_deref(), Some("Player 1"));
    assert_eq!(wardrobe.label(1), None);
    assert!(!wardrobe.is_open());
    assert_eq!(game.state, GameState::TitleScreen { selection: row });
    tap(&mut harness, A);
    tap(&mut harness, A);
    assert!(harness.draws_text("B"), "the letter chosen with the pad is his code");
}
