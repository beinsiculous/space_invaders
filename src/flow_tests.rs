//! The match through the engine's `GameHarness` over the synced art: the cannons'
//! facing, muzzles and `fire`, the three ways a hurt plays, the life icons, the HUD's
//! text in its boxes, and what a restart or a quit leaves behind.

use engine_core::prelude::*;
use engine_core::test_support::DrawCommand;

use crate::art::*;
use crate::constants::*;
use crate::hud::{slot_box, Slot};
use crate::test_support::*;
use crate::types::*;

fn cannon(harness: &engine_core::test_support::GameHarness<SpaceInvadersGame>, index: usize) -> EntityId {
    harness.game().players[index].entity.expect("the cannon stands")
}

#[test]
fn the_solo_cannon_is_wide_centred_on_the_ground_with_three_lives() {
    let harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
    let game = harness.game();
    assert_eq!(game.players.len(), 1);
    assert_eq!(game.players[0].hero, Hero::Wide);
    assert_eq!(position_of(&harness, cannon(&harness, 0)), Vec2::new(0.0, cannon_y(Hero::Wide)));
    assert_eq!(game.players[0].lives, STARTING_LIVES);
    assert_eq!(game.invaders.len(), 40);
    assert_eq!(game.bunker_blocks.len(), 40);
}

#[test]
fn a_cannon_faces_the_way_it_moved_and_its_muzzle_and_shot_mirror_with_it() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
    let entity = cannon(&harness, 0);
    step_with(&mut harness, &[press(KeyCode::KeyA)], &[]);
    step_quietly(&mut harness, 10, &[]);
    step_with(&mut harness, &[release(KeyCode::KeyA)], &[]);
    step_quietly(&mut harness, 2, &[]);

    let game = harness.game();
    let player = &game.players[0];
    assert_eq!(player.facing, Facing::Left);
    let transform = harness.world().get::<Transform2D>(entity).expect("a transform");
    assert!(transform.scale.x < 0.0, "a negative x-scale mirrors the cell");
    assert_eq!(transform.position, Vec2::new(player.x, cannon_y(Hero::Wide)), "the body is the collider's centre");
    let sprite = harness.world().get::<Sprite>(entity).expect("a sprite");
    assert_eq!(sprite.offset.x, -WIDE.sprite_offset().x);
    let offset = Hero::Wide.muzzle_offset();
    assert_eq!(game.muzzle(0), Vec2::new(player.x - offset.x, cannon_y(Hero::Wide) + offset.y));

    step_with(&mut harness, &[press(KeyCode::Space)], &[]);
    step_with(&mut harness, &[release(KeyCode::Space)], &[]);
    let game = harness.game();
    let shot = game.players[0].shots[0];
    let shot_x = harness.world().get::<Transform2D>(shot).map(|t| t.position.x).expect("a shot");
    assert_eq!(shot_x, game.muzzle(0).x, "the jet leaves the mirrored muzzle");

    // And back: a move right turns the art, the offset and the muzzle back.
    step_with(&mut harness, &[press(KeyCode::KeyD)], &[]);
    step_quietly(&mut harness, 5, &[]);
    step_with(&mut harness, &[release(KeyCode::KeyD)], &[]);
    step_quietly(&mut harness, 2, &[]);
    let game = harness.game();
    let player = &game.players[0];
    assert_eq!(player.facing, Facing::Right);
    assert!(harness.world().get::<Transform2D>(entity).expect("a transform").scale.x > 0.0);
    assert_eq!(harness.world().get::<Sprite>(entity).expect("a sprite").offset.x, WIDE.sprite_offset().x);
    assert_eq!(game.muzzle(0), Vec2::new(player.x + offset.x, cannon_y(Hero::Wide) + offset.y));
}

#[test]
fn crumbs_landing_on_both_coop_cannons_in_one_frame_cost_each_one_life() {
    let mut harness = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    // Spawned in this order the frame's hits read [0, 1, 0]: player one must still lose
    // only one life.
    let crumbs = [
        drop_on_cannon(&mut harness, 0, EnemyShotKind::Crumb),
        drop_on_cannon(&mut harness, 1, EnemyShotKind::Crumb),
        harness.context(|game, ctx| {
            let player = &game.players[0];
            let top = cannon_y(player.hero) + player.hero.half_envelope().y;
            game.spawn_enemy_shot(ctx.world, EnemyShotKind::Crumb, Vec2::new(player.x + 6.0, top + 20.0), CRUMB_SPEED);
            game.enemy_shots.last().map(|shot| shot.entity).expect("a crumb")
        }),
    ];
    step_quietly(&mut harness, 10, &crumbs);
    let lives: Vec<u32> = harness.game().players.iter().map(|player| player.lives).collect();
    assert_eq!(lives, [STARTING_LIVES - 1, STARTING_LIVES - 1]);
}

#[test]
fn a_match_ending_mid_hurt_stands_the_surviving_cannon_back_up() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
    let entity = cannon(&harness, 0);
    let crumb = drop_on_cannon(&mut harness, 0, EnemyShotKind::Crumb);
    for _ in 0..10 {
        if harness.game().players[0].respawn_in.is_some() { break; }
        step_quietly(&mut harness, 1, &[crumb]);
    }
    assert!(harness.game().players[0].respawn_in.is_some(), "the cannon is mid-hurt");
    harness.context(|game, ctx| game.finish_game(ctx, false));
    step_quietly(&mut harness, 30, &[]);
    let game = harness.game();
    assert!(game.players[0].respawn_in.is_none());
    assert!(harness.world().get::<Sprite>(entity).expect("a sprite").visible, "it stands in the game-over scene");
    assert_eq!(position_of(&harness, entity).x, cannon_spawn_x(1, 0));
}

#[test]
fn a_ridiculous_volley_spreads_from_the_five_drawn_drops() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Ridiculous);
    step_with(&mut harness, &[press(KeyCode::Space)], &[]);
    let game = harness.game();
    assert_eq!(machine_state(&harness, cannon(&harness, 0)), SPREAD);
    let mut xs: Vec<f32> = game.players[0].shots.iter()
        .map(|&shot| position_of(&harness, shot).x)
        .collect();
    xs.sort_by(f32::total_cmp);
    assert_eq!(xs, [-5.5, -0.5, 5.5, 10.5, 15.5]);
    step_quietly(&mut harness, 3, &[]);
    let shots = &harness.game().players[0].shots;
    assert!(position_of(&harness, shots[0]).x < xs[0]);
    assert!(position_of(&harness, shots[4]).x > xs[4]);
}

#[test]
fn both_jars_fan_out_independently_and_mirror_with_their_facing() {
    let mut harness = harness(GameMode::TwoPlayerCoop, ChaosMode::Insiculous);
    step_with(&mut harness, &[press(KeyCode::KeyA), press(KeyCode::Space), press(KeyCode::Enter)], &[]);
    let game = harness.game();
    let wide = &game.players[0];
    let narrow = &game.players[1];
    assert_eq!(wide.shots.len(), 5);
    assert_eq!(position_of(&harness, wide.shots[0]).x, wide.x + 5.5);
    assert_eq!(narrow.shots.len(), 5);
    assert_eq!(machine_state(&harness, cannon(&harness, 1)), SPREAD);
    assert_eq!(position_of(&harness, narrow.shots[0]).x, narrow.x - 14.5);
    let rear = wide.shots[0];
    let start = position_of(&harness, rear);
    step_quietly(&mut harness, 2, &[]);
    assert!(position_of(&harness, rear).x > start.x);
}

#[test]
fn rapid_fire_reloads_once_per_cycle_and_stops_after_release() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Insane);
    let entity = cannon(&harness, 0);
    step_with(&mut harness, &[press(KeyCode::Space)], &[]);
    assert_eq!(machine_state(&harness, entity), RAPID);
    step_quietly(&mut harness, 10, &[]);
    assert_eq!(harness.game().music.counts.shots, 1);
    step_quietly(&mut harness, 8, &[]);
    assert_eq!(harness.game().music.counts.shots, 2);
    step_with(&mut harness, &[release(KeyCode::Space)], &[]);
    step_quietly(&mut harness, 20, &[]);
    assert_eq!(machine_state(&harness, entity), IDLE);
    assert_eq!(harness.game().music.counts.shots, 2);
}

#[test]
fn a_fire_plays_out_before_movement_turns_it_into_a_walk() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
    let entity = cannon(&harness, 0);
    step_with(&mut harness, &[press(KeyCode::Space)], &[]);
    step_with(&mut harness, &[release(KeyCode::Space), press(KeyCode::KeyD)], &[]);
    assert_eq!(machine_state(&harness, entity), FIRE, "moving does not cut the shot short");
    step_quietly(&mut harness, 15, &[]);
    assert_eq!(machine_state(&harness, entity), WALK, "the shot played out, then the walk");
}

#[test]
fn a_surviving_hit_hides_the_cannon_for_its_hurt_then_it_reappears_at_its_spawn() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
    let entity = cannon(&harness, 0);
    harness.context(|game, _| game.players[0].x = 200.0);
    step_quietly(&mut harness, 2, &[]);
    let crumb = drop_on_cannon(&mut harness, 0, EnemyShotKind::Crumb);
    for _ in 0..10 {
        if harness.game().players[0].lives < STARTING_LIVES { break; }
        step_quietly(&mut harness, 1, &[crumb]);
    }
    // Hold a direction through the hurt: the respawn is still authoritative.
    step_with(&mut harness, &[press(KeyCode::KeyD)], &[]);
    let game = harness.game();
    assert_eq!(game.players[0].lives, STARTING_LIVES - 1);
    assert!(game.players[0].respawn_in.is_some());
    assert!(!harness.world().get::<Sprite>(entity).expect("a sprite").visible, "hidden while it hurts");
    let hurt = *game.transient_visuals.last().expect("the hurt plays");
    assert_eq!(machine_state(&harness, hurt), HURT);

    let mut frames_hidden = 0;
    while harness.game().players[0].respawn_in.is_some() {
        step_quietly(&mut harness, 1, &[]);
        frames_hidden += 1;
        assert!(frames_hidden < 60, "the cannon never came back");
    }
    assert_eq!(position_of(&harness, entity).x, cannon_spawn_x(1, 0), "it reappears at its spawn");
    assert!(harness.world().get::<Sprite>(entity).expect("a sprite").visible);
    assert!(!harness.world().entities().contains(&hurt), "the surviving hurt ended itself");
    step_quietly(&mut harness, 1, &[]);
    let after = position_of(&harness, entity).x;
    assert!(after > cannon_spawn_x(1, 0) && after < 20.0, "it moves on from the spawn, not from where it fell: {after}");
}

#[test]
fn one_coop_cannon_out_holds_its_hurt_while_the_other_plays_on() {
    let mut harness = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    harness.context(|game, _| game.players[1].lives = 1);
    let crumb = drop_on_cannon(&mut harness, 1, EnemyShotKind::Crumb);
    step_quietly(&mut harness, 10, &[crumb]);
    let game = harness.game();
    assert!(game.players[1].entity.is_none(), "Narrow's cannon is gone");
    assert_eq!(game.state, GameState::Playing, "Wide plays on");
    let hurt = *game.transient_visuals.last().expect("the hurt");
    step_quietly(&mut harness, 60, &[]);
    assert!(harness.world().entities().contains(&hurt), "the last life's hurt holds its final frame");
    assert_eq!(machine_state(&harness, hurt), HURT);
}

#[test]
fn the_final_defeat_holds_the_hurt_until_a_restart_or_a_quit() {
    for quit in [false, true] {
        let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
        harness.context(|game, _| game.players[0].lives = 1);
        let crumb = drop_on_cannon(&mut harness, 0, EnemyShotKind::Crumb);
        step_quietly(&mut harness, 10, &[crumb]);
        assert_eq!(harness.game().state, GameState::GameOver { won: false });
        let hurt = *harness.game().transient_visuals.last().expect("the hurt");
        step_quietly(&mut harness, 60, &[]);
        assert!(harness.world().entities().contains(&hurt));

        harness.context(|game, ctx| if quit { game.reset_to_title(ctx.world) } else { game.start_game(ctx) });
        assert!(!harness.world().entities().contains(&hurt), "quit {quit}: the held hurt ends");
        assert!(harness.game().transient_visuals.is_empty());
    }
}

#[test]
fn scores_and_remaining_lives_share_a_row_in_wide_and_narrow_scene_panels() {
    let mut harness = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    for (panel, draw_scale) in [
        (Rect::new(200.0, 92.0, 988.0, 718.0), 1.0),
        (Rect::new(200.0, 92.0, 648.0, 478.0), 1.25),
    ] {
        harness.context(|game, ctx| {
            game.players[0].lives = 1;
            let editor_scale = 1.25;
            ctx.ui.set_pixels_per_point(editor_scale);
            ctx.clip_engine_ui(Rect::from_pos_size(panel.position() / editor_scale, panel.size() / editor_scale));
            ctx.ui.set_pixels_per_point(draw_scale);
            assert_eq!(ctx.game_ui_bounds(), Rect::from_pos_size(panel.position() / draw_scale, panel.size() / draw_scale));
            let start = ctx.ui.draw_list().commands().len();
            game.draw_ui(ctx);
            let commands = &ctx.ui.draw_list().commands()[start..];
            let sheet = &game.sheets.life_icon;
            let images: Vec<_> = commands.iter().filter_map(|command| match command {
                DrawCommand::Image { bounds, texture_id, texture_region, .. }
                    if *texture_id == sheet.texture.id => Some((*bounds, *texture_region)),
                _ => None,
            }).collect();
            assert_eq!(images.len(), 1 + STARTING_LIVES as usize);
            let icon = |look: &str| {
                let (_, clip) = sheet.clips.iter().find(|(name, _)| name == look).expect("the look's icon");
                sheet.grid.uv_rect(clip.frame_indices[0])
            };
            assert_eq!(images[0].1, icon("strawberry_wide"));
            assert!(images[1..].iter().all(|(_, region)| *region == icon("strawberry_narrow")));

            for (label, icon_index) in [("P1 0", 0), ("P2 0", 1)] {
                let score = commands.iter().find_map(|command| match command {
                    DrawCommand::Text { data, .. } if data.text == label => Some(data),
                    _ => None,
                }).expect("the score is drawn");
                let icon = images[icon_index].0;
                assert!(panel.contains(icon.min()) && panel.contains(icon.max()));
                assert!(panel.contains(score.position));
                assert!(score.position.y < icon.bottom() && score.position.y + score.height > icon.top());
                if icon_index == 0 {
                    assert!(score.position.x + score.width < icon.left());
                } else {
                    assert!(icon.right() < score.position.x);
                }
            }
        });
    }
    harness.context(|game, ctx| {
        ctx.ui.set_pixels_per_point(1.0);
        game.reset_to_title(ctx.world);
        let start = ctx.ui.draw_list().commands().len();
        game.draw_ui(ctx);
        assert!(!ctx.ui.draw_list().commands()[start..].iter().any(|command| {
            matches!(command, DrawCommand::Image { texture_id, .. } if *texture_id == game.sheets.life_icon.texture.id)
        }));
    });
}

#[test]
fn every_hud_string_fits_its_box_in_the_real_font() {
    let mut harness = harness(GameMode::TwoPlayerCoop, ChaosMode::Insiculous);
    let longest: Vec<(Slot, String)> = vec![
        (Slot::Score { player: 0 }, "SCORE 9999999".to_string()),
        (Slot::Score { player: 1 }, "WWW 9999999".to_string()),
        (Slot::Streak { player: 0 }, "STREAK x999".to_string()),
        (Slot::Name { player: 0 }, "WWWWWWWWWWWWWWWW".to_string()),
        (Slot::Transient, "CRUMBS IN THE JAR!".to_string()),
        (Slot::Transient, "SAUCER +300".to_string()),
        (Slot::Transient, "THE ALA-MOAN +100".to_string()),
        (Slot::Transient, "SANDWICH! +60".to_string()),
        (Slot::Transient, "BUTTER TO THE RESCUE!".to_string()),
    ];
    let banners: Vec<(Slot, String)> = ChaosMode::ALL.iter()
        .filter_map(|&mode| ChaosTheme::for_mode(mode).banner_text)
        .map(|banner| (Slot::Banner, banner.to_string()))
        .collect();
    harness.context(|_, ctx| {
        for (slot, text) in longest.iter().chain(&banners) {
            let size = ctx.ui.measure_text_styled(text, HUD_FONT_SIZE);
            let bounds = slot_box(*slot);
            assert!(size.x <= bounds.width, "{text:?} is {} wide in a {} box", size.x, bounds.width);
            assert!(size.y <= bounds.height + 2.0, "{text:?} is {} tall in a {} row", size.y, bounds.height);
        }
    });
}

#[test]
fn a_restart_or_a_quit_ends_every_one_shot_and_every_shot() {
    for quit in [false, true] {
        let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
        harness.context(|game, ctx| {
            game.spawn_ice_burst(ctx.world, Vec2::ZERO);
            let sheet = game.sheets.plain_wraith.clone();
            game.save_toast(ctx.world, (&PLAIN_WRAITH, &sheet), Spread::Grape, Vec2::ZERO, true);
            game.wave_over_in = Some(1.0);
            game.spawn_enemy_shot(ctx.world, EnemyShotKind::DryCrumb, Vec2::new(0.0, 100.0), DRY_CRUMB_SPEED);
            game.spawn_player_shot(ctx.world, 0, Vec2::new(0.0, -100.0));
        });
        let mut effects = harness.game().transient_visuals.clone();
        effects.push(harness.game().saved[0].entity);
        harness.context(|game, ctx| if quit { game.reset_to_title(ctx.world) } else { game.start_game(ctx) });
        let game = harness.game();
        assert!(game.saved.is_empty() && game.wave_over_in.is_none());
        assert!(game.transient_visuals.is_empty() && game.enemy_shots.is_empty() && game.players[0].shots.is_empty());
        for effect in effects {
            assert!(!harness.world().entities().contains(&effect), "quit {quit}");
        }
    }
}

#[test]
fn the_countertop_stays_up_under_the_menus_and_no_lattice_draws_over_its_grout() {
    let mut harness = title_harness();
    let countertop = harness.game().countertop.expect("the countertop");
    let map = harness.world().get::<Tilemap>(countertop).expect("a map");
    assert!(map.width as f32 * COUNTERTOP_TILE_PX >= WIN_W && map.height as f32 * COUNTERTOP_TILE_PX >= WIN_H);
    let lattices = |harness: &engine_core::test_support::GameHarness<SpaceInvadersGame>| {
        harness.world().entities().into_iter()
            .filter(|&entity| harness.world().get::<GridBackdrop>(entity).is_some())
            .count()
    };
    assert_eq!(lattices(&harness), 0, "the grout is the grid; a lattice over it reads as two");
    harness.context(|game, ctx| game.start_game(ctx));
    step_quietly(&mut harness, 1, &[]);
    assert_eq!(lattices(&harness), 0, "nor in a match");
}

#[test]
fn a_fan_under_cover_spends_two_blocks_and_breaks_a_streak() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Ridiculous);
    harness.context(|game, _| {
        game.players[0].x = BUNKER_XS[1];
        game.players[0].shot_streak = 5;
    });
    step_quietly(&mut harness, 2, &[]);
    step_with(&mut harness, &[press(KeyCode::Space)], &[]);
    step_with(&mut harness, &[release(KeyCode::Space)], &[]);
    step_quietly(&mut harness, 12, &[]);
    let game = harness.game();
    assert_eq!(game.bunkers[1].damage, 2);
    assert!(game.players[0].shots.is_empty());
    assert!(game.players[0].fans.is_empty());
    assert_eq!(game.players[0].shot_streak, 0);
}

#[test]
fn a_single_bust_saves_the_streak_when_the_rest_of_a_fan_misses() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Insiculous);
    clear_field(&mut harness, |slice| slice.row == 3 && (slice.column == 4 || slice.column == 9));
    harness.context(|game, _| game.players[0].shot_streak = 5);
    step_with(&mut harness, &[press(KeyCode::Space)], &[]);
    step_with(&mut harness, &[release(KeyCode::Space)], &[]);
    let shot = harness.game().players[0].shots[2];
    let slice = harness.game().invaders[0].entity;
    aim_shot(&mut harness, shot, Target::Invader(slice), 32.0);
    step_quietly(&mut harness, 70, &[]);
    let player = &harness.game().players[0];
    assert!(player.fans.is_empty());
    assert_eq!(player.shot_streak, 6);
}

/// Fixed world measurements prevent an art change and its sidecar from silently moving
/// both the cannon and the expected values in tests derived from the new sheet.
#[test]
fn cannon_roles_preserve_their_travel_limits_and_mirrored_launch_geometry() {
    for chaos in [ChaosMode::Normal, ChaosMode::Insane, ChaosMode::Ridiculous, ChaosMode::Insiculous] {
        let spread = matches!(chaos, ChaosMode::Ridiculous | ChaosMode::Insiculous);
        for (first, second, direction) in [
            (KeyCode::KeyA, KeyCode::ArrowLeft, -1.0),
            (KeyCode::KeyD, KeyCode::ArrowRight, 1.0),
        ] {
            let mut game = harness(GameMode::TwoPlayerCoop, chaos);
            step_with(&mut game, &[press(first), press(second), press(KeyCode::Space), press(KeyCode::Enter)], &[]);
            for (index, half, limit, offset, height) in [
                (0, Vec2::new(23.0, 27.0), 357.0, 6.5, -237.0),
                (1, Vec2::new(17.0, 23.5), 363.0, -2.5, -252.0),
            ] {
                let player = &game.game().players[index];
                assert_eq!(player.hero.half_envelope(), half);
                assert_eq!(cannon_max_x(player.hero), limit);
                assert_eq!(game.game().muzzle(index), Vec2::new(player.x + offset * direction, height));
                let expected: &[(f32, f32)] = match (index, spread) {
                    (0, true) => &[(-5.5,-233.0),(-0.5,-232.0),(5.5,-230.0),(10.5,-232.0),(15.5,-233.0)],
                    (0, false) => &[(6.5,-231.0)],
                    (_, true) => &[(-14.5,-243.0),(-9.5,-241.0),(-3.5,-240.0),(1.5,-241.0),(7.5,-243.0)],
                    (_, false) => &[(-2.5,-246.0)],
                };
                assert_eq!(player.shots.len(), expected.len());
                for (&shot, &(horizontal, vertical)) in player.shots.iter().zip(expected) {
                    assert_eq!(position_of(&game, shot), Vec2::new(player.x + horizontal * direction, vertical));
                }
            }
        }
    }
}

#[cfg(feature = "editor")]
#[test]
fn editor_stop_then_play_runs_two_clean_coop_cycles() {
    use editor_integration::EditorGame;
    use engine_core::test_support::{GameHarness, InputEvent};

    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let config = crate::game_config(assets.to_str().expect("the asset path is UTF-8"));
    let prefs = std::env::temp_dir().join("insiculous_space_invaders_editor_stop_play_test.json");
    let editor = EditorGame::new(SpaceInvadersGame::default()).with_prefs_path(prefs);
    let mut harness = GameHarness::new(editor, config);
    harness.step(FRAME, &[]);

    let tap = |harness: &mut GameHarness<EditorGame<SpaceInvadersGame>>, key: KeyCode| {
        harness.step(FRAME, &[InputEvent::KeyPressed(key)]);
        harness.step(FRAME, &[InputEvent::KeyReleased(key)]);
    };

    for cycle in 1..=2 {
        tap(&mut harness, KeyCode::F5);
        harness.steps(2, FRAME);
        assert_eq!(harness.game().inner().state, GameState::TitleScreen { selection: 0 }, "cycle {cycle}");
        tap(&mut harness, KeyCode::ArrowDown);
        tap(&mut harness, KeyCode::Enter);
        tap(&mut harness, KeyCode::Enter);
        harness.steps(2, FRAME);
        assert!(matches!(harness.game().inner().state, GameState::LevelCard { .. }), "cycle {cycle} opened level card");
        tap(&mut harness, KeyCode::Enter);
        harness.steps(4, FRAME);
        assert_eq!(harness.game().inner().state, GameState::Playing, "cycle {cycle} entered match");
        assert_eq!(harness.game().inner().players.len(), 2, "cycle {cycle} spawned two cannons");
        assert!(!harness.game().inner().invaders.is_empty(), "cycle {cycle} spawned fleet");
        for player in &harness.game().inner().players {
            let entity = player.entity.expect("live cannon");
            assert!(harness.world().validate_entity(&entity).is_ok());
        }

        harness.step(
            FRAME,
            &[
                InputEvent::KeyPressed(KeyCode::ControlLeft),
                InputEvent::KeyPressed(KeyCode::ShiftLeft),
            ],
        );
        harness.step(FRAME, &[InputEvent::KeyPressed(KeyCode::KeyP)]);
        harness.step(
            FRAME,
            &[
                InputEvent::KeyReleased(KeyCode::KeyP),
                InputEvent::KeyReleased(KeyCode::ShiftLeft),
                InputEvent::KeyReleased(KeyCode::ControlLeft),
            ],
        );
        harness.step(FRAME, &[]);
        assert_eq!(harness.game().inner().state, GameState::TitleScreen { selection: 0 });
        assert!(harness.game().inner().invaders.is_empty());
    }
}

mod creator;
mod wardrobe;
