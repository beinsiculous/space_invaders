//! The whole game with fingers alone, through the engine's real frame.

use engine_core::prelude::*;
use engine_core::test_support::{row_centre, GameHarness, PhoneScreen, TouchMatch};

use crate::menu::mode_select_panel;
use crate::test_support::{drawn_at, title_harness, FRAME};
use crate::types::*;

#[test]
fn a_match_starts_steers_pauses_resumes_and_restarts_by_touch_alone() {
    let walk = TouchMatch::<SpaceInvadersGame> {
        rows: vec![
            |game, ctx| {
                row_centre(
                    &title_layout(
                        "",
                        ctx.window_size,
                        game.title_art.as_ref(),
                        &crate::constants::TITLE_MENU,
                        ctx.touch.menu_scale(),
                    )
                    .panel,
                    0,
                )
            },
            |_, ctx| {
                row_centre(
                    &mode_select_panel("", ctx.window_size, ctx.touch.menu_scale()),
                    0,
                )
            },
            |_, ctx| crate::level_card::level_card_panel(ctx.game_ui_bounds()).center(),
        ],
        in_a_match: |game| game.state == GameState::Playing,
        pause: |game| &game.pause,
        mark: |game| game.players[0].score = 777,
        is_marked: |game| game.players[0].score == 777,
        steers: (GameAction::MoveLeft, |harness| harness.game().players[0].x),
    };
    GameHarness::play_a_match_by_touch(title_harness, &walk);
}

fn tap_row(harness: &mut GameHarness<SpaceInvadersGame>, label: &str) {
    harness.tap_window(drawn_at(harness, label));
    harness.steps(3, FRAME);
}

/// Tap the big button until the player screens are done, and past the word that nothing is saved.
fn finish_players(harness: &mut GameHarness<SpaceInvadersGame>) {
    for _ in 0..8 {
        if !harness.game().wardrobe.as_ref().unwrap().is_open() {
            return;
        }
        let shown = ["Next", "Done", "Continue"].into_iter().find(|label| harness.draws_text(label) || harness.draws_text(&format!(">  {label}")));
        tap_row(harness, shown.expect("a way on"));
    }
    panic!("the big button leads nowhere");
}

#[test]
fn players_can_put_on_a_crown_at_the_title_and_a_lid_under_it_in_a_paused_match_by_touch() {
    for screen in [PhoneScreen::Portrait, PhoneScreen::Landscape] {
        let mut harness = title_harness();
        harness.use_phone(screen);
        harness.steps(3, FRAME);
        assert!(harness.draws_text("Co-op (2nd on pad or keys)"));
        tap_row(&mut harness, "Profile");
        tap_row(&mut harness, "Continue");
        harness.choose_on_player_screen("Topping");
        harness.choose_on_player_screen("Crown");
        finish_players(&mut harness);
        assert_eq!(harness.game().wardrobe.as_ref().unwrap().equipped(0).icon(0), "strawberry_wide_crown");
        assert!(!harness.game().wardrobe.as_ref().unwrap().is_open());

        tap_row(&mut harness, "1 Player");
        harness.tap_control(GameAction::Action1);
        harness.steps(3, FRAME);
        assert!(matches!(harness.game().state, GameState::LevelCard { .. }));
        harness.tap_control(GameAction::Action1);
        harness.steps(3, FRAME);
        assert_eq!(harness.game().state, GameState::Playing);
        let cannon = harness.game().players[0].entity;
        let before = harness.game().sheets.wide_gear.clone();
        harness.tap_control(GameAction::Menu);
        harness.steps(3, FRAME);
        tap_row(&mut harness, "Profile");
        harness.choose_on_player_screen("Lid");
        harness.choose_on_player_screen("Gold lid");
        finish_players(&mut harness);
        let game = harness.game();
        assert!(game.pause.is_active());
        assert_eq!(game.players[0].entity, cannon);
        assert_ne!(game.sheets.wide_gear, before);
        assert_eq!(
            game.wardrobe.as_ref().unwrap().equipped(0).icon(0),
            "strawberry_wide_crown",
            "the lid goes under the crown"
        );
        harness.tap_control(GameAction::Menu);
        assert!(!harness.game().pause.is_active());
    }
}

#[test]
fn firing_and_tapping_the_playfield_do_not_teleport_the_solo_jar() {
    for screen in [PhoneScreen::Portrait, PhoneScreen::Landscape] {
        let mut harness = crate::test_support::harness(GameMode::SinglePlayer, ChaosMode::Normal);
        harness.use_phone(screen);
        harness.steps(3, FRAME);
        let start = harness.game().players[0].x;
        harness.tap_control(GameAction::Action1);
        assert!(!harness.game().players[0].shots.is_empty());
        assert_eq!(harness.game().players[0].x, start);
        harness.tap_window(Vec2::new(120., 200.));
        harness.steps(3, FRAME);
        assert_eq!(harness.game().players[0].x, start);
    }
}

#[test]
fn the_touch_pad_and_a_guest_can_move_and_fire_their_own_jars() {
    let mut harness = title_harness();
    harness.use_phone(PhoneScreen::Portrait);
    harness.steps(3, FRAME);
    tap_row(&mut harness, "Co-op (2nd on pad or keys)");
    harness.tap_control(GameAction::Action1);
    harness.steps(3, FRAME);
    harness.tap_control(GameAction::Action1);
    harness.steps(3, FRAME);
    let position = |game: &SpaceInvadersGame| [game.players[0].x, game.players[1].x];
    let [first, second] = position(harness.game());
    harness.tap_control(GameAction::MoveLeft);
    assert!(harness.game().players[0].x < first);
    assert_eq!(harness.game().players[1].x, second);
    let moved = harness.game().players[0].x;
    harness.tap_control(GameAction::Action1);
    assert!(!harness.game().players[0].shots.is_empty());
    assert!(harness.game().players[1].shots.is_empty());
    harness.tap_remote(PlayerId::P2, REMOTE_ACTION_MOVE_RIGHT | REMOTE_ACTION_1);
    assert_eq!(harness.game().players[0].x, moved);
    assert!(harness.game().players[1].x > second);
    assert!(!harness.game().players[1].shots.is_empty());
}

#[test]
fn portrait_phone_score_stays_at_least_twelve_css_px_inside_the_hud_band() {
    use engine_core::test_support::DrawCommand;

    for mode in [GameMode::SinglePlayer, GameMode::TwoPlayerCoop] {
        let mut run = crate::test_support::harness(mode, ChaosMode::Normal);
        run.use_phone(PhoneScreen::Portrait);
        run.steps(2, FRAME);
        let (scale, view) = run.context(|_, ctx| (ctx.touch.menu_scale(), ctx.game_ui_bounds()));
        let expected: &[&str] = match mode {
            GameMode::SinglePlayer => &["SCORE "],
            GameMode::TwoPlayerCoop => &["P1 ", "P2 "],
        };
        for prefix in expected {
            let label = run
                .ui_commands()
                .iter()
                .find_map(|command| match command {
                    DrawCommand::Text { data, .. } if data.text.starts_with(prefix) => Some(data),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {prefix} in {mode:?}"));
            assert!(
                label.height / scale >= 12.0,
                "{mode:?} {prefix} is {} CSS px",
                label.height / scale
            );
            let bounds = label.glyph_bounds().expect("HUD glyphs");
            assert!(bounds.left() >= view.left() && bounds.right() <= view.right());
            assert!(bounds.bottom() <= view.top() + 45.0, "stays above saucer flyby lane");
        }
    }

    // Active notices replace the chaos banner on phones rather than overlapping it.
    let mut run = crate::test_support::harness(GameMode::SinglePlayer, ChaosMode::Insane);
    run.use_phone(PhoneScreen::Portrait);
    run.context(|game, _| game.notice = Some((Notice::SaucerBonus(100), 1.0)));
    run.steps(2, FRAME);
    let banner = ChaosTheme::for_mode(ChaosMode::Insane).banner_text.expect("Insane banner");
    let expected_banner = format!("L1/7 {banner}");
    assert!(run.draws_text("SAUCER +100"), "active notice renders on phone");
    assert!(!run.draws_text(&expected_banner), "chaos banner yields while a notice is active");
    run.context(|game, _| game.notice = None);
    run.steps(2, FRAME);
    assert!(run.draws_text(&expected_banner), "chaos banner returns once the notice clears");
}
