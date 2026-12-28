//! Equip on the paused actor, then exercise the existing match lifecycle.
use super::*;
use engine_core::test_support::{GameHarness, InputEvent};

/// From a match, open Profile on the pause menu and dress a seat in `picks`, each a screen and what
/// is chosen on it.
fn dress_from_pause(harness: &mut GameHarness<SpaceInvadersGame>, index: usize, picks: &[[&str; 2]]) {
    harness.tap(KeyCode::ArrowDown);
    harness.tap(KeyCode::Enter);
    assert!(harness.game().wardrobe.as_ref().unwrap().is_open());
    if index == 1 {
        harness.choose_on_player_screen("Player 2 (P2)");
    }
    dress(harness, picks);
    assert!(harness.game().pause.is_active());
}

fn dress(harness: &mut GameHarness<SpaceInvadersGame>, picks: &[[&str; 2]]) {
    for name in picks.iter().flatten() {
        harness.choose_on_player_screen(name);
    }
    harness.choose_on_player_screen("Close");
    if harness.game().wardrobe.as_ref().unwrap().is_open() {
        // Nothing here is saved, which a player is told once.
        harness.choose_on_player_screen("Continue");
    }
    assert!(!harness.game().wardrobe.as_ref().unwrap().is_open());
}

const GRAPE_AND_GOLD: [[&str; 2]; 2] = [["Look", "Grape"], ["Lid", "Gold lid"]];

fn equip_from_pause(harness: &mut GameHarness<SpaceInvadersGame>, index: usize) {
    dress_from_pause(harness, index, &GRAPE_AND_GOLD);
    let wardrobe = harness.game().wardrobe.as_ref().unwrap();
    assert_eq!(wardrobe.equipped(index).icon(index), ["grape_wide_gold", "grape_narrow_gold"][index]);
}

/// The jar he is drawn as and what is on his mouth.
fn look_of(game: &GameHarness<SpaceInvadersGame>, entity: EntityId) -> (u32, WornSprites) {
    let world = game.world();
    (world.get::<Sprite>(entity).unwrap().texture_handle, world.get::<WornSprites>(entity).expect("a jar always wears something").clone())
}

fn choose_jar(harness: &mut GameHarness<SpaceInvadersGame>, index: usize) {
    harness.tap(KeyCode::Escape);
    equip_from_pause(harness, index);
    harness.tap(KeyCode::Escape);
}

#[test]
fn changing_flavor_keeps_the_live_volley_and_dresses_the_next_one() {
    for index in 0..2 {
        let mut game = harness(GameMode::TwoPlayerCoop, ChaosMode::Ridiculous);
        let key = [KeyCode::Space, KeyCode::Enter][index];
        step_with(&mut game, &[press(key)], &[]);
        step_with(&mut game, &[release(key)], &[]);
        game.tap(KeyCode::Escape);
        let mut entities = game.game().players[index].shots.clone();
        assert_eq!(entities.len(), 5);
        let actor = cannon(&game, index);
        entities.push(actor);
        let pose = |world: &World, entity| {
            let transform = world.get::<Transform2D>(entity).unwrap();
            let sprite = world.get::<Sprite>(entity).unwrap();
            let clip = world.get::<SpriteAnimation>(entity).unwrap();
            (
                sprite.texture_handle,
                (
                    transform.position,
                    transform.scale,
                    sprite.tex_region,
                    clip.current_clip.clone(),
                    clip.current_frame,
                    clip.time_accumulator,
                ),
            )
        };
        let before = entities
            .iter()
            .map(|&id| pose(game.world(), id))
            .collect::<Vec<_>>();
        let launch_flavor = before[0].0;
        let other = cannon(&game, 1 - index);
        let partner = pose(game.world(), other);
        equip_from_pause(&mut game, index);
        for (entity, (old_texture, old_pose)) in entities.into_iter().zip(before) {
            let (new_texture, new_pose) = pose(game.world(), entity);
            assert_eq!(new_texture != old_texture, entity == actor);
            assert_eq!(new_pose, old_pose);
        }
        for shot in &game.game().players[index].shots {
            assert_eq!(game.world().get::<Spread>(*shot), Some(&Spread::Strawberry), "a live shot keeps what it left with");
        }
        assert_eq!(pose(game.world(), other), partner);
        let worn = game.game().wardrobe.as_ref().unwrap().equipped(index).spread;
        assert_ne!(worn, Spread::Strawberry);
        let next_flavor = game
            .game()
            .sheets
            .hero_shot(game.game().players[index].hero)
            .texture
            .id;
        assert_ne!(next_flavor, launch_flavor);
        game.tap(KeyCode::Escape);
        step_quietly(&mut game, 65, &[]);
        step_with(&mut game, &[press(key)], &[]);
        let next = &game.game().players[index].shots;
        assert_eq!(next.len(), 5);
        for &shot in next {
            assert_eq!(pose(game.world(), shot).0, next_flavor);
            assert_eq!(game.world().get::<Spread>(shot), Some(&worn));
        }
    }
}

#[test]
fn both_jars_keep_their_lids_through_a_hit_and_restart() {
    let mut game = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    for index in 0..2 {
        let entity = cannon(&game, index);
        let crumb = drop_on_cannon(&mut game, index, EnemyShotKind::Crumb);
        for _ in 0..10 {
            step_quietly(&mut game, 1, &[crumb]);
            if game.game().players[index].respawn_in.is_some() {
                break;
            }
        }
        let hurt = game.game().players[index]
            .hurt_entity
            .expect("detached hurt");
        let before = look_of(&game, hurt);
        choose_jar(&mut game, index);
        let current = look_of(&game, hurt);
        assert!(current.0 != before.0 && current.1 != before.1);
        assert_eq!(current.1, game.game().wardrobe.as_ref().unwrap().equipped(index).gear[index]);
        assert_eq!(
            look_of(&game, entity),
            current
        );
        step_quietly(&mut game, 30, &[]);
        assert!(game.world().get::<Sprite>(entity).unwrap().visible);
        assert_eq!(
            look_of(&game, entity),
            current
        );
        game.context(|game, ctx| game.restart_match(ctx));
        let fresh = cannon(&game, index);
        assert_eq!(
            look_of(&game, fresh),
            current
        );
    }
}

#[test]
fn matching_outfits_leave_both_cannons_and_their_shots_on_the_same_paths() {
    for mode in ChaosMode::ALL {
        let trace = |dress: bool| {
            let mut game = harness(GameMode::TwoPlayerCoop, mode);
            if dress {
                choose_jar(&mut game, 0);
                choose_jar(&mut game, 1);
            }
            // Enemy rolls depend on the frame count, including ticks spent at pause.
            game.context(|game, ctx| {
                game.frame_count = 0;
                game.restart_match(ctx);
            });
            let mut trace = Vec::new();
            for tick in 0..48 {
                let events = match tick {
                    0 => vec![
                        press(KeyCode::KeyD),
                        press(KeyCode::ArrowLeft),
                        press(KeyCode::Space),
                        press(KeyCode::Enter),
                    ],
                    22 => vec![
                        release(KeyCode::KeyD),
                        release(KeyCode::ArrowLeft),
                        press(KeyCode::KeyA),
                        press(KeyCode::ArrowRight),
                    ],
                    _ => vec![],
                };
                step_with(&mut game, &events, &[]);
                for (index, player) in game.game().players.iter().enumerate() {
                    let shots = player
                        .shots
                        .iter()
                        .map(|shot| position_of(&game, *shot))
                        .collect::<Vec<_>>();
                    trace.push((
                        player.x,
                        player.lives,
                        player.score,
                        player.shot_streak,
                        player.fire_cooldown,
                        game.game().muzzle(index),
                        shots,
                    ));
                }
            }
            trace
        };
        assert_eq!(trace(false), trace(true), "{mode:?}");
    }
}

#[test]
fn a_remote_seat_uses_defaults_and_restores_the_local_look_on_disconnect() {
    let mut game = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    let actor = cannon(&game, 1);
    let bare = look_of(&game, actor);
    choose_jar(&mut game, 1);
    let dressed = look_of(&game, actor);
    assert!(dressed.0 != bare.0 && dressed.1 != bare.1);
    game.tap(KeyCode::Escape);
    game.tap(KeyCode::ArrowDown);
    game.tap(KeyCode::Enter);
    assert!(game.game().wardrobe.as_ref().unwrap().is_open());
    game.step(
        FRAME,
        &[InputEvent::RemotePlayerUpdated {
            player: PlayerId::P2,
            action_mask: 0,
            move_x: 0.0,
            move_y: 0.0,
        }],
    );
    assert!(!game.game().wardrobe.as_ref().unwrap().is_open());
    assert!(game.game().pause.is_active());
    assert_eq!(look_of(&game, actor), bare);
    game.step(FRAME, &[InputEvent::RemotePlayerCleared(PlayerId::P2)]);
    assert_eq!(look_of(&game, actor), dressed);
}

#[test]
fn last_life_keeps_the_lid_on_the_held_pose_until_an_explicit_change() {
    let mut game = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    choose_jar(&mut game, 1);
    let actor = cannon(&game, 1);
    let dressed = game.world().get::<Sprite>(actor).unwrap().texture_handle;
    game.context(|game, _| game.players[1].lives = 1);
    let crumb = drop_on_cannon(&mut game, 1, EnemyShotKind::Crumb);
    step_quietly(&mut game, 40, &[crumb]);
    let hurt = game.game().players[1].hurt_entity.unwrap();
    let skin = |game: &GameHarness<SpaceInvadersGame>| {
        game.world().get::<Sprite>(hurt).unwrap().texture_handle
    };
    let worn = |game: &GameHarness<SpaceInvadersGame>| game.world().get::<WornSprites>(hurt).cloned().unwrap();
    let lid = worn(&game);
    assert!(lid == game.game().sheets.narrow_gear, "he is hurt in what he wore");
    assert_eq!(skin(&game), dressed);
    game.tap(KeyCode::Escape);
    dress_from_pause(&mut game, 1, &[["Look", "Grape"]]);
    assert_eq!((skin(&game), worn(&game)), (dressed, lid.clone()), "nothing was changed");
    game.tap(KeyCode::ArrowUp);
    dress_from_pause(&mut game, 1, &[["Lid", "None"]]);
    assert_eq!(skin(&game), dressed, "the same grape glass");
    assert!(worn(&game) != lid, "he took his lid off");
    assert_eq!(
        game.game().wardrobe.as_ref().unwrap().equipped(1).icon(1),
        "grape_narrow"
    );
    assert!(game.game().players[1].entity.is_none());
    assert_eq!(game.game().players[1].lives, 0);
    assert_eq!(machine_state(&game, hurt), HURT);
}

#[test]
fn gear_changes_leave_the_device_scores_and_win_achievements_intact() {
    use crate::achievements::{CLEAR_NORMAL, LAST_STAND, PERFECT_NORMAL, UFO_HUNTER};
    for last_stand in [false, true] {
        let mut game = harness_at_level(
            GameMode::TwoPlayerCoop,
            ChaosMode::Normal,
            crate::levels::LEVEL_STAY_PUFFT,
        );
        game.context(|game, ctx| {
            ctx.achievements.unlock(UFO_HUNTER);
            assert!(ctx.scores.submit("single", 1234));
            game.players[0].score = 70;
            game.players[1].score = 160;
            if last_stand {
                game.players[1].lives = 1;
            }
        });
        choose_jar(&mut game, 0);
        choose_jar(&mut game, 1);
        assert_eq!(game.achievements().unlocked_count(), 1);
        assert!(game.scores().top("coop").is_empty());
        clear_field(&mut game, |_| false);
        see_the_last_one_off(&mut game);
        assert_eq!(game.game().state, GameState::GameOver { won: true });
        assert_eq!(game.scores().best("single"), Some(1234));
        let scores = game
            .scores()
            .top("coop")
            .iter()
            .map(|entry| entry.score)
            .collect::<Vec<_>>();
        assert_eq!(scores, [160, 70]);
        assert!(game.achievements().is_unlocked(UFO_HUNTER));
        assert!(game.achievements().is_unlocked(CLEAR_NORMAL));
        assert_eq!(game.achievements().is_unlocked(PERFECT_NORMAL), !last_stand);
        assert_eq!(game.achievements().is_unlocked(LAST_STAND), last_stand);
    }
}

#[test]
fn joining_mid_edit_keeps_the_host_jar_and_its_shot_committed() {
    use KeyCode::{ArrowDown, Enter, Escape};
    let mut game = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    let wide = cannon(&game, 0);
    let committed = |run: &GameHarness<SpaceInvadersGame>| {
        let sheets = &run.game().sheets;
        (
            run.world().get::<Sprite>(wide).unwrap().texture_handle,
            sheets.wide.texture.id,
            sheets.wide_jet.texture.id,
            run.game()
                .wardrobe
                .as_ref()
                .unwrap()
                .equipped(0)
                .icon(0)
                .to_owned(),
        )
    };
    let before = committed(&game);
    for key in [Escape, ArrowDown, Enter] {
        game.tap(key);
    }
    game.choose_on_player_screen("Player 2 (P2)");
    game.choose_on_player_screen("Player 1 (P1)");
    game.choose_on_player_screen("Look");
    game.choose_on_player_screen("Grape");
    game.step(
        FRAME,
        &[InputEvent::RemotePlayerUpdated {
            player: PlayerId::P2,
            action_mask: 0,
            move_x: 0.,
            move_y: 0.,
        }],
    );
    assert!(game.game().pause.is_active());
    assert!(!game.game().wardrobe.as_ref().unwrap().is_open());
    assert_eq!(committed(&game), before);
    game.tap(Enter);
    assert!(game.game().wardrobe.as_ref().unwrap().is_open());
    game.choose_on_player_screen("Look");
    game.choose_on_player_screen("Close");
    assert!(!game.game().wardrobe.as_ref().unwrap().is_open());
    assert_eq!(committed(&game), before);
}

/// Each lid is seen under each topping, and an old single choice is one of the two.
#[test]
fn a_jar_wears_a_lid_and_a_topping_at_once() {
    let mut game = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    game.tap(KeyCode::Escape);
    dress_from_pause(&mut game, 0, &[["Lid", "Gingham"], ["Topping", "Crown"]]);
    let wardrobe = game.game().wardrobe.as_ref().unwrap();
    let both = wardrobe.equipped(0).gear[0].clone();
    assert_eq!(both.0.len(), 2);
    assert_eq!(wardrobe.equipped(0).icon(0), "strawberry_wide_crown", "the icon shows what is on top");
    assert_eq!(look_of(&game, cannon(&game, 0)).1, both);
    game.tap(KeyCode::ArrowUp);
    dress_from_pause(&mut game, 0, &[["Topping", "None"]]);
    let lid = game.game().wardrobe.as_ref().unwrap().equipped(0).gear[0].clone();
    assert_eq!(lid.0, both.0[..1], "the lid is under the topping, and stays");
}

#[test]
fn every_combination_shares_one_dyed_sheet_for_each_piece() {
    let mut game = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    game.context(|game, ctx| {
        let held = ctx.assets.texture_count();
        let wardrobe = crate::wardrobe::load(ctx, &game.sheets, engine_core::players::Roster::default());
        // Four gear pieces and the jelly, for four jars in two shapes.
        assert_eq!(ctx.assets.texture_count(), held + 5 * 4 * 2);
        drop(wardrobe);
    });
}

#[test]
fn every_listed_jar_has_gear_in_its_own_jelly() {
    let listing = crate::wardrobe::listing();
    assert_eq!(listing.looks.len(), 4);
    for look in &listing.looks {
        let spread = crate::art::Spread::ALL.into_iter().find(|spread| spread.id() == look.choice.id).unwrap();
        let jelly = spread.jelly().unwrap();
        let dyes = &look.bare.as_ref().unwrap().dyes;
        assert!(dyes.iter().map(|(_, dyed)| *dyed).eq(jelly), "{}", look.choice.id);
    }
}

#[test]
fn editing_keeps_the_pause_clock_and_frame_bookkeeping() {
    let mut game = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    for key in [KeyCode::Escape, KeyCode::ArrowDown, KeyCode::Enter] {
        game.tap(key);
    }
    assert!(game.game().wardrobe.as_ref().unwrap().is_open());
    let frame = game.game().frame_count;
    let before = position_of(&game, cannon(&game, 0));
    game.game_mut().music.triggered.push("previous");
    game.step(FRAME, &[]);
    assert_eq!(game.game().frame_count, frame.wrapping_add(1));
    assert!(game.game().music.triggered.is_empty());
    assert_eq!(position_of(&game, cannon(&game, 0)), before);
    game.context(|_, ctx| assert_eq!(ctx.time_scale, 0.));
}

#[test]
fn jelly_sprays_away_from_both_lids_without_changing_the_particle_budget() {
    let mut odd_total = ChaosTheme::for_mode(ChaosMode::Normal);
    odd_total.particle_count_mult = 1.5;
    for theme in ChaosMode::ALL
        .into_iter()
        .map(ChaosTheme::for_mode)
        .chain([odd_total])
    {
        let mut particles = ParticleManager::default();
        for (width, color) in [(23., crate::art::STRAWBERRY), (17., crate::art::GRAPE)] {
            particles.clear();
            crate::effects::player_hit_burst(&mut particles, Vec2::ZERO, width, color, &theme, 0);
            assert_eq!(
                particles.alive_count(),
                (70.0 * theme.particle_count_mult).round() as usize
            );
            assert!(particles.iter_alive().all(|drop| {
                drop.position.x.abs() > width + drop.scale_start
                    && drop.velocity.x * drop.position.x > 0.
                    && drop.color_start == color
            }));
        }
    }
}

fn marker_center(run: &GameHarness<SpaceInvadersGame>, seat: &str) -> Option<f32> {
    run.ui_commands().iter().find_map(|command| match command {
        DrawCommand::Text { data, .. } if data.text == seat => {
            Some(data.position.x + data.width * 0.5)
        }
        _ => None,
    })
}

#[test]
fn a_shorter_hurt_animation_keeps_both_numbers_through_respawn() {
    let mut run = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    let crumb = drop_on_cannon(&mut run, 1, EnemyShotKind::Crumb);
    let mut lost_visual = false;
    for _ in 0..40 {
        step_quietly(&mut run, 1, &[crumb]);
        assert!(marker_center(&run, "P1").is_some());
        assert!(marker_center(&run, "P2").is_some());
        if !lost_visual && run.game().players[1].respawn_in.is_some() {
            let hurt = run.game().players[1].hurt_entity.unwrap();
            run.context(|_, ctx| ctx.world.remove_entity(&hurt).unwrap());
            lost_visual = true;
        }
    }
    assert!(lost_visual);
    assert!(run.game().players[1].respawn_in.is_none());
    assert_eq!(run.game().players[1].lives, STARTING_LIVES - 1);
}

#[test]
fn the_player_number_belongs_to_the_held_hurt_and_leaves_with_it() {
    let mut run = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    let spawn = run.game().players[1].x;
    step_with(&mut run, &[press(KeyCode::ArrowRight)], &[]);
    step_quietly(&mut run, 12, &[]);
    step_with(&mut run, &[release(KeyCode::ArrowRight)], &[]);
    assert!(run.game().players[1].x > spawn + 20.);
    run.game_mut().players[1].lives = 1;
    let crumb = drop_on_cannon(&mut run, 1, EnemyShotKind::Crumb);
    step_quietly(&mut run, 10, &[crumb]);
    assert!(run.game().players[1].entity.is_none());
    let actor = run.game().players[1].hurt_entity.unwrap();
    let held = position_of(&run, actor);
    let expected = run.context(|_, ctx| ctx.game_ui_camera().world_to_screen(held));
    let actual = marker_center(&run, "P2").unwrap();
    assert!(
        (actual - expected.x).abs() <= 1.,
        "{actual} vs {}",
        expected.x
    );
    run.context(|_, ctx| ctx.world.remove_entity(&actor).unwrap());
    run.step(1. / 60., &[]);
    assert!(marker_center(&run, "P1").is_some());
    assert!(marker_center(&run, "P2").is_none());
}

/// The narrow jar has no such gear, so the wide one's is not left behind.
#[test]
fn half_a_pair_of_gear_is_given_back() {
    use crate::wardrobe::pair;
    let mut game = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    game.context(|game, ctx| {
        let bodies = [game.sheets.wide.clone(), game.sheets.narrow.clone()];
        let held = ctx.assets.texture_count();
        let mut unlike = bodies.clone();
        unlike[1].clips.clear();
        assert!(pair(ctx.assets, &unlike, "gold", Spread::Grape).is_none());
        assert_eq!(ctx.assets.texture_count(), held);
        assert!(pair(ctx.assets, &bodies, "gold", Spread::Grape).is_some());
        assert_eq!(ctx.assets.texture_count(), held + 2);
    });
}
