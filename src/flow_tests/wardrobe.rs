//! Equip on the paused actor, then exercise the existing match lifecycle.
use super::*;
use engine_core::test_support::{GameHarness, InputEvent};

fn equip_from_pause(harness: &mut GameHarness<SpaceInvadersGame>, index: usize) {
    use KeyCode::{ArrowDown, ArrowRight, ArrowUp, Enter};
    harness.tap(ArrowDown);
    harness.tap(Enter);
    assert!(harness.game().wardrobe.as_ref().unwrap().is_open());
    if index == 1 {
        harness.tap(ArrowRight);
    }
    for key in [
        ArrowDown, ArrowRight, ArrowDown, ArrowRight, ArrowUp, ArrowUp, ArrowUp, ArrowUp, Enter,
    ] {
        harness.tap(key);
    }
    if harness.game().wardrobe.as_ref().unwrap().is_open() {
        harness.tap(Enter);
    }
    let wardrobe = harness.game().wardrobe.as_ref().unwrap();
    assert!(!wardrobe.is_open());
    assert_eq!(
        wardrobe.equipped(index).icon(index),
        ["grape_wide_gold", "grape_narrow_gold"][index]
    );
    assert!(harness.game().pause.is_active());
}

/// The jar he is drawn as and what is on his mouth.
fn look_of(game: &GameHarness<SpaceInvadersGame>, entity: EntityId) -> (u32, WornSprite) {
    let world = game.world();
    (world.get::<Sprite>(entity).unwrap().texture_handle, *world.get::<WornSprite>(entity).expect("a jar always wears something"))
}

fn choose_jar(harness: &mut GameHarness<SpaceInvadersGame>, index: usize) {
    harness.tap(KeyCode::Escape);
    equip_from_pause(harness, index);
    harness.tap(KeyCode::Escape);
}

#[test]
fn a_fresh_title_can_dress_the_second_jar_before_coop_is_selected() {
    use crate::menu::{title_index, TitleItem};
    use KeyCode::{ArrowDown, ArrowRight, ArrowUp, Enter};
    let mut game = title_harness();
    let players = title_index(TitleItem::Players);
    for _ in 0..players {
        game.tap(ArrowDown);
    }
    game.tap(Enter);
    assert!(game.game().wardrobe.as_ref().unwrap().is_open());
    for key in [
        ArrowRight, ArrowDown, ArrowDown, ArrowDown, ArrowRight, ArrowDown, ArrowRight, ArrowDown,
        ArrowDown, ArrowDown, ArrowDown, Enter,
    ] {
        game.tap(key);
    }
    if game.game().wardrobe.as_ref().unwrap().is_open() {
        game.tap(Enter);
    }
    assert!(!game.game().wardrobe.as_ref().unwrap().is_open());
    assert_eq!(
        game.game().state,
        GameState::TitleScreen { selection: players }
    );
    for _ in title_index(TitleItem::TwoPlayerCoop)..players {
        game.tap(ArrowUp);
    }
    assert_eq!(
        game.game().state,
        GameState::TitleScreen {
            selection: title_index(TitleItem::TwoPlayerCoop)
        }
    );
    game.tap(Enter);
    assert_eq!(game.game().mode, GameMode::TwoPlayerCoop);
    game.tap(Enter);
    assert!(matches!(game.game().state, GameState::LevelCard { .. }));
    game.tap(Enter);
    assert_eq!(game.game().state, GameState::Playing);
    let jars = &game.game().sheets;
    assert_eq!(game.game().players.len(), 2);
    assert_eq!(jars.wide.path, "sprites/ai_strawberry_wide_3d.png");
    assert_eq!(jars.narrow.path, "sprites/ai_grape_narrow_3d.png");
    let actual = game.world().get::<Sprite>(cannon(&game, 1)).unwrap();
    assert_eq!(actual.texture_handle, jars.narrow.texture.id);
    let worn = |index| game.world().get::<WornSprite>(cannon(&game, index)).cloned();
    assert_eq!((worn(0), worn(1)), (jars.wide_gear, jars.narrow_gear));
    let wardrobe = game.game().wardrobe.as_ref().unwrap();
    for (index, icon) in ["strawberry_wide", "grape_narrow_gold"].into_iter().enumerate() {
        assert_eq!(wardrobe.equipped(index).icon(index), icon);
        assert_eq!(worn(index), Some(wardrobe.equipped(index).gear[index]));
    }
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
    let worn = |game: &GameHarness<SpaceInvadersGame>| game.world().get::<WornSprite>(hurt).cloned();
    let lid = worn(&game);
    assert!(lid.is_some() && lid == game.game().sheets.narrow_gear, "he is hurt in what he wore");
    assert_eq!(skin(&game), dressed);
    game.tap(KeyCode::Escape);
    game.tap(KeyCode::ArrowDown);
    for apply in [false, true] {
        use KeyCode::{ArrowDown, ArrowRight, ArrowUp, Enter, Escape};
        for key in [
            Enter, ArrowRight, ArrowDown, ArrowDown, ArrowRight, ArrowRight, ArrowRight, ArrowRight,
        ] {
            game.tap(key);
        }
        if apply {
            for key in [ArrowUp, ArrowUp, ArrowUp, ArrowUp, Enter, Enter] {
                game.tap(key);
            }
        } else {
            game.tap(Escape);
            assert_eq!((skin(&game), worn(&game)), (dressed, lid));
        }
        assert!(game.game().pause.is_active());
    }
    assert_eq!(skin(&game), dressed, "the same grape glass");
    assert!(worn(&game).is_some() && worn(&game) != lid, "he took his lid off");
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
    use KeyCode::{ArrowDown, ArrowRight, Enter, Escape};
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
    for key in [Escape, ArrowDown, Enter, ArrowDown, ArrowRight] {
        game.tap(key);
    }
    let showing = |run: &GameHarness<SpaceInvadersGame>, text: &str| {
        run.ui_commands()
            .iter()
            .any(|draw| matches!(draw, DrawCommand::Text { data, .. } if data.text.contains(text)))
    };
    assert!(showing(&game, "Grape"));
    assert!(showing(&game, "Seat"));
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
    assert!(showing(&game, "Strawberry"));
    assert!(!showing(&game, "Seat"));
    game.tap(ArrowRight);
    assert!(showing(&game, "Grape"));
    game.tap(Escape);
    assert_eq!(committed(&game), before);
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
