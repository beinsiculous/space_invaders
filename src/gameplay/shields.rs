//! Frozen slices leave the march and absorb one hostile impact.
use engine_core::prelude::*;

use super::{entity_position, rects_overlap};
use crate::art::{half_size, FROZEN};
use crate::music::Moment;
use crate::types::*;

impl SpaceInvadersGame {
    pub(super) fn freeze_slice(&mut self, ctx: &mut GameContext, owner: usize, slice: Invader) {
        let spec = slice.kind.spec();
        let position = entity_position(ctx.world, slice.entity).expect("a contacted slice has a body");
        // The march already queued next frame's target. Pin the body before it drifts.
        self.physics.set_kinematic_target(slice.entity, position, 0.0);
        if let Some(sprite) = ctx.world.get_mut::<Sprite>(slice.entity) {
            sprite.offset = spec.sheet.sprite_offset();
            sprite.color = if slice.kind.has_frozen_clip() {
                Vec4::ONE
            } else {
                Vec4::new(0.62, 0.90, 1.0, 1.0)
            };
        }
        // A frozen Sour-Doom keeps its entity after the singe ends.
        ctx.sources.end(slice.entity, ctx.audio);
        if slice.kind.has_frozen_clip() {
            set_clip_state(ctx.world, slice.entity, FROZEN);
        } else if let Some(animation) = ctx.world.get_mut::<SpriteAnimation>(slice.entity) {
            animation.playing = false;
        }
        self.shields.push(IceShield {
            entity: slice.entity,
            owner,
            position,
            half_size: half_size(spec.sheet),
        });
        self.players[owner].score += spec.points;
        self.music.play(ctx, Moment::Bust(slice.kind));
        self.spawn_ice_burst(ctx.world, position);
    }

    /// Kinematic bodies do not report contacts with each other. Resolve the
    /// current positions before the fleet can return fire or march again.
    pub(super) fn shatter_marchers(&mut self, ctx: &mut GameContext) {
        for index in (0..self.shields.len()).rev() {
            let shield = &self.shields[index];
            if let Some(target) = self.invaders.iter().position(|slice| {
                entity_position(ctx.world, slice.entity).is_some_and(|position| {
                    rects_overlap(shield.position, shield.half_size, position, half_size(slice.kind.spec().sheet))
                })
            }) {
                let owner = shield.owner;
                let slice = self.invaders.remove(target);
                self.bust_slice(ctx, owner, slice);
                self.record_bust(ctx, owner);
                self.shatter_shield(ctx, index);
            }
        }
    }

    /// A glob can already overlap a marching slice when the drop lands.
    /// Freezing reuses the same body, so Rapier will not start a new contact.
    pub(super) fn block_enemy_shots(&mut self, ctx: &mut GameContext, collisions: &[CollisionData]) {
        for index in (0..self.shields.len()).rev() {
            let shield = &self.shields[index];
            if let Some(target) = self.enemy_shots.iter().position(|shot| {
                collisions.iter().any(|contact| contact.event.started && contact.event.involves(shot.entity, shield.entity))
                    || entity_position(ctx.world, shot.entity).is_some_and(|position| {
                        rects_overlap(shield.position, shield.half_size, position, half_size(shot.kind.sheet()))
                    })
            }) {
                let shot = self.enemy_shots.remove(target);
                self.physics.destroy_entity(ctx.world, shot.entity);
                self.shatter_shield(ctx, index);
            }
        }
    }

    fn shatter_shield(&mut self, ctx: &mut GameContext, index: usize) {
        let shield = self.shields.swap_remove(index);
        self.physics.destroy_entity(ctx.world, shield.entity);
        self.spawn_ice_burst(ctx.world, shield.position);
    }
}
