//! The butter pals, two allies nobody steers. They come once a level, when a bunker is badly melted.
//! The butter stick walks to it, gives it back a state with every round of patching until it is
//! whole or he has given three, and walks off. The butterknife stands guard for the rest of the level: he goes for a
//! Toasted that comes down to the bunkers, swipes butter on it, which counts as one hit, and rests.
//! Neither has a body, so no shot, crumb or Toasted touches them.

use engine_core::prelude::*;

use crate::art::*;
use crate::constants::*;
use crate::spawning::{face, spawn_pal};
use crate::types::*;

use super::combat::Hit;
use super::entity_position;

/// `x` moved toward `to` by at most `step`.
fn approach(x: f32, to: f32, step: f32) -> f32 {
    x + (to - x).clamp(-step, step)
}

/// How much of his leap the knife has made `age` seconds into a swipe: all of it as he strikes.
pub(crate) fn leap_share(age: f32) -> f32 {
    (std::f32::consts::PI * (age / SWIPE_SECONDS).clamp(0.0, 1.0)).sin()
}

/// How far up the knife must be for his tip to be in a Toasted whose body is centred on `middle`
/// and `half` as high: nothing when it is at his own height, less than nothing when it is lower.
pub(crate) fn leap_to(middle: f32, half: f32) -> f32 {
    let tip = PALS_CELL_Y + SWIPE_TIP_Y;
    tip.clamp(middle - half + SWIPE_DEPTH, middle + half - SWIPE_DEPTH) - tip
}

/// Play `clip` on a pal, leaving it alone when it is already playing.
fn play(world: &mut World, entity: EntityId, clip: &str) {
    if world.get::<ClipStateMachine>(entity).is_some_and(|machine| machine.state() != clip) {
        set_clip_state(world, entity, clip);
    }
}

fn stand(world: &mut World, entity: EntityId, spec: &SheetSpec, x: f32, height: f32, facing: Facing) {
    face(world, entity, spec, facing);
    // Mirrored about the middle of his cell, not of his box, so a turn does not shift his feet.
    let mut position = spec.position_for_cell(Vec2::new(x, PALS_CELL_Y + height));
    position.x = x - spec.sprite_offset().x * facing.sign();
    if let Some(transform) = world.get_mut::<Transform2D>(entity) {
        transform.position = position;
    }
}

impl ButterPals {
    pub(crate) fn entities(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.stick.iter().map(|stick| stick.entity).chain([self.knife.entity])
    }
}

impl SpaceInvadersGame {
    /// Send for the pals: the stick to `bunker`, the knife to guard them all.
    pub(crate) fn call_pals(&mut self, world: &mut World, bunker: usize) {
        // The stick comes from the bunker's own side of the screen, the knife from the other.
        let side = BUNKER_XS[bunker].signum();
        let (stick_x, knife_x) = (side * PALS_OFFSCREEN_X, -side * PALS_OFFSCREEN_X);
        let stick = spawn_pal(world, "Butter Stick", (&BUTTER_STICK, &self.sheets.butter_stick), BUTTER_STICK_DEPTH, PATCH, stick_x);
        let knife = spawn_pal(world, "Butterknife", (&BUTTERKNIFE, &self.sheets.butterknife), BUTTERKNIFE_DEPTH, SWIPE, knife_x);
        self.pals = Some(ButterPals {
            stick: Some(ButterStick { entity: stick, x: stick_x, side, bunker, task: StickTask::Arriving }),
            knife: Butterknife { entity: knife, x: knife_x, rest: 0.0, swipe: None },
        });
        self.show_notice(Notice::ButterPals);
    }

    pub(crate) fn clear_pals(&mut self, world: &mut World) {
        for entity in self.pals.take().iter().flat_map(ButterPals::entities) {
            world.remove_entity(&entity).ok();
        }
        self.melting_bunker = None;
    }

    /// Move the pals and do their work, until this frame's crumbs or hits have ended the match or
    /// the level. With a level won the knife finishes the swipe he is in, then cheers like the stick.
    pub(crate) fn update_pals(&mut self, ctx: &mut GameContext) {
        if self.state != GameState::Playing {
            return;
        }
        let Some(mut pals) = self.pals.take() else { return };
        if self.wave_over_in.is_none() {
            pals.stick = pals.stick.and_then(|stick| self.update_stick(ctx, stick));
            self.update_knife(ctx, &mut pals.knife);
        } else if let Some(swipe) = pals.knife.swipe {
            pals.knife.swipe = self.swipe(ctx, &mut pals.knife, swipe);
            if pals.knife.swipe.is_none() {
                play(ctx.world, pals.knife.entity, CHEER);
            }
        }
        self.pals = Some(pals);
    }

    /// Have the pals out there cheer a level won, or stand and watch one lost.
    pub(crate) fn pals_take_it_in(&mut self, world: &mut World, won: bool) {
        let Some(pals) = &mut self.pals else { return };
        let clip = if won { CHEER } else { IDLE };
        if let Some(stick) = &pals.stick {
            play(world, stick.entity, clip);
        }
        if won && pals.knife.swipe.is_some() {
            return;
        }
        pals.knife.swipe = None;
        play(world, pals.knife.entity, clip);
        stand(world, pals.knife.entity, &BUTTERKNIFE, pals.knife.x, 0.0, Facing::Right);
    }

    /// `None` once he has walked off.
    fn update_stick(&mut self, ctx: &mut GameContext, mut stick: ButterStick) -> Option<ButterStick> {
        let step = PALS_WALK_SPEED * ctx.delta_time;
        let work_x = BUNKER_XS[stick.bunker] + stick.side * STICK_WORK_REACH;
        let to_bunker = Facing::toward(-stick.side);
        let facing = match &mut stick.task {
            StickTask::Arriving => {
                stick.x = approach(stick.x, work_x, step);
                if stick.x == work_x {
                    stick.task = StickTask::Patching { next_in: PATCH_SECONDS, rounds: PATCH_ROUNDS };
                    play(ctx.world, stick.entity, PATCH);
                }
                to_bunker
            }
            StickTask::Patching { next_in, rounds } => {
                *next_in -= ctx.delta_time;
                if *next_in <= 0.0 {
                    *next_in += PATCH_SECONDS;
                    *rounds -= 1;
                    self.patch_bunker(ctx.world, stick.bunker);
                    if *rounds == 0 || self.bunkers[stick.bunker].state == BunkerState::Intact {
                        stick.task = StickTask::Leaving;
                        play(ctx.world, stick.entity, WALK);
                    }
                }
                to_bunker
            }
            StickTask::Leaving => {
                stick.x += stick.side * step;
                if stick.x.abs() > PALS_OFFSCREEN_X {
                    ctx.world.remove_entity(&stick.entity).ok();
                    return None;
                }
                Facing::toward(stick.side)
            }
        };
        stand(ctx.world, stick.entity, &BUTTER_STICK, stick.x, 0.0, facing);
        Some(stick)
    }

    fn update_knife(&mut self, ctx: &mut GameContext, knife: &mut Butterknife) {
        if let Some(swipe) = knife.swipe {
            knife.swipe = self.swipe(ctx, knife, swipe);
            return;
        }
        knife.rest -= ctx.delta_time;
        let near = self.nearest_low_toasted(ctx.world, knife.x);
        let to = near.map_or(KNIFE_POST_X, |(_, x)| x);
        let on_the_field = knife.x.abs() < WIN_W / 2.0;
        if let Some((target, x)) = near.filter(|(_, x)| knife.rest <= 0.0 && on_the_field && (x - knife.x).abs() <= KNIFE_REACH) {
            let side = if x < knife.x { -1.0 } else { 1.0 };
            knife.swipe = Some(Swipe { target, from_x: knife.x, side, age: 0.0, leap: 0.0 });
            knife.rest = KNIFE_REST_SECONDS;
            play(ctx.world, knife.entity, SWIPE);
            stand(ctx.world, knife.entity, &BUTTERKNIFE, knife.x, 0.0, Facing::toward(side));
            return;
        }
        let before = knife.x;
        knife.x = approach(knife.x, to, PALS_WALK_SPEED * ctx.delta_time);
        play(ctx.world, knife.entity, if knife.x == before { IDLE } else { WALK });
        stand(ctx.world, knife.entity, &BUTTERKNIFE, knife.x, 0.0, Facing::toward(knife.x - before));
    }

    /// Carry a swipe on. He lunges so that his tip meets the Toasted he went for as he strikes,
    /// however fast it marches; if it is saved before that, he swipes at the air.
    fn swipe(&mut self, ctx: &mut GameContext, knife: &mut Butterknife, mut swipe: Swipe) -> Option<Swipe> {
        let struck_before = swipe.age >= SWIPE_STRIKES_AT;
        swipe.age += ctx.delta_time;
        let strikes = !struck_before && swipe.age >= SWIPE_STRIKES_AT;
        let target = self.invaders.iter().position(|invader| invader.entity == swipe.target);
        let target_at = entity_position(ctx.world, swipe.target).filter(|_| target.is_some());
        if let Some(at) = target_at.filter(|_| !struck_before) {
            let lunge = (swipe.age / SWIPE_STRIKES_AT).min(1.0);
            knife.x = swipe.from_x + (at.x - swipe.side * SWIPE_TIP_X - swipe.from_x) * lunge;
            if let Some(target) = target {
                swipe.leap = leap_to(at.y, half_size(self.invaders[target].kind.spec().sheet).y);
            }
        }
        if let (true, Some(target), Some(at)) = (strikes, target, target_at) {
            self.strike_invader(ctx, target, Hit { spread: Spread::Butter, position: Some(at), player: None });
        }
        stand(ctx.world, knife.entity, &BUTTERKNIFE, knife.x, swipe.leap * leap_share(swipe.age), Facing::toward(swipe.side));
        (swipe.age < SWIPE_SECONDS).then_some(swipe)
    }

    /// The Toasted nearest `x` of those down by the bunkers, and where it is. Stay Pufft never is.
    fn nearest_low_toasted(&self, world: &World, x: f32) -> Option<(EntityId, f32)> {
        self.invaders.iter()
            .filter_map(|invader| Some((invader, entity_position(world, invader.entity)?)))
            .filter(|(invader, position)| {
                position.y - half_size(invader.kind.spec().sheet).y < BUNKER_TOP_Y + KNIFE_WATCH_HEIGHT
            })
            .map(|(invader, position)| (invader.entity, position.x))
            .min_by(|(_, one), (_, other)| (one - x).abs().total_cmp(&(other - x).abs()))
    }
}
