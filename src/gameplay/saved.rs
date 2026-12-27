//! The saved: a Toasted that a spread has turned into a happy living toast. It has left the
//! fleet, so nothing here collides, shoots or counts. It changes and dances in the place it
//! marched in, behind the slices still haunting, then pops up like toast and is gone under the HUD
//! band. Two of one bread saved together slide side by side as they change and clap into a sandwich,
//! which dances and goes the same way.

use engine_core::prelude::*;

use crate::art::Spread;
use crate::constants::*;
use crate::hud::HUD_BAND_HEIGHT;
use crate::spawning::spawn_saved;
use crate::types::{Notice, Pairing, SandwichHalf, SavedToast, SpaceInvadersGame};

/// How far a toast saved `age` seconds ago has popped up from its place.
pub(crate) fn pop_height(age: f32) -> f32 {
    let popping = (age - SAVED_STAYS_SECONDS).max(0.0);
    SAVED_POP_ACCELERATION * popping * popping / 2.0
}

impl SavedToast {
    /// Where it stands with the fleet `march` along: its place, or as far back from the side as its
    /// place has gone past it. Stopping there would stack everyone the fleet leaves behind on one
    /// spot. A pair turns back as one, so the two stay side by side.
    fn standing(&self, march: Vec2) -> Vec2 {
        let place = if self.marches { self.place + march } else { self.place };
        let pairing = self.half.and_then(|half| half.pairing);
        let aside = pairing.map_or(Vec2::ZERO, |pairing| self.place - pairing.middle);
        let hop = pairing.map_or(0.0, |pairing| {
            pairing.hop * (std::f32::consts::PI * pairing.seconds_left.max(0.0) / SAVED_CHANGE_SECONDS).sin()
        });
        let farthest = WIN_W / 2.0 - self.side_room;
        let middle = place - aside;
        let past = (middle.x.abs() - farthest).max(0.0);
        Vec2::new(middle.x - 2.0 * past * middle.x.signum(), middle.y + hop) + aside
    }
}

impl SpaceInvadersGame {
    /// Leave a happy toast wearing `spread` at `place`. One from the fleet `marches` on with it, so
    /// the slices either side never walk over him: his place is then his slot's home, before any
    /// march, because on a bounce his body is a frame behind the drop.
    pub(crate) fn save_toast(&mut self, world: &mut World, art: (&SheetSpec, &SpriteSheet), spread: Spread, place: Vec2, marches: bool) {
        let entity = spawn_saved(world, "Saved Toast", art, (spread.saved_clip(), spread.happy_clip()));
        self.leave(world, SavedToast { entity, place, marches, age: 0.0, side_room: SAVED_SIDE_ROOM, half: None });
    }

    fn leave(&mut self, world: &mut World, toast: SavedToast) {
        if let Some(transform) = world.get_mut::<Transform2D>(toast.entity) {
            transform.position = toast.standing(self.formation_offset);
        }
        self.saved.push(toast);
    }

    /// Have the sandwich this level's bread makes ready, and let go of the last level's.
    pub(crate) fn load_sandwich(&mut self, assets: &mut AssetManager) {
        let bread = self.invaders.first().map(|invader| invader.kind);
        if self.sheets.sandwich.as_ref().map(|(loaded, _)| *loaded) == bread {
            return;
        }
        if let Some((_, sheet)) = self.sheets.sandwich.take() {
            assets.unload_texture(sheet.texture);
        }
        self.sheets.sandwich = bread.and_then(|bread| Some((bread, crate::load_sheet(assets, bread.sandwich()?))));
    }

    /// The toast just saved brings `half`: with the nearest neighbour of his bread saved a moment
    /// ago he makes a sandwich, and each toast pays the player who saved him a second time.
    pub(crate) fn look_for_a_partner(&mut self, half: SandwichHalf) {
        if self.sheets.sandwich.as_ref().map(|(bread, _)| *bread) != Some(half.bread) {
            return;
        }
        let Some((newest, earlier)) = self.saved.split_last_mut() else { return };
        newest.half = Some(half);
        let place = newest.place;
        let partner = earlier.iter_mut()
            .filter(|toast| toast.age <= SANDWICH_SECONDS && toast.place.distance(place) <= SANDWICH_REACH)
            .filter(|toast| toast.half.is_some_and(|other| other.bread == half.bread && other.pairing.is_none()))
            .min_by(|one, other| one.place.distance(place).total_cmp(&other.place.distance(place)));
        let Some(partner) = partner else { return };
        let Some(other) = partner.half else { return };

        // The sheets draw a pair in the spreads' order, first on the left.
        let newest_is_left = (half.spread, place.x) < (other.spread, partner.place.x);
        let middle = (place + partner.place) / 2.0;
        let pair = |toast: &mut SavedToast, with: EntityId, is_left: bool| {
            let side = Vec2::new(if is_left { -SANDWICH_APART } else { SANDWICH_APART }, 0.0);
            let slide = (middle + side - toast.place) / SAVED_CHANGE_SECONDS;
            let changes_sides = (toast.place.x - middle.x) * side.x < 0.0;
            let hop = match (changes_sides, is_left) {
                (false, _) => 0.0,
                (true, true) => SANDWICH_HOP,
                (true, false) => -SANDWICH_HOP,
            };
            toast.side_room = SAVED_SIDE_ROOM + SANDWICH_APART;
            if let Some(half) = &mut toast.half {
                half.pairing = Some(Pairing { partner: with, is_left, middle, slide, hop, seconds_left: SAVED_CHANGE_SECONDS });
            }
        };
        let (newest_entity, partner_entity) = (newest.entity, partner.entity);
        pair(newest, partner_entity, newest_is_left);
        pair(partner, newest_entity, !newest_is_left);

        let points = half.bread.spec().points;
        let mut paid = 0;
        for player in [half.player, other.player].into_iter().flatten() {
            self.players[player].score += points;
            paid += points;
        }
        self.show_notice(Notice::Sandwich(paid));
    }

    /// Carry every saved toast along, clap the pairs that are ready into sandwiches, and let go of
    /// the ones that have reached the HUD band.
    pub(crate) fn update_saved(&mut self, ctx: &mut GameContext) {
        let march = self.formation_offset;
        self.saved.retain_mut(|toast| {
            toast.age += ctx.delta_time;
            if let Some(pairing) = toast.half.as_mut().and_then(|half| half.pairing.as_mut()) {
                toast.place += pairing.slide * ctx.delta_time.min(pairing.seconds_left);
                pairing.seconds_left -= ctx.delta_time;
            }
            let position = toast.standing(march) + Vec2::Y * pop_height(toast.age);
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
        self.make_sandwiches(ctx.world);
    }

    /// The two of a pair have the same time to go. The one saved first has changed by then, and
    /// dances until the other has.
    fn make_sandwiches(&mut self, world: &mut World) {
        let ready: Vec<(EntityId, SandwichHalf, Pairing)> = self.saved.iter()
            .filter_map(|toast| Some((toast.entity, toast.half?, toast.half?.pairing?)))
            .filter(|(_, _, pairing)| pairing.is_left && pairing.seconds_left <= 0.0)
            .collect();
        for (entity, left, pairing) in ready {
            let right = self.saved.iter().find(|toast| toast.entity == pairing.partner).and_then(|toast| toast.half);
            let (Some(right), Some(spec), Some((_, sheet))) = (right, left.bread.sandwich(), self.sheets.sandwich.clone()) else { continue };
            let toasts = [entity, pairing.partner];
            self.saved.retain(|toast| !toasts.contains(&toast.entity));
            for toast in toasts {
                world.remove_entity(&toast).ok();
            }
            let clips = (left.spread.join_clip(right.spread), left.spread.sandwich_clip(right.spread));
            let entity = spawn_saved(world, "Sandwich", (spec, &sheet), clips);
            let side_room = SAVED_SIDE_ROOM + SANDWICH_APART;
            self.leave(world, SavedToast { entity, place: pairing.middle, marches: true, age: 0.0, side_room, half: None });
        }
    }
}
