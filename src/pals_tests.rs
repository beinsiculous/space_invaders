//! The butter pals: when they come, what the stick gives a bunker back, what the knife's swipe does
//! and how long he rests, and that nothing touches them.

use engine_core::prelude::*;
use engine_core::test_support::GameHarness;

use crate::art::*;
use crate::constants::*;
use crate::gameplay::{leap_share, leap_to};
use crate::levels::LEVEL_RYE;
use crate::test_support::*;
use crate::types::*;

type Harness = GameHarness<SpaceInvadersGame>;

fn normal() -> Harness {
    harness(GameMode::SinglePlayer, ChaosMode::Normal)
}

/// Shoot `count` blocks out of `bunker`, from the bottom row up.
fn melt(harness: &mut Harness, bunker: usize, count: usize) {
    for _ in 0..count {
        let block = harness.game().bunker_blocks.iter().copied()
            .filter(|block| block.bunker == bunker).max_by_key(|block| block.row);
        let Some(block) = block else { return };
        harness.context(|game, ctx| game.damage_bunker(ctx, block));
    }
}

fn blocks(harness: &Harness, bunker: usize) -> usize {
    harness.game().bunker_blocks.iter().filter(|block| block.bunker == bunker).count()
}

fn knife(harness: &Harness) -> &Butterknife {
    &harness.game().pals.as_ref().expect("the pals").knife
}

fn stick(harness: &Harness) -> Option<&ButterStick> {
    harness.game().pals.as_ref().expect("the pals").stick.as_ref()
}

/// The pals on the field with the knife at his post, over a fleet cut to `keep` and dropped so
/// that the feet of its row 3 are `above` the bunkers' tops.
fn guarded(harness: &mut Harness, above: f32, keep: impl Fn(&Invader) -> bool) {
    clear_field(harness, keep);
    let feet = harness.game().invaders.iter()
        .map(|invader| crate::spawning::invader_home_for_kind(invader.kind, invader.row, invader.column).y - half_size(invader.kind.spec().sheet).y)
        .fold(f32::MAX, f32::min);
    harness.context(|game, ctx| {
        game.call_pals(ctx.world, 0);
        game.formation_offset = Vec2::new(0.0, BUNKER_TOP_Y + above - feet);
    });
    step_quietly(harness, 1, &[]);
    harness.context(|game, _| game.pals.as_mut().expect("called").knife.x = KNIFE_POST_X);
}

/// Step until the knife has struck, holding the fleet where it is.
fn until_he_strikes(harness: &mut Harness) {
    let offset = harness.game().formation_offset;
    for _ in 0..240 {
        harness.context(|game, _| game.formation_offset = offset);
        step_quietly(harness, 1, &[]);
        // Winning the level with it ends the swipe in a cheer.
        if harness.game().wave_over_in.is_some() || knife(harness).swipe.is_some_and(|swipe| swipe.age >= SWIPE_STRIKES_AT) {
            return;
        }
    }
    panic!("he never struck");
}

#[test]
fn they_come_once_a_level_when_a_bunker_is_badly_melted_the_stick_from_its_side() {
    let mut harness = normal();
    melt(&mut harness, 3, BUNKER_STATE_DAMAGE[1] as usize - 1);
    step_quietly(&mut harness, 2, &[]);
    assert!(harness.game().pals.is_none(), "not for a dent");
    melt(&mut harness, 3, 1);
    step_quietly(&mut harness, 1, &[]);
    assert_eq!(harness.game().notice.map(|(notice, _)| notice), Some(Notice::ButterPals));
    let come = stick(&harness).expect("the stick");
    assert!(come.bunker == 3 && come.x > WIN_W / 2.0 - 1.0 && knife(&harness).x < 1.0 - WIN_W / 2.0);
    for entity in harness.game().pals.as_ref().expect("both").entities() {
        assert!(harness.world().get::<Collider>(entity).is_none() && harness.world().get::<RigidBody>(entity).is_none());
        assert_eq!(machine_state(&harness, entity), WALK);
    }

    step_quietly(&mut harness, 900, &[]);
    assert!(stick(&harness).is_none(), "he has gone home");
    melt(&mut harness, 0, 6);
    step_quietly(&mut harness, 5, &[]);
    assert!(stick(&harness).is_none(), "and does not come twice");

    harness.context(|game, ctx| game.advance_to_next_level(ctx));
    assert!(harness.game().pals.is_none() && harness.game().melting_bunker.is_none());
    assert_eq!(harness.game().current_level, LEVEL_RYE);
}

#[test]
fn the_stick_gives_a_bunker_back_a_state_a_round_until_it_is_whole_and_walks_off() {
    for bunker in 0..BUNKER_COUNT {
        let mut harness = normal();
        melt(&mut harness, bunker, 6);
        assert_eq!(harness.game().bunkers[bunker].state, BunkerState::Melted);
        step_quietly(&mut harness, 1, &[]);
        let entity = stick(&harness).expect("the stick").entity;
        let mut seen = vec![BunkerState::Melted];
        for _ in 0..900 {
            step_quietly(&mut harness, 1, &[]);
            let state = harness.game().bunkers[bunker].state;
            if seen.last() != Some(&state) {
                assert!(matches!(stick(&harness).expect("working").task, StickTask::Patching { .. } | StickTask::Leaving));
                seen.push(state);
            }
            if stick(&harness).is_none() {
                break;
            }
        }
        assert_eq!(seen, [BunkerState::Melted, BunkerState::Critical, BunkerState::Damaged, BunkerState::Intact]);
        assert_eq!(blocks(&harness, bunker), 10, "every block stands again");
        assert_eq!(harness.game().bunkers[bunker].damage, 0);
        for block in harness.game().bunker_blocks.iter().filter(|block| block.bunker == bunker) {
            let region = crate::spawning::block_tex_region(&harness.game().sheets.butter_bunker, BunkerState::Intact, block.row, block.column);
            assert_eq!(harness.world().get::<Sprite>(block.entity).expect("a sprite").tex_region, region);
        }
        assert!(stick(&harness).is_none() && !harness.world().entities().contains(&entity));
    }
}

#[test]
fn a_patched_block_stops_a_shot_like_the_first_one_did() {
    let mut harness = normal();
    melt(&mut harness, 1, 6);
    step_quietly(&mut harness, 700, &[]);
    assert_eq!(blocks(&harness, 1), 10);
    harness.context(|game, ctx| game.spawn_enemy_shot(
        ctx.world, EnemyShotKind::Crumb, Vec2::new(BUNKER_XS[1] + 8.0, BUNKER_TOP_Y + 40.0), CRUMB_SPEED));
    let crumb = harness.game().enemy_shots.last().expect("a crumb").entity;
    step_quietly(&mut harness, 60, &[crumb]);
    assert_eq!(blocks(&harness, 1), 9);
    assert!(harness.game().enemy_shots.is_empty());
}

#[test]
fn the_stick_goes_after_three_rounds_even_from_a_bunker_that_is_eaten_as_fast() {
    let mut harness = normal();
    melt(&mut harness, 0, 6);
    for _ in 0..700 {
        step_quietly(&mut harness, 1, &[]);
        if harness.game().bunkers[0].state == BunkerState::Critical {
            melt(&mut harness, 0, 2);
        }
    }
    assert!(stick(&harness).is_none());
}

#[test]
fn the_knife_saves_a_toasted_down_by_the_bunkers_in_butter_for_nobodys_score_then_rests() {
    let mut harness = normal();
    guarded(&mut harness, 10.0, |invader| invader.row == 3 && (4..=5).contains(&invader.column));
    let streak = harness.game().players[0].shot_streak;
    until_he_strikes(&mut harness);
    assert_eq!(harness.game().invaders.len(), 1);
    let toast = harness.game().saved[0].entity;
    assert_eq!(machine_state(&harness, toast), "saved_butter");
    let player = &harness.game().players[0];
    assert_eq!((player.score, player.shot_streak), (0, streak));

    let offset = harness.game().formation_offset;
    let mut waited = 0.0;
    while harness.game().invaders.len() == 1 {
        harness.context(|game, _| game.formation_offset = offset);
        step_quietly(&mut harness, 1, &[]);
        waited += FRAME;
        assert!(waited < KNIFE_REST_SECONDS + 2.0, "he goes for the other after his rest");
    }
    // From strike to strike: the end of one swipe, the rest and the start of the next.
    assert!(waited > KNIFE_REST_SECONDS + SWIPE_SECONDS - 0.1, "he rested {waited} s");
}

#[test]
fn his_tip_is_in_the_toasted_at_every_height_he_goes_for() {
    let half = half_size(&PLAIN_WRAITH).y;
    let highest = BUNKER_TOP_Y + KNIFE_WATCH_HEIGHT;
    let mut feet = INVASION_Y;
    while feet < highest {
        let tip = PALS_CELL_Y + SWIPE_TIP_Y + leap_to(feet + half, half);
        assert!(tip > feet && tip < feet + half * 2.0, "feet at {feet}, tip at {tip}");
        feet += 1.0;
    }

    // And in play, on one that has come down past the bunkers.
    let mut harness = normal();
    guarded(&mut harness, INVASION_Y + 8.0 - BUNKER_TOP_Y, |invader| invader.row == 3 && (4..=5).contains(&invader.column));
    let y = crate::spawning::invader_home_for_kind(Toasted::PlainWraith, 3, 4).y + harness.game().formation_offset.y;
    until_he_strikes(&mut harness);
    let cell_y = position_of(&harness, knife(&harness).entity).y - BUTTERKNIFE.position_for_cell(Vec2::ZERO).y;
    assert!((cell_y + SWIPE_TIP_Y - y).abs() < half, "tip at {}, Toasted at {y}", cell_y + SWIPE_TIP_Y);
}

#[test]
fn the_stick_goes_to_the_bunker_that_melted_first() {
    let mut harness = normal();
    melt(&mut harness, 0, 3);
    melt(&mut harness, 3, 3);
    melt(&mut harness, 0, 1);
    melt(&mut harness, 3, 1);
    step_quietly(&mut harness, 1, &[]);
    assert_eq!(stick(&harness).expect("the stick").bunker, 0);
}

#[test]
fn nobody_is_called_once_the_last_toasted_is_saved() {
    let mut harness = normal();
    melt(&mut harness, 0, 3);
    harness.context(|game, _| game.invaders.clear());
    melt(&mut harness, 0, 1);
    assert!(harness.game().pals.is_none() && harness.game().notice.is_none());
}

#[test]
fn a_crumb_that_ends_the_match_stops_them_on_that_frame() {
    let mut harness = normal();
    melt(&mut harness, 0, 4);
    step_quietly(&mut harness, 30, &[]);
    harness.game_mut().players[0].lives = 1;
    let crumb = drop_on_cannon(&mut harness, 0, EnemyShotKind::Crumb);
    let entities: Vec<EntityId> = harness.game().pals.as_ref().expect("both").entities().collect();
    for _ in 0..60 {
        step_quietly(&mut harness, 1, &[crumb]);
        if harness.game().state != GameState::Playing {
            break;
        }
    }
    assert_eq!(harness.game().state, GameState::GameOver { won: false });
    step_quietly(&mut harness, 3, &[]);
    for entity in entities {
        assert_eq!(machine_state(&harness, entity), IDLE);
    }
}

#[test]
fn the_knife_leaves_high_toasted_alone_and_waits_at_his_post() {
    let mut harness = normal();
    guarded(&mut harness, KNIFE_WATCH_HEIGHT + 12.0, |invader| invader.row == 3 && invader.column == 9);
    let offset = harness.game().formation_offset;
    for _ in 0..120 {
        harness.context(|game, _| game.formation_offset = offset);
        step_quietly(&mut harness, 1, &[]);
    }
    assert!(knife(&harness).swipe.is_none() && knife(&harness).x == KNIFE_POST_X);
    assert_eq!(machine_state(&harness, knife(&harness).entity), IDLE);
}

#[test]
fn the_blade_meets_even_a_fast_toasted_either_way() {
    for side in [-1.0, 1.0] {
        let mut harness = normal();
        guarded(&mut harness, 10.0, |invader| invader.row == 3 && invader.column == 4);
        let target = harness.game().invaders[0].entity;
        let mut met = false;
        for step in 0..60 {
            harness.context(|game, _| {
                game.march_dir = side;
                game.formation_offset.x = 26.0 + side * (step as f32 * 6.0 - 60.0);
            });
            let last = harness.world().get::<Transform2D>(target).map(|transform| transform.position);
            step_quietly(&mut harness, 1, &[]);
            if harness.game().invaders.is_empty() {
                let knife = knife(&harness);
                let tip = position_of(&harness, knife.entity);
                assert!((tip.x - last.expect("alive").x).abs() < 40.0, "{side}: {tip} {last:?}");
                met = true;
                break;
            }
        }
        assert!(met, "{side}");
    }
    assert_eq!(leap_share(0.0), 0.0);
    assert!((leap_share(SWIPE_STRIKES_AT) - 1.0).abs() < 0.01 && leap_share(SWIPE_SECONDS).abs() < 0.01);
}

#[test]
fn a_swipe_is_one_hit_so_a_sour_doom_takes_two() {
    let mut harness = harness_at_level(GameMode::SinglePlayer, ChaosMode::Normal, crate::levels::LEVEL_SOURDOUGH);
    guarded(&mut harness, 10.0, |invader| invader.row == 3 && invader.column == 4);
    until_he_strikes(&mut harness);
    assert_eq!(harness.game().invaders.len(), 1);
    assert_eq!(harness.game().invaders[0].hits_left, 1);
    assert_eq!(machine_state(&harness, harness.game().invaders[0].entity), HURT);
}

#[test]
fn a_sandwich_half_made_by_the_knife_pays_only_the_player() {
    let mut harness = normal();
    guarded(&mut harness, 10.0, |invader| invader.row == 3 && (4..=6).contains(&invader.column));
    until_he_strikes(&mut harness);
    let struck = harness.game().saved[0].place;
    let next = harness.game().invaders.iter()
        .min_by(|one, other| {
            let gap = |invader: &&Invader| (column_cell_x(invader.column) - struck.x).abs();
            gap(one).total_cmp(&gap(other))
        }).expect("a neighbour").entity;
    shoot_into(&mut harness, 0, Target::Invader(next), aim_for(Toasted::PlainWraith));
    step_quietly(&mut harness, 1, &[]);
    let points = Toasted::PlainWraith.spec().points;
    assert_eq!(harness.game().players[0].score, points * 2);
    assert_eq!(harness.game().notice.map(|(notice, _)| notice), Some(Notice::Sandwich(points)));
}

#[test]
fn they_cheer_a_level_the_knife_can_win_and_are_gone_with_it() {
    let mut harness = normal();
    guarded(&mut harness, 10.0, |invader| invader.row == 3 && invader.column == 4);
    let entities: Vec<EntityId> = harness.game().pals.as_ref().expect("both").entities().collect();
    until_he_strikes(&mut harness);
    assert!(harness.game().wave_over_in.is_some());
    assert_eq!(machine_state(&harness, entities[0]), CHEER);
    assert_eq!(machine_state(&harness, entities[1]), SWIPE, "the winning swipe is seen through");
    step_quietly(&mut harness, 20, &[]);
    assert_eq!(machine_state(&harness, entities[1]), CHEER);
    let feet = BUTTERKNIFE.position_for_cell(Vec2::new(0.0, PALS_CELL_Y)).y;
    assert_eq!(position_of(&harness, entities[1]).y, feet, "he has landed");
    see_the_last_one_off(&mut harness);
    assert!(matches!(harness.game().state, GameState::LevelCard { .. }));
    assert!(entities.iter().all(|entity| !harness.world().entities().contains(entity)));
}

#[test]
fn a_loss_leaves_them_standing_and_a_restart_or_a_quit_sends_them_off() {
    for quit in [false, true] {
        let mut harness = normal();
        melt(&mut harness, 0, 4);
        step_quietly(&mut harness, 30, &[]);
        let entities: Vec<EntityId> = harness.game().pals.as_ref().expect("both").entities().collect();
        harness.context(|game, ctx| game.finish_game(ctx, false));
        step_quietly(&mut harness, 5, &[]);
        for entity in &entities {
            assert_eq!(machine_state(&harness, *entity), IDLE);
        }
        harness.context(|game, ctx| if quit { game.reset_to_title(ctx.world) } else { game.start_game(ctx) });
        assert!(harness.game().pals.is_none() && harness.game().melting_bunker.is_none());
        assert!(entities.iter().all(|entity| !harness.world().entities().contains(entity)));
    }
}
