//! What a spread does to a Toasted: the happy toast it leaves, whose spread he wears, how he
//! goes, and the wait that lets the last one be seen.

use engine_core::prelude::*;
use engine_core::test_support::GameHarness;

use crate::art::*;
use crate::constants::*;
use crate::gameplay::pop_height;
use crate::test_support::*;
use crate::types::*;

/// Save the slice at row 3, column 4 with player 1's jar; give back its last place.
fn save_one(harness: &mut GameHarness<SpaceInvadersGame>) -> Vec2 {
    let target = slice(harness, 3, 4);
    let kind = harness.game().invaders.iter().find(|slice| slice.entity == target).expect("alive").kind;
    shoot_into(harness, 0, Target::Invader(target), aim_for(kind));
    let place = position_of(harness, target);
    step_quietly(harness, 1, &[]);
    assert_eq!(harness.game().saved.len(), 1);
    place
}

#[test]
fn a_saved_toast_changes_then_dances_in_his_place_then_pops_up_and_fades() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Insiculous);
    save_one(&mut harness);
    let toast = harness.game().saved[0].entity;
    let world = harness.world();
    assert!(world.get::<Collider>(toast).is_none() && world.get::<RigidBody>(toast).is_none(), "nothing hits him");
    assert_eq!(world.get::<Sprite>(toast).expect("a sprite").color, Vec4::ONE, "the burnt shade is gone");
    assert_eq!(machine_state(&harness, toast), "saved_strawberry");
    let neighbour = slice(&harness, 3, 5);
    let gap = position_of(&harness, neighbour) - position_of(&harness, toast);

    step_quietly(&mut harness, 60, &[]);
    assert_eq!(machine_state(&harness, toast), "happy_strawberry");
    let moved = position_of(&harness, neighbour) - position_of(&harness, toast);
    // The neighbour's body follows its target by a frame of the march.
    assert!((moved - gap).length() < 10.0, "he keeps his place in the march: {gap} became {moved}");

    let before = position_of(&harness, toast).y;
    step_quietly(&mut harness, 60, &[]);
    assert!(position_of(&harness, toast).y > before + 50.0, "up he pops");
    let mut faded = false;
    for _ in 0..60 {
        step_quietly(&mut harness, 1, &[]);
        if harness.game().saved.is_empty() {
            break;
        }
        assert!(position_of(&harness, toast).y < WIN_H / 2.0 - crate::hud::HUD_BAND_HEIGHT, "gone once his middle reaches the band");
        faded |= harness.world().get::<Sprite>(toast).expect("a sprite").color.w < 1.0;
    }
    assert!(faded && harness.game().saved.is_empty());
    assert!(!harness.world().entities().contains(&toast), "and he is gone");
}

#[test]
fn a_toast_wears_the_spread_that_hit_him_not_the_one_the_jar_has_changed_to() {
    for spread in Spread::ALL {
        let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
        let target = slice(&harness, 3, 4);
        let shot = spawn_test_shot(&mut harness, 0);
        assert_eq!(harness.world().get::<Spread>(shot), Some(&Spread::Strawberry), "it leaves with the jar's own");
        harness.context(|_, ctx| ctx.world.add_component(&shot, spread).expect("a live shot"));
        step_quietly(&mut harness, 1, &[]);
        aim_shot(&mut harness, shot, Target::Invader(target), aim_for(Toasted::PlainWraith));
        step_quietly(&mut harness, 3, &[]);
        let toast = harness.game().saved[0].entity;
        assert_eq!(machine_state(&harness, toast), spread.saved_clip());
    }
}

#[test]
fn the_last_toast_is_seen_dancing_before_the_next_level_and_nothing_can_spoil_it() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
    clear_field(&mut harness, |invader| invader.row == 3 && invader.column == 4);
    harness.context(|game, ctx| game.spawn_enemy_shot(ctx.world, EnemyShotKind::Crumb, Vec2::ZERO, CRUMB_SPEED));
    save_one(&mut harness);
    assert_eq!(harness.game().state, GameState::Playing);
    assert!(harness.game().enemy_shots.is_empty() && harness.game().wave_over_in.is_some());
    assert_eq!(harness.game().players[0].lives, STARTING_LIVES);

    step_with(&mut harness, &[press(KeyCode::Space)], &[]);
    for _ in 0..60 {
        harness.step(FRAME, &[]);
        let game = harness.game();
        assert!(game.players[0].shots.is_empty() && game.enemy_shots.is_empty() && game.flyer.is_none());
    }
    let toast = harness.game().saved[0].entity;
    assert_eq!(machine_state(&harness, toast), "happy_strawberry");
    let danced = position_of(&harness, toast).y;
    step_quietly(&mut harness, 60, &[]);
    assert_eq!(harness.game().state, GameState::Playing);
    assert!(position_of(&harness, toast).y > danced + 50.0, "and seen to go");
    see_the_last_one_off(&mut harness);
    assert!(matches!(harness.game().state, GameState::LevelCard { .. }));
    assert_eq!(harness.game().current_level, crate::levels::LEVEL_RYE);
    assert!(harness.game().saved.is_empty() && harness.game().wave_over_in.is_none());
}

#[test]
fn a_toast_saved_as_the_fleet_drops_keeps_his_row_and_one_carried_past_the_side_stays_in_sight() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
    // One step short of the right bound, so the fleet bounces and drops on the frame he is hit.
    let target = slice(&harness, 3, 9);
    let neighbour = slice(&harness, 3, 8);
    let shot = spawn_test_shot(&mut harness, 0);
    step_quietly(&mut harness, 1, &[]);
    harness.context(|game, _| game.formation_offset.x = MARCH_BOUND_X - OUTERMOST_COLUMN_X - 0.7);
    step_quietly(&mut harness, 1, &[]);
    aim_shot(&mut harness, shot, Target::Invader(target), aim_for(Toasted::PlainWraith));
    step_quietly(&mut harness, 1, &[]);
    assert_eq!(harness.game().formation_offset.y, -DESCEND_STEP, "the drop");
    assert_eq!(harness.game().saved.len(), 1, "on the frame of the hit");
    step_quietly(&mut harness, 3, &[]);
    let toast = harness.game().saved[0].entity;
    let apart = position_of(&harness, toast).y - position_of(&harness, neighbour).y;
    assert!(apart.abs() < 0.01, "{apart} px out of his row");

    harness.context(|game, _| game.formation_offset.x = 400.0);
    clear_field(&mut harness, |invader| invader.column == 0);
    step_quietly(&mut harness, 1, &[]);
    assert_eq!(position_of(&harness, toast).x, WIN_W / 2.0 - SAVED_SIDE_ROOM);
}

#[test]
fn a_win_is_on_the_scoreboard_before_the_dance_so_quitting_keeps_it_and_waiting_adds_no_second() {
    for quit in [false, true] {
        let mut harness = harness_at_level(GameMode::SinglePlayer, ChaosMode::Normal, crate::levels::LEVEL_STAY_PUFFT);
        harness.game_mut().invaders[0].hits_left = 1;
        let boss = harness.game().invaders[0].entity;
        shoot_into(&mut harness, 0, Target::Invader(boss), STAY_PUFFT.cell.x / 2.0);
        step_quietly(&mut harness, 2, &[]);
        assert!(harness.game().wave_over_in.is_some());
        if quit {
            harness.context(|game, ctx| game.reset_to_title(ctx.world));
        } else {
            see_the_last_one_off(&mut harness);
        }
        let won = u64::from(Toasted::StayPufft.spec().points);
        let scores: Vec<u64> = harness.scores().top("single").iter().map(|entry| entry.score).collect();
        assert_eq!(scores, [won], "quit {quit}");
    }
}

#[test]
fn stay_pufft_dances_where_he_fell_and_pops_up_behind_the_win() {
    let mut harness = harness_at_level(GameMode::SinglePlayer, ChaosMode::Normal, crate::levels::LEVEL_STAY_PUFFT);
    harness.game_mut().invaders[0].hits_left = 1;
    let boss = harness.game().invaders[0].entity;
    shoot_into(&mut harness, 0, Target::Invader(boss), STAY_PUFFT.cell.x / 2.0);
    step_quietly(&mut harness, 2, &[]);
    let toast = harness.game().saved[0].entity;
    let place = position_of(&harness, toast);
    step_quietly(&mut harness, 60, &[]);
    assert_eq!(position_of(&harness, toast), place);
    see_the_last_one_off(&mut harness);
    assert_eq!(harness.game().state, GameState::GameOver { won: true });
    step_quietly(&mut harness, 60, &[]);
    assert!(harness.game().saved.is_empty(), "he is not left hanging behind the panel");
}

#[test]
fn a_toast_stays_put_until_he_has_danced() {
    assert_eq!(pop_height(0.0), 0.0);
    assert_eq!(pop_height(SAVED_STAYS_SECONDS), 0.0);
    let farthest = WIN_H / 2.0 - INVASION_Y;
    assert!(pop_height(SAVED_STAYS_SECONDS + 1.0) > farthest, "gone from anywhere within a second");
}
