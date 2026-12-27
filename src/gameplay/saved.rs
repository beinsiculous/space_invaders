//! The saved: a Toasted that a spread has turned into a happy living toast. It has left the
//! fleet, so nothing here collides, shoots or counts. It changes and dances in the place it
//! marched in, behind the slices still haunting, then pops up like toast and is gone under the HUD band.

use engine_core::prelude::*;

use crate::art::{Spread, SAVED_DEPTH};
use crate::constants::{SAVED_FADE_HEIGHT, SAVED_POP_ACCELERATION, SAVED_SIDE_ROOM, SAVED_STAYS_SECONDS, WIN_H, WIN_W};
use crate::hud::HUD_BAND_HEIGHT;
use crate::spawning::spawn_saved_toast;
use crate::types::{SavedToast, SpaceInvadersGame};

/// How far a toast saved `age` seconds ago has popped up from its place.
pub(crate) fn pop_height(age: f32) -> f32 {
    let popping = (age - SAVED_STAYS_SECONDS).max(0.0);
    SAVED_POP_ACCELERATION * popping * popping / 2.0
}

/// Where a toast whose place is `place` stands: there, or at the side it has gone past.
fn standing(place: Vec2) -> Vec2 {
    let farthest = WIN_W / 2.0 - SAVED_SIDE_ROOM;
    Vec2::new(place.x.clamp(-farthest, farthest), place.y)
}

impl SpaceInvadersGame {
    /// Leave a happy toast wearing `spread` at `place`. One from the fleet `marches` on with it, so
    /// the slices either side never walk over him: his place is then his slot's home, before any
    /// march, because on a bounce his body is a frame behind the drop.
    pub(crate) fn save_toast(&mut self, world: &mut World, art: (&SheetSpec, &SpriteSheet), spread: Spread, place: Vec2, marches: bool) {
        let march = if marches { self.formation_offset } else { Vec2::ZERO };
        let entity = spawn_saved_toast(world, art.0, art.1, spread, standing(place + march), SAVED_DEPTH);
        self.saved.push(SavedToast { entity, place, marches, age: 0.0 });
    }

    /// Carry every saved toast along, and let go of the ones that have reached the HUD band.
    pub(crate) fn update_saved(&mut self, ctx: &mut GameContext) {
        let march = self.formation_offset;
        self.saved.retain_mut(|toast| {
            toast.age += ctx.delta_time;
            let base = if toast.marches { toast.place + march } else { toast.place };
            let position = standing(base) + Vec2::Y * pop_height(toast.age);
            if let Some(transform) = ctx.world.get_mut::<Transform2D>(toast.entity) {
                transform.position = position;
            }
            let room = WIN_H / 2.0 - HUD_BAND_HEIGHT - position.y;
            if let Some(sprite) = ctx.world.get_mut::<Sprite>(toast.entity) {
                sprite.color.w = (room / SAVED_FADE_HEIGHT).clamp(0.0, 1.0);
            }
            if room <= 0.0 {
                ctx.world.remove_entity(&toast.entity).ok();
            }
            room > 0.0
        });
    }
}
