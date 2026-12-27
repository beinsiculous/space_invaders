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
    step_quietly(&mut harness, 1, &[]);
    let x = position_of(&harness, toast).x;
    let (place, side) = (OUTERMOST_COLUMN_X + 400.0, WIN_W / 2.0 - SAVED_SIDE_ROOM);
    assert!((x - (2.0 * side - place)).abs() < 12.0, "{x} is not as far back as he went past");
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

/// Save the slice at `row`, `column` with `player`'s jar, wearing `spread`.
fn save_with(harness: &mut GameHarness<SpaceInvadersGame>, player: usize, spread: Spread, row: usize, column: usize) {
    let target = slice(harness, row, column);
    let kind = harness.game().invaders.iter().find(|slice| slice.entity == target).expect("alive").kind;
    let before = harness.game().saved.len();
    let shot = spawn_test_shot(harness, player);
    harness.context(|_, ctx| ctx.world.add_component(&shot, spread).expect("a live shot"));
    step_quietly(harness, 1, &[]);
    aim_shot(harness, shot, Target::Invader(target), aim_for(kind));
    step_quietly(harness, 2, &[]);
    assert_eq!(harness.game().saved.len(), before + 1);
}

fn pairs(harness: &GameHarness<SpaceInvadersGame>) -> usize {
    harness.game().saved.iter().filter(|toast| toast.half.is_some_and(|half| half.pairing.is_some())).count()
}

/// Steps enough for the later toast of a pair to have changed.
const CHANGED: usize = (SAVED_CHANGE_SECONDS / FRAME) as usize + 2;

#[test]
fn two_neighbours_saved_together_slide_side_by_side_clap_dance_and_pop_as_one_sandwich() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Insiculous);
    save_with(&mut harness, 0, Spread::Strawberry, 3, 4);
    step_quietly(&mut harness, 10, &[]);
    save_with(&mut harness, 0, Spread::Strawberry, 2, 5);
    let points = Toasted::PlainWraith.spec().points;
    assert_eq!(harness.game().players[0].score, points * 4, "each pays again");
    assert_eq!(harness.game().notice.map(|(notice, _)| notice), Some(Notice::Sandwich(points * 2)));
    assert_eq!(harness.game().invaders.len(), 38);
    let toasts = [harness.game().saved[0].entity, harness.game().saved[1].entity];

    let left = CHANGED - 5;
    step_quietly(&mut harness, left, &[]);
    let gap = position_of(&harness, toasts[1]) - position_of(&harness, toasts[0]);
    assert!((gap - Vec2::X * SANDWICH_APART * 2.0).length() < 4.0, "side by side: {gap}");
    let middle = (position_of(&harness, toasts[0]) + position_of(&harness, toasts[1])) / 2.0;
    step_quietly(&mut harness, 5, &[]);

    assert_eq!(harness.game().saved.len(), 1);
    assert!(toasts.iter().all(|toast| !harness.world().entities().contains(toast)), "the two are one now");
    let sandwich = harness.game().saved[0].entity;
    assert_eq!(machine_state(&harness, sandwich), "join_strawberry_strawberry");
    assert!(position_of(&harness, sandwich).distance(middle) < 20.0, "it stands between them, a few steps of the march on");
    step_quietly(&mut harness, 55, &[]);
    assert_eq!(machine_state(&harness, sandwich), "sandwich_strawberry_strawberry");
    step_quietly(&mut harness, 120, &[]);
    assert!(harness.game().saved.is_empty() && !harness.world().entities().contains(&sandwich));
    assert_eq!(harness.game().players[0].score, points * 4, "paid once");
}

#[test]
fn a_co_op_sandwich_shows_both_spreads_in_the_sheets_order_and_pays_each_jar_for_its_own_toast() {
    let mut harness = harness(GameMode::TwoPlayerCoop, ChaosMode::Normal);
    // Grape is on the left here, and the sheets draw strawberry there: the two change sides.
    save_with(&mut harness, 1, Spread::Grape, 3, 4);
    save_with(&mut harness, 0, Spread::Strawberry, 3, 5);
    let points = Toasted::PlainWraith.spec().points;
    assert_eq!([harness.game().players[0].score, harness.game().players[1].score], [points * 2; 2]);
    let toasts = [harness.game().saved[0].entity, harness.game().saved[1].entity];
    for _ in 0..CHANGED {
        if harness.world().entities().contains(&toasts[0]) {
            let apart = position_of(&harness, toasts[0]).distance(position_of(&harness, toasts[1]));
            assert!(apart > 40.0, "they go round each other, not through: {apart} apart");
        }
        step_quietly(&mut harness, 1, &[]);
    }
    let sandwich = harness.game().saved[0].entity;
    assert_eq!(machine_state(&harness, sandwich), "join_strawberry_grape");
}

#[test]
fn every_pair_of_spreads_makes_its_sandwich_whichever_is_saved_first() {
    for (index, left) in Spread::ALL.into_iter().enumerate() {
        for right in Spread::ALL.into_iter().skip(index) {
            for (first, second) in [(left, right), (right, left)] {
                let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
                save_with(&mut harness, 0, first, 3, 4);
                save_with(&mut harness, 0, second, 3, 5);
                step_quietly(&mut harness, CHANGED, &[]);
                assert_eq!(harness.game().saved.len(), 1);
                assert_eq!(machine_state(&harness, harness.game().saved[0].entity), left.join_clip(right));
            }
        }
    }
}

#[test]
fn toasts_saved_too_late_too_far_apart_or_of_two_breads_stay_two_toasts_and_a_third_stays_single() {
    let normal = || harness(GameMode::SinglePlayer, ChaosMode::Normal);
    let mut late = normal();
    save_with(&mut late, 0, Spread::Strawberry, 3, 4);
    step_quietly(&mut late, (SANDWICH_SECONDS / FRAME) as usize, &[]);
    save_with(&mut late, 0, Spread::Strawberry, 3, 5);
    assert_eq!(pairs(&late), 0);

    let mut far = normal();
    save_with(&mut far, 0, Spread::Strawberry, 3, 4);
    save_with(&mut far, 0, Spread::Strawberry, 3, 6);
    assert_eq!(pairs(&far), 0);

    let mut mixed = harness_classic_mixed(GameMode::SinglePlayer, ChaosMode::Normal);
    save_with(&mut mixed, 0, Spread::Strawberry, 3, 4);
    save_with(&mut mixed, 0, Spread::Strawberry, 2, 4);
    assert_eq!(pairs(&mixed), 0);

    let mut three = normal();
    for column in [4, 5, 6] {
        save_with(&mut three, 0, Spread::Strawberry, 3, column);
    }
    assert_eq!(pairs(&three), 2);
    step_quietly(&mut three, CHANGED, &[]);
    assert_eq!(three.game().saved.len(), 2, "a sandwich and a toast");
    let points = Toasted::PlainWraith.spec().points;
    assert_eq!(three.game().players[0].score, points * 5);
}

#[test]
fn a_sandwich_that_ends_a_level_is_seen_through_and_the_next_level_has_its_own_bread_ready() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
    clear_field(&mut harness, |invader| invader.row == 3 && (4..=5).contains(&invader.column));
    save_with(&mut harness, 0, Spread::Strawberry, 3, 4);
    save_with(&mut harness, 0, Spread::Strawberry, 3, 5);
    step_quietly(&mut harness, CHANGED + 60, &[]);
    let sandwich = harness.game().saved[0].entity;
    assert_eq!(machine_state(&harness, sandwich), "sandwich_strawberry_strawberry");
    let danced = position_of(&harness, sandwich).y;
    step_quietly(&mut harness, 60, &[]);
    assert_eq!(harness.game().state, GameState::Playing);
    assert!(harness.game().saved.is_empty() || position_of(&harness, sandwich).y > danced + 40.0, "and seen to go");

    see_the_last_one_off(&mut harness);
    assert!(matches!(harness.game().state, GameState::LevelCard { .. }));
    assert!(harness.game().saved.is_empty());
    let bread = |harness: &GameHarness<SpaceInvadersGame>| harness.game().sheets.sandwich.as_ref().map(|(bread, _)| *bread);
    assert_eq!(bread(&harness), Some(Toasted::RyeIP));
    harness.context(|game, ctx| game.start_level_immediately(ctx, crate::levels::LEVEL_STAY_PUFFT));
    assert_eq!(bread(&harness), None);
    harness.context(|game, ctx| game.start_level_immediately(ctx, crate::levels::LEVEL_WHITE_BREAD));
    assert_eq!(bread(&harness), Some(Toasted::PlainWraith));
}

#[test]
fn a_pair_turns_back_at_the_side_as_one() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
    save_with(&mut harness, 0, Spread::Strawberry, 3, 4);
    save_with(&mut harness, 0, Spread::Strawberry, 3, 5);
    let toasts = [harness.game().saved[0].entity, harness.game().saved[1].entity];
    for step in 0..CHANGED + 20 {
        harness.context(|game, _| game.formation_offset.x = 500.0);
        step_quietly(&mut harness, 1, &[]);
        let here: Vec<f32> = harness.game().saved.iter().map(|toast| position_of(&harness, toast.entity).x).collect();
        assert!(here.iter().all(|x| *x <= WIN_W / 2.0 - SAVED_SIDE_ROOM + 1.0), "step {step}: {here:?}");
        if harness.world().entities().contains(&toasts[0]) {
            assert!((here[1] - here[0]).abs() > 50.0, "step {step}: {here:?}");
        }
    }
}

#[test]
fn two_sandwiches_carried_past_the_side_are_still_two_to_look_at() {
    let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Insiculous);
    for column in [6, 7, 8, 9] {
        save_with(&mut harness, 0, Spread::Strawberry, 3, column);
    }
    step_quietly(&mut harness, CHANGED, &[]);
    harness.context(|game, _| game.formation_offset.x = 330.0);
    step_quietly(&mut harness, 2, &[]);
    assert_eq!(harness.game().saved.len(), 2);
    let [one, other] = [0, 1].map(|index| position_of(&harness, harness.game().saved[index].entity).x);
    assert!((one - other).abs() > 90.0, "{one} and {other}");
}

#[test]
fn the_time_between_two_saves_is_the_time_between_them_whatever_the_frames() {
    // 24 even frames are 0.4 s; the length of the one the second hit lands on decides.
    for (last_frame, makes_one) in [(0.08, true), (0.12, false)] {
        let mut harness = harness(GameMode::SinglePlayer, ChaosMode::Normal);
        save_with(&mut harness, 0, Spread::Strawberry, 3, 4);
        let saved_for = harness.game().saved[0].age;
        let target = slice(&harness, 3, 5);
        let shot = spawn_test_shot(&mut harness, 0);
        step_quietly(&mut harness, 24 - (saved_for / FRAME).round() as usize, &[]);
        assert!((harness.game().saved[0].age - 0.4).abs() < 0.001);
        aim_shot(&mut harness, shot, Target::Invader(target), aim_for(Toasted::PlainWraith));
        harness.step(last_frame, &[]);
        assert_eq!(harness.game().saved.len(), 2, "the hit lands on the long frame");
        assert_eq!(pairs(&harness) == 2, makes_one, "0.4 s and {last_frame} s");
    }
}
