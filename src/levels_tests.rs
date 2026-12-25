//! Integration tests for Toast Busters' seven-level progression, Poptergeist's pop-up,
//! Stay Pufft boss isolation and defeat ownership, wave-transition cleanup, simultaneous
//! clear/defeat precedence, and Level Card / Boss Bar layout bounds.

use engine_core::prelude::*;
use engine_core::test_support::{DrawCommand, GameHarness, PhoneScreen};

use crate::art::*;
use crate::constants::*;
use crate::levels::*;
use crate::test_support::*;
use crate::types::*;

fn rects_overlap(first: Rect, second: Rect) -> bool {
    first.left() < second.right()
        && first.right() > second.left()
        && first.top() < second.bottom()
        && first.bottom() > second.top()
}

fn dismiss_level_card(harness: &mut GameHarness<SpaceInvadersGame>) {
    assert!(matches!(harness.game().state, GameState::LevelCard { .. }));
    step_with(harness, &[press(KeyCode::Space)], &[]);
    step_with(harness, &[release(KeyCode::Space)], &[]);
    assert_eq!(harness.game().state, GameState::Playing);
}

#[test]
fn full_seven_level_run_walks_every_bread_preserves_state_and_unlocks_only_after_finale() {
    let mut harness = title_harness();
    harness.context(|game, ctx| {
        game.mode = GameMode::TwoPlayerCoop;
        game.chaos_mode = ChaosMode::Insane;
        ctx.chaos_mode = ChaosMode::Insane;
        game.start_game(ctx);
    });

    // Damage P1 on Level 1 to prove life loss carries through and suppresses PERFECT_*.
    harness.game_mut().players[0].lives = STARTING_LIVES - 1;
    harness.game_mut().players[0].shot_streak = 4;

    let expected_kinds = [
        Toasted::PlainWraith,
        Toasted::RyeIP,
        Toasted::Bagelgeist,
        Toasted::SourDoom,
        Toasted::Poptergeist,
        Toasted::PainPerdu,
        Toasted::StayPufft,
    ];

    for (index, &expected_kind) in expected_kinds.iter().enumerate() {
        assert_eq!(harness.game().current_level, index);
        assert!(matches!(harness.game().state, GameState::LevelCard { .. }));
        assert!(
            harness
                .game()
                .invaders
                .iter()
                .all(|invader| invader.kind == expected_kind),
            "level {index} spawns only {expected_kind:?}"
        );
        // Toast shade tint matches Insane mode on every spawned invader.
        let expected_tint = toast_shade(ChaosMode::Insane);
        for invader in &harness.game().invaders {
            let color = harness
                .world()
                .get::<Sprite>(invader.entity)
                .expect("invader sprite")
                .color;
            assert_eq!(color, expected_tint, "level {index} carries chaos toast shade");
        }
        assert_eq!(
            harness.game().bunker_blocks.len(),
            BUNKER_COUNT * 10,
            "fresh butter bunkers for level {index}"
        );

        dismiss_level_card(&mut harness);

        // Leave one last target with 1 HP and shoot it via the real combat path.
        clear_field(&mut harness, |invader| invader.row == 0 && invader.column == 0);
        harness.context(|game, _| {
            if let Some(last) = game.invaders.first_mut() {
                last.hits_left = 1;
            }
        });
        let target = harness.game().invaders[0].entity;
        let aim = if expected_kind == Toasted::Bagelgeist {
            16.0
        } else {
            expected_kind.spec().sheet.cell.x / 2.0
        };
        shoot_into(&mut harness, 0, Target::Invader(target), aim);
        step_quietly(&mut harness, 6, &[]);

        if index + 1 < LEVEL_COUNT {
            assert!(
                matches!(harness.game().state, GameState::LevelCard { .. }),
                "clearing level {index} advances to the next level card"
            );
            assert_eq!(harness.game().current_level, index + 1);
            assert_eq!(harness.game().players[0].lives, STARTING_LIVES - 1);
            assert!(harness.game().players[0].shot_streak >= 4);
            assert!(
                !harness
                    .achievements()
                    .is_unlocked(crate::achievements::CLEAR_INSANE),
                "win achievements must not unlock before Stay Pufft falls"
            );
            assert!(
                !harness
                    .achievements()
                    .is_unlocked(crate::achievements::PERFECT_INSANE),
                "perfect achievements must not unlock before Stay Pufft falls"
            );
        } else {
            assert_eq!(harness.game().state, GameState::GameOver { won: true });
            assert!(harness.achievements().is_unlocked(crate::achievements::CLEAR_INSANE));
            assert!(!harness.achievements().is_unlocked(crate::achievements::PERFECT_INSANE));
        }
    }
}

#[test]
fn wave_transition_clears_outstanding_shots_without_breaking_streak_or_fire_caps() {
    let mut harness = harness_at_level(
        GameMode::TwoPlayerCoop,
        ChaosMode::Ridiculous,
        LEVEL_WHITE_BREAD,
    );
    clear_field(&mut harness, |invader| invader.row == 3 && invader.column == 4);
    harness.game_mut().players[0].shot_streak = 6;
    harness.game_mut().players[1].shot_streak = 3;

    // Put stray shots from both players into flight alongside the killing shot.
    let target = harness.game().invaders[0].entity;
    let _extra_p1 = spawn_test_shot(&mut harness, 0);
    let _extra_p2 = spawn_test_shot(&mut harness, 1);
    shoot_into(&mut harness, 0, Target::Invader(target), 32.0);
    step_quietly(&mut harness, 6, &[]);

    assert!(matches!(harness.game().state, GameState::LevelCard { .. }));
    assert_eq!(harness.game().current_level, LEVEL_RYE);
    assert!(harness.game().players[0].shots.is_empty());
    assert!(harness.game().players[0].fans.is_empty());
    assert!(harness.game().players[1].shots.is_empty());
    assert_eq!(harness.game().players[0].shot_streak, 7, "stray shots did not count as misses");
    assert_eq!(harness.game().players[1].shot_streak, 3, "P2 streak stayed intact");

    dismiss_level_card(&mut harness);
    // Both cannons can immediately fire again on Level 2.
    step_with(&mut harness, &[press(KeyCode::Space), press(KeyCode::Enter)], &[]);
    step_with(&mut harness, &[release(KeyCode::Space), release(KeyCode::Enter)], &[]);
    assert!(!harness.game().players[0].shots.is_empty());
    assert!(!harness.game().players[1].shots.is_empty());
}

#[test]
fn same_frame_defeat_takes_precedence_over_level_clear_on_intermediate_and_finale() {
    for level in [LEVEL_WHITE_BREAD, LEVEL_STAY_PUFFT] {
        let mut harness = harness_at_level(GameMode::SinglePlayer, ChaosMode::Normal, level);
        clear_field(&mut harness, |invader| invader.row == 0 && invader.column == 0);
        harness.context(|game, _| {
            game.invaders[0].hits_left = 1;
            game.players[0].lives = 1;
        });
        let target = harness.game().invaders[0].entity;
        let _shot = shoot_into(&mut harness, 0, Target::Invader(target), target_aim(level));
        // Drop a lethal crumb directly onto the cannon's top edge so both resolve together.
        let crumb = harness.context(|game, ctx| {
            let player = &game.players[0];
            let top = cannon_y(player.hero) + player.hero.half_envelope().y;
            game.spawn_enemy_shot(ctx.world, EnemyShotKind::Crumb, Vec2::new(player.x, top + 2.0), CRUMB_SPEED);
            game.enemy_shots.last().expect("crumb").entity
        });
        step_quietly(&mut harness, 4, &[crumb]);

        assert_eq!(
            harness.game().state,
            GameState::GameOver { won: false },
            "level {level}: defeat must outrank same-frame clear"
        );
        assert_eq!(harness.game().current_level, level);
        assert!(!harness.achievements().is_unlocked(crate::achievements::CLEAR_NORMAL));
    }
}

fn target_aim(level: usize) -> f32 {
    level_def(level).kind.spec().sheet.cell.x / 2.0
}

#[test]
fn boss_killing_volley_triggers_clear_and_score_submission_exactly_once() {
    let mut harness = harness_at_level(
        GameMode::SinglePlayer,
        ChaosMode::Ridiculous,
        LEVEL_STAY_PUFFT,
    );
    let boss_entity = harness.game().invaders[0].entity;
    harness.game_mut().invaders[0].hits_left = 1;

    // Aim two shots simultaneously into the 1-HP boss.
    let first = spawn_test_shot(&mut harness, 0);
    let second = spawn_test_shot(&mut harness, 0);
    step_quietly(&mut harness, 1, &[]);
    aim_shot(&mut harness, 0, first, Target::Invader(boss_entity), STAY_PUFFT.cell.x * 0.45);
    aim_shot(&mut harness, 0, second, Target::Invader(boss_entity), STAY_PUFFT.cell.x * 0.55);
    step_quietly(&mut harness, 6, &[]);

    assert_eq!(harness.game().state, GameState::GameOver { won: true });
    assert_eq!(harness.game().music.counts.clears, 1, "exactly one clear trigger");
    assert_eq!(harness.game().players[0].score, Toasted::StayPufft.spec().points);
    assert_eq!(harness.scores().top("single").len(), 1, "exactly one score entry");
}

#[test]
fn boss_encounter_is_isolated_from_formation_pipeline_and_immune_to_p2_freeze() {
    let mut harness = harness_at_level(
        GameMode::TwoPlayerCoop,
        ChaosMode::Normal,
        LEVEL_STAY_PUFFT,
    );
    let boss_entity = harness.game().invaders[0].entity;
    let initial_hp = harness.game().invaders[0].hits_left;
    assert_eq!(initial_hp, crate::gameplay::boss_max_hp(ChaosMode::Normal));

    // Step across the first telegraphed attack cycle without sweeping enemy shots.
    let mut saw_attack_clip = false;
    let mut saw_three_crumb_spread = false;
    for _ in 0..180 {
        harness.step(FRAME, &[]);
        assert!(harness.game().flyer.is_none(), "no flyers spawn during Stay Pufft finale");
        assert_eq!(harness.game().state, GameState::Playing, "boss never ends via formation landing");
        if machine_state(&harness, boss_entity) == ATTACK {
            saw_attack_clip = true;
        }
        if harness.game().enemy_shots.len() == 3 {
            saw_three_crumb_spread = true;
        }
    }
    assert!(saw_attack_clip, "Stay Pufft transitions into its attack clip");
    assert!(saw_three_crumb_spread, "Stay Pufft fires its three-crumb spread");

    // P2's Narrow jar finishing shot busts Stay Pufft rather than freezing him into a shield.
    harness.game_mut().invaders[0].hits_left = 1;
    shoot_into(&mut harness, 1, Target::Invader(boss_entity), STAY_PUFFT.cell.x / 2.0);
    step_quietly(&mut harness, 6, &[]);
    assert!(harness.game().shields.is_empty(), "Stay Pufft never becomes an ice shield");
    assert_eq!(harness.game().state, GameState::GameOver { won: true });
}

#[test]
fn poptergeist_pops_up_and_plays_jump_clip_on_odd_wall_bounces() {
    let mut harness = harness_at_level(
        GameMode::SinglePlayer,
        ChaosMode::Normal,
        LEVEL_TOASTER_PASTRIES,
    );
    // Position the formation near the right bound with a prior downward offset so the pop-up moves upward.
    harness.context(|game, _| {
        game.formation_offset = Vec2::new(135.0, -32.0);
        game.march_dir = 1.0;
        game.bounce_count = 0;
    });
    let sample = harness.game().invaders[0].entity;
    step_quietly(&mut harness, 10, &[]);
    assert_eq!(harness.game().bounce_count, 1);
    assert_eq!(harness.game().formation_offset.y, -32.0 + POPTERGEIST_POP_UP);
    assert_eq!(machine_state(&harness, sample), JUMP);
}

#[test]
fn level_card_and_boss_bar_fit_without_overlap_on_desktop_and_phone() {
    let touch_buttons = ["Menu", "Fire"];
    let screens: [(Option<PhoneScreen>, &str); 3] = [
        (None, "desktop"),
        (Some(PhoneScreen::Portrait), "phone portrait"),
        (Some(PhoneScreen::Landscape), "phone landscape"),
    ];
    for (screen, label) in screens {
        // Level 7 Stay Pufft Level Card.
        let mut card_run = title_harness();
        if let Some(phone) = screen {
            card_run.use_phone(phone);
        }
        card_run.context(|game, ctx| {
            game.mode = GameMode::TwoPlayerCoop;
            game.chaos_mode = ChaosMode::Insiculous;
            ctx.chaos_mode = ChaosMode::Insiculous;
            game.start_game(ctx);
            game.current_level = LEVEL_STAY_PUFFT;
        });
        card_run.steps(2, FRAME);
        let view = card_run.context(|_, ctx| ctx.game_ui_bounds());
        let texts: Vec<(&str, Rect)> = card_run
            .ui_commands()
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { data, .. } if !touch_buttons.contains(&data.text.as_str()) => {
                    data.glyph_bounds().map(|bounds| (data.text.as_str(), bounds))
                }
                _ => None,
            })
            .collect();
        assert!(texts.iter().any(|(text, _)| *text == "FINALE - STAY PUFFT"), "{label}");
        for (text, bounds) in &texts {
            assert!(
                bounds.left() >= view.left() - 1.0
                    && bounds.right() <= view.right() + 1.0
                    && bounds.top() >= view.top() - 1.0
                    && bounds.bottom() <= view.bottom() + 1.0,
                "{label} card: text {text:?} overflowed {view:?}: {bounds:?}"
            );
        }
        for first in 0..texts.len() {
            for second in (first + 1)..texts.len() {
                assert!(
                    !rects_overlap(texts[first].1, texts[second].1),
                    "{label} card: {:?} overlaps {:?}",
                    texts[first].0,
                    texts[second].0
                );
            }
        }

        // Boss health bar during live Level 7 play.
        let mut boss_run = harness_at_level(
            GameMode::TwoPlayerCoop,
            ChaosMode::Insiculous,
            LEVEL_STAY_PUFFT,
        );
        if let Some(phone) = screen {
            boss_run.use_phone(phone);
        }
        boss_run.steps(2, FRAME);
        let boss_view = boss_run.context(|_, ctx| ctx.game_ui_bounds());
        let boss_texts: Vec<(&str, Rect)> = boss_run
            .ui_commands()
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { data, .. } if !touch_buttons.contains(&data.text.as_str()) => {
                    data.glyph_bounds().map(|bounds| (data.text.as_str(), bounds))
                }
                _ => None,
            })
            .collect();
        assert!(
            boss_texts.iter().any(|(text, _)| text.starts_with("STAY PUFFT")),
            "{label}: missing Stay Pufft health bar label"
        );
        for (text, bounds) in &boss_texts {
            assert!(
                bounds.left() >= boss_view.left() - 1.0
                    && bounds.right() <= boss_view.right() + 1.0
                    && bounds.top() >= boss_view.top() - 1.0
                    && bounds.bottom() <= boss_view.bottom() + 1.0,
                "{label} boss bar: text {text:?} overflowed {boss_view:?}: {bounds:?}"
            );
        }
    }
}

#[test]
fn straight_player_shot_cancels_angled_outer_boss_crumb_between_samples() {
    let mut harness = harness_at_level(
        GameMode::SinglePlayer,
        ChaosMode::Ridiculous,
        LEVEL_STAY_PUFFT,
    );
    let combined_half_x = player_shot_half_collider(Hero::Wide).x + half_size(&BURNT_CRUMB).x;
    let outer_vx = 150.0;
    let player_start = Vec2::new(0.0, -40.0);
    // Placed so neither t=0 nor t=FRAME overlaps statically (at t=FRAME, dx = combined_half_x + 0.8),
    // yet the crumb's horizontal closing speed (150 px/s -> 1.25 px half-frame inflation) catches the cross.
    let crumb_start = Vec2::new(
        -(combined_half_x + 0.8) - outer_vx * FRAME,
        player_start.y + (PLAYER_SHOT_SPEED + CRUMB_SPEED) * FRAME,
    );
    let (player_shot, boss_crumb) = harness.context(|game, ctx| {
        game.spawn_player_shot(ctx.world, 0, player_start);
        let shot = *game.players[0].shots.last().expect("player shot");

        let crumb_recipe = crate::spawning::ShotRecipe {
            name: "Burnt Crumb",
            spec: &BURNT_CRUMB,
            sheet: game.sheets.enemy_shot(EnemyShotKind::Crumb),
            depth: BURNT_CRUMB_DEPTH,
            half_collider: half_size(&BURNT_CRUMB),
        };
        let crumb = crate::spawning::spawn_shot(
            ctx.world,
            &mut game.physics,
            &crumb_recipe,
            crumb_start,
            Vec2::new(outer_vx, -CRUMB_SPEED),
        );
        game.enemy_shots.push(EnemyShot {
            entity: crumb,
            kind: EnemyShotKind::Crumb,
        });
        (shot, crumb)
    });

    assert!(
        (player_start.x - crumb_start.x).abs() > combined_half_x,
        "initial endpoints must not overlap"
    );
    harness.step(FRAME, &[]);
    assert!(
        !harness.game().players[0].shots.contains(&player_shot),
        "straight player shot must cancel against angled boss crumb"
    );
    assert!(
        !harness.game().enemy_shots.iter().any(|shot| shot.entity == boss_crumb),
        "angled outer boss crumb must cancel"
    );
}
