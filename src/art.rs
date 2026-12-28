//! The art Toast Busters draws: one `SheetSpec` per synced sheet, the clip names the
//! game types (the contract with the sidecars), one draw depth per sheet, the
//! Toasted roster and the two heroes.
//!
//! Every box is measured from the synced PNG — bottom-right one past the last
//! opaque pixel — over the frames the subject plays, so a collider sized from it
//! covers what is drawn. Re-measure the art, never scale a sprite.

use engine_core::prelude::*;

use crate::constants::{Fan, NARROW_FAN, WIDE_FAN};

const TOASTED_CELL: Vec2 = Vec2::new(64.0, 64.0);
const STAY_PUFFT_CELL: Vec2 = Vec2::new(128.0, 96.0);
const SAUCER_CELL: Vec2 = Vec2::new(96.0, 80.0);
const HERO_CELL: Vec2 = Vec2::new(64.0, 64.0);
const SHOT_CELL: Vec2 = Vec2::new(16.0, 16.0);
const SPLASH_CELL: Vec2 = Vec2::new(32.0, 32.0);
pub(crate) const BUNKER_CELL: Vec2 = Vec2::new(64.0, 48.0);
pub(crate) const COUNTERTOP_TILE_PX: f32 = 64.0;
const LIFE_ICON_CELL: Vec2 = Vec2::new(16.0, 16.0);

const fn whole_cell(cell: Vec2) -> (Vec2, Vec2) {
    (Vec2::ZERO, cell)
}

// --- the Toasted, each its `march` frames' union -------------------------------------

/// The top row's tank: 46 x 45.
pub(crate) const SOUR_DOOM: SheetSpec = SheetSpec {
    path: "sprites/ai_sour_doom_3d.png",
    cell: TOASTED_CELL,
    bounds: (Vec2::new(9.0, 12.0), Vec2::new(55.0, 57.0)),
};
/// The ring with the hole a shot passes through: 37 x 46.
pub(crate) const BAGELGEIST: SheetSpec = SheetSpec {
    path: "sprites/ai_bagelgeist_3d.png",
    cell: TOASTED_CELL,
    bounds: (Vec2::new(13.0, 11.0), Vec2::new(50.0, 57.0)),
};
/// 33 x 46.
pub(crate) const RYE_I_P: SheetSpec = SheetSpec {
    path: "sprites/ai_rye_i_p_3d.png",
    cell: TOASTED_CELL,
    bounds: (Vec2::new(15.0, 10.0), Vec2::new(48.0, 56.0)),
};
/// The bottom row: 35 x 45.
pub(crate) const PLAIN_WRAITH: SheetSpec = SheetSpec {
    path: "sprites/ai_plain_wraith_3d.png",
    cell: TOASTED_CELL,
    bounds: (Vec2::new(14.0, 11.0), Vec2::new(49.0, 56.0)),
};
/// Toaster pastry ghost: `march` frames' union, 32 x 47. His `jump` stretches 7 px above it: a
/// box that held the stretch would fill the row's pitch and count shots that pass over him.
pub(crate) const POPTERGEIST: SheetSpec = SheetSpec {
    path: "sprites/ai_poptergeist_3d.png",
    cell: TOASTED_CELL,
    bounds: (Vec2::new(16.0, 10.0), Vec2::new(48.0, 57.0)),
};
/// French toast ghost: `march` frames' union, 34 x 46.
pub(crate) const PAIN_PERDU: SheetSpec = SheetSpec {
    path: "sprites/ai_pain_perdu_3d.png",
    cell: TOASTED_CELL,
    bounds: (Vec2::new(15.0, 10.0), Vec2::new(49.0, 56.0)),
};
/// Finale boss croissant: `march` and `attack` frames' union, 108 x 71.
pub(crate) const STAY_PUFFT: SheetSpec = SheetSpec {
    path: "sprites/ai_stay_pufft_3d.png",
    cell: STAY_PUFFT_CELL,
    bounds: (Vec2::new(10.0, 19.0), Vec2::new(118.0, 90.0)),
};

// --- the sandwiches ----------------------------------------------------------------------

/// The sandwich two of `bread` make. Its cell is two of theirs side by side and it stands where
/// they stood, so its box is theirs in the middle of the wider cell.
const fn sandwich_of(path: &'static str, bread: &SheetSpec) -> SheetSpec {
    let (low, high) = bread.bounds;
    let aside = bread.cell.x / 2.0;
    SheetSpec {
        path,
        cell: Vec2::new(bread.cell.x * 2.0, bread.cell.y),
        bounds: (Vec2::new(low.x + aside, low.y), Vec2::new(high.x + aside, high.y)),
    }
}

pub(crate) const SOUR_DOOM_SANDWICH: SheetSpec = sandwich_of("sprites/ai_sour_doom_sandwich.png", &SOUR_DOOM);
pub(crate) const BAGELGEIST_SANDWICH: SheetSpec = sandwich_of("sprites/ai_bagelgeist_sandwich.png", &BAGELGEIST);
pub(crate) const RYE_I_P_SANDWICH: SheetSpec = sandwich_of("sprites/ai_rye_i_p_sandwich.png", &RYE_I_P);
pub(crate) const PLAIN_WRAITH_SANDWICH: SheetSpec = sandwich_of("sprites/ai_plain_wraith_sandwich.png", &PLAIN_WRAITH);
pub(crate) const POPTERGEIST_SANDWICH: SheetSpec = sandwich_of("sprites/ai_poptergeist_sandwich.png", &POPTERGEIST);
pub(crate) const PAIN_PERDU_SANDWICH: SheetSpec = sandwich_of("sprites/ai_pain_perdu_sandwich.png", &PAIN_PERDU);

/// The columns of Bagelgeist's cell that lie inside his hole in every `march` frame,
/// however he sways: x 28–35, half-open.
pub(crate) const BAGELGEIST_HOLE_COLUMNS: (f32, f32) = (28.0, 36.0);

// --- the flyers ------------------------------------------------------------------------

/// Maxwell's cake saucer, its `fly` frames' union: 75 x 59.
pub(crate) const SAUCER: SheetSpec = SheetSpec {
    path: "sprites/ai_maxwell_cake_saucer_96x80.png",
    cell: SAUCER_CELL,
    bounds: (Vec2::new(10.0, 13.0), Vec2::new(85.0, 72.0)),
};
/// The Ala-Moan crossing the lane, his `march` and `attack` frames' union: 48 x 49.
pub(crate) const ALA_MOAN: SheetSpec = SheetSpec {
    path: "sprites/ai_ala_moan_3d.png",
    cell: TOASTED_CELL,
    bounds: (Vec2::new(5.0, 8.0), Vec2::new(53.0, 57.0)),
};

// --- the butter pals --------------------------------------------------------------------

/// A stick of butter in torn foil, his `idle` frames' union: 36 x 44.
pub(crate) const BUTTER_STICK: SheetSpec = SheetSpec {
    path: "sprites/ai_butter_stick_3d.png",
    cell: TOASTED_CELL,
    bounds: (Vec2::new(15.0, 17.0), Vec2::new(51.0, 61.0)),
};
/// A butterknife with butter for hair, his `idle` frames' union: 27 x 50.
pub(crate) const BUTTERKNIFE: SheetSpec = SheetSpec {
    path: "sprites/ai_butterknife_3d.png",
    cell: TOASTED_CELL,
    bounds: (Vec2::new(19.0, 11.0), Vec2::new(46.0, 61.0)),
};

// --- the cannons -------------------------------------------------------------------------

/// Wide's collision envelope: the union of every look's `idle`, `walk` and `fire` boxes,
/// 46 x 54. Its left side keeps a pixel to spare, so that he turns about his middle.
pub(crate) const WIDE: SheetSpec = SheetSpec {
    path: "sprites/ai_strawberry_wide_3d.png",
    cell: HERO_CELL,
    bounds: (Vec2::new(9.0, 1.0), Vec2::new(55.0, 55.0)),
};
/// Narrow's collision envelope, the same union: 34 x 47.
pub(crate) const NARROW: SheetSpec = SheetSpec {
    path: "sprites/ai_strawberry_narrow_3d.png",
    cell: HERO_CELL,
    bounds: (Vec2::new(16.0, 9.0), Vec2::new(50.0, 56.0)),
};

// --- the shots, each its `fly` frames' union ------------------------------------------

/// Both jars' shot: 8 x 12.
pub(crate) const JET: SheetSpec = SheetSpec {
    path: "sprites/ai_strawberry_jet_16x16.png",
    cell: SHOT_CELL,
    bounds: (Vec2::new(4.0, 2.0), Vec2::new(12.0, 14.0)),
};
/// What the Toasted drop: 9 x 8.
pub(crate) const BURNT_CRUMB: SheetSpec = SheetSpec {
    path: "sprites/ai_burnt_crumb_16x16.png",
    cell: SHOT_CELL,
    bounds: (Vec2::new(3.0, 4.0), Vec2::new(12.0, 12.0)),
};
/// What The Ala-Moan shakes down: 10 x 11.
pub(crate) const DRY_CRUMB: SheetSpec = SheetSpec {
    path: "sprites/ai_dry_crumb_16x16.png",
    cell: SHOT_CELL,
    bounds: (Vec2::new(3.0, 3.0), Vec2::new(13.0, 14.0)),
};

// --- the one-shots, each drawn centred on where it happens -----------------------------

pub(crate) const ICE_BURST: SheetSpec = SheetSpec {
    path: "sprites/ai_ice_burst_32x32.png",
    cell: SPLASH_CELL,
    bounds: whole_cell(SPLASH_CELL),
};
pub(crate) const BUTTER_SPLASH: SheetSpec = SheetSpec {
    path: "sprites/ai_butter_splash_32x32.png",
    cell: SPLASH_CELL,
    bounds: whole_cell(SPLASH_CELL),
};

// --- the counter, the bunkers and the HUD ------------------------------------------------

/// The bunker's 64 x 48 art, which its blocks slice: the whole cell, so a block's
/// slice of it lands where the block is.
pub(crate) const BUTTER_BUNKER: SheetSpec = SheetSpec {
    path: "sprites/ai_butter_bunker_64x48.png",
    cell: BUNKER_CELL,
    bounds: whole_cell(BUNKER_CELL),
};
pub(crate) const COUNTERTOP: SheetSpec = SheetSpec {
    path: "sprites/ai_countertop_64x64.png",
    cell: Vec2::new(COUNTERTOP_TILE_PX, COUNTERTOP_TILE_PX),
    bounds: whole_cell(Vec2::new(COUNTERTOP_TILE_PX, COUNTERTOP_TILE_PX)),
};
/// The jar looks the HUD counts lives with, one frame each.
pub(crate) const LIFE_ICON: SheetSpec = SheetSpec {
    path: "sprites/ai_jar_life_icon_16x16.png",
    cell: LIFE_ICON_CELL,
    bounds: whole_cell(LIFE_ICON_CELL),
};

// --- the clip names the game types ------------------------------------------------------

pub(crate) const MARCH: &str = "march";
pub(crate) const JUMP: &str = "jump";
pub(crate) const ATTACK: &str = "attack";
pub(crate) const HURT: &str = "hurt";
pub(crate) const FLY: &str = "fly";
pub(crate) const IDLE: &str = "idle";
pub(crate) const WALK: &str = "walk";
pub(crate) const CHEER: &str = "cheer";
pub(crate) const PATCH: &str = "patch";
pub(crate) const SWIPE: &str = "swipe";
pub(crate) const FIRE: &str = "fire";
pub(crate) const RAPID: &str = "fire_machine_gun";
pub(crate) const SPREAD: &str = "fire_shotgun";
pub(crate) const BURST_HIT: &str = "hit";
pub(crate) const SPLAT: &str = "splat";
/// The bunker's four damage states, intact first: the clip names, and the order
/// `BunkerState` indexes.
pub(crate) const BUNKER_STATE_CLIPS: [&str; 4] = ["intact", "damaged", "critical", "melted"];
pub(crate) const LIFE_ICON_WIDE: &str = "strawberry_wide";
pub(crate) const LIFE_ICON_NARROW: &str = "strawberry_narrow";

// --- draw depths ----------------------------------------------------------------------
// One depth per sheet: the renderer draws each sheet's sprites as one batch, ordered by
// its lowest depth, and transparent texels write depth — so a sheet with entities both
// under and over another sheet's would punch holes in it. Nested from the counter up;
// every one stays under the particles the engine draws at 0.5. A dry crumb and a
// saved toast draw behind the formation.

pub(crate) const COUNTERTOP_DEPTH: f32 = -2.0;
pub(crate) const BUNKER_DEPTH: f32 = -1.0;
pub(crate) const DRY_CRUMB_DEPTH: f32 = -0.60;
/// A saved toast is off the same sheet as the slices of its kind still marching. That is safe
/// because the shader discards a clear texel, so his cell punches no hole in theirs.
pub(crate) const SAVED_DEPTH: f32 = -0.58;
pub(crate) const PLAIN_WRAITH_DEPTH: f32 = -0.56;
pub(crate) const RYE_I_P_DEPTH: f32 = -0.52;
pub(crate) const BAGELGEIST_DEPTH: f32 = -0.48;
pub(crate) const SOUR_DOOM_DEPTH: f32 = -0.44;
pub(crate) const POPTERGEIST_DEPTH: f32 = -0.40;
pub(crate) const PAIN_PERDU_DEPTH: f32 = -0.36;
pub(crate) const STAY_PUFFT_DEPTH: f32 = -0.32;
pub(crate) const SAUCER_DEPTH: f32 = -0.30;
/// The pals work among the lowest Toasted, in front of them, or they would be lost to sight.
pub(crate) const BUTTER_STICK_DEPTH: f32 = -0.29;
pub(crate) const BUTTERKNIFE_DEPTH: f32 = -0.28;
pub(crate) const ALA_MOAN_DEPTH: f32 = -0.25;
pub(crate) const WIDE_DEPTH: f32 = -0.20;
pub(crate) const NARROW_DEPTH: f32 = -0.15;
pub(crate) const JET_DEPTH: f32 = -0.10;
pub(crate) const BURNT_CRUMB_DEPTH: f32 = 0.0;
pub(crate) const ICE_BURST_DEPTH: f32 = 0.15;
pub(crate) const BUTTER_SPLASH_DEPTH: f32 = 0.20;

// --- the burst colours -------------------------------------------------------------------

/// Dry crumbs, in the HUD's words about them.
pub(crate) const PLAIN_CRUMB_COLOR: Vec4 = rgb(0xF2D6A0);
/// Maxwell's saucer going down: the cake's frosting red.
pub(crate) const SAUCER_BURST_COLOR: Vec4 = rgb(0xD33F4C);
/// Each spread as it flies: off a jar that is hit, and off a Toasted it saves.
pub(crate) const BUTTER: Vec4 = rgb(0xFFE08A);
pub(crate) const STRAWBERRY: Vec4 = rgb(0xD33F4C);
pub(crate) const GRAPE: Vec4 = rgb(0xA66FD4);
pub(crate) const CHOCO_NUT: Vec4 = rgb(0x7A4A3A);
pub(crate) const PEANUT_BUTTER: Vec4 = rgb(0xB77818);
/// Ice particles where shots cancel.
pub(crate) const ICE_WATER_COLOR: Vec4 = rgb(0x29D1EA);

// --- the spreads ------------------------------------------------------------------------

/// What a jar holds, and so what a shot of his carries and a Toasted he saves ends up wearing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord)]
pub(crate) enum Spread {
    #[default]
    Strawberry,
    Grape,
    /// The butterknife's own; no jar holds it.
    Butter,
    ChocoNut,
    PeanutButter,
}

impl Spread {
    pub(crate) const ALL: [Spread; 5] = [Self::Strawberry, Self::Grape, Self::Butter, Self::ChocoNut, Self::PeanutButter];

    /// The name the art and the wardrobe know it by.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Strawberry => "strawberry",
            Self::Grape => "grape",
            Self::Butter => "butter",
            Self::ChocoNut => "choco_nut",
            Self::PeanutButter => "peanut_butter",
        }
    }

    pub(crate) fn color(self) -> Vec4 {
        match self {
            Self::Strawberry => STRAWBERRY,
            Self::Grape => GRAPE,
            Self::Butter => BUTTER,
            Self::ChocoNut => CHOCO_NUT,
            Self::PeanutButter => PEANUT_BUTTER,
        }
    }

    /// Its dark, main and light jelly, as the jars are drawn. Butter has none: no jar holds it.
    pub(crate) fn jelly(self) -> Option<[[u8; 3]; 3]> {
        Some(match self {
            Self::Strawberry => [[0x8A, 0x1E, 0x30], [0xD3, 0x3F, 0x4C], [0xF4, 0x79, 0x6F]],
            Self::Grape => [[0x3D, 0x23, 0x52], [0x6E, 0x3E, 0x9C], [0xA6, 0x6F, 0xD4]],
            Self::Butter => return None,
            Self::ChocoNut => [[0x3A, 0x21, 0x1E], [0x7A, 0x4A, 0x3A], [0xD8, 0xA0, 0x5C]],
            Self::PeanutButter => [[0x5C, 0x3A, 0x24], [0xB7, 0x78, 0x18], [0xFF, 0xE0, 0x8A]],
        })
    }

    /// The clip that turns a Toasted into a living toast wearing it.
    pub(crate) fn saved_clip(self) -> String {
        format!("saved_{}", self.id())
    }

    /// The living toast's dance.
    pub(crate) fn happy_clip(self) -> String {
        format!("happy_{}", self.id())
    }

    /// The clip that claps a toast wearing it and one wearing `other`, on its right, into a
    /// sandwich. The sheets name a pair in the order of [`Self::ALL`].
    pub(crate) fn join_clip(self, other: Spread) -> String {
        format!("join_{}_{}", self.id(), other.id())
    }

    /// That sandwich's dance.
    pub(crate) fn sandwich_clip(self, other: Spread) -> String {
        format!("sandwich_{}_{}", self.id(), other.id())
    }
}

// --- the roster -------------------------------------------------------------------------

/// All seven Toasted kinds across the six bread stages and Stay Pufft finale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Toasted {
    SourDoom,
    Bagelgeist,
    RyeIP,
    PlainWraith,
    Poptergeist,
    PainPerdu,
    StayPufft,
}

/// What one kind of Toasted is: the sheet it marches on and its depth, what it pays,
/// and how many hits it takes.
pub(crate) struct ToastedSpec {
    pub(crate) sheet: &'static SheetSpec,
    pub(crate) depth: f32,
    pub(crate) points: u32,
    pub(crate) hits: u32,
    pub(crate) name: &'static str,
}

const SOUR_DOOM_SPEC: ToastedSpec = ToastedSpec {
    sheet: &SOUR_DOOM, depth: SOUR_DOOM_DEPTH, points: 30, hits: 2,
    name: "Sour-Doom",
};
const BAGELGEIST_SPEC: ToastedSpec = ToastedSpec {
    sheet: &BAGELGEIST, depth: BAGELGEIST_DEPTH, points: 20, hits: 1,
    name: "Bagelgeist",
};
const RYE_I_P_SPEC: ToastedSpec = ToastedSpec {
    sheet: &RYE_I_P, depth: RYE_I_P_DEPTH, points: 20, hits: 1,
    name: "Rye.I.P.",
};
const PLAIN_WRAITH_SPEC: ToastedSpec = ToastedSpec {
    sheet: &PLAIN_WRAITH, depth: PLAIN_WRAITH_DEPTH, points: 10, hits: 1,
    name: "Plain Wraith",
};
const POPTERGEIST_SPEC: ToastedSpec = ToastedSpec {
    sheet: &POPTERGEIST, depth: POPTERGEIST_DEPTH, points: 25, hits: 1,
    name: "Poptergeist",
};
const PAIN_PERDU_SPEC: ToastedSpec = ToastedSpec {
    sheet: &PAIN_PERDU, depth: PAIN_PERDU_DEPTH, points: 30, hits: 2,
    name: "Pain Perdu",
};
const STAY_PUFFT_SPEC: ToastedSpec = ToastedSpec {
    sheet: &STAY_PUFFT, depth: STAY_PUFFT_DEPTH, points: 500, hits: 24,
    name: "Stay Pufft",
};

/// The four original formation kinds.
#[cfg(test)]
pub(crate) const ROSTER: [Toasted; 4] =
    [Toasted::SourDoom, Toasted::Bagelgeist, Toasted::RyeIP, Toasted::PlainWraith];

impl Toasted {
    pub(crate) fn spec(self) -> &'static ToastedSpec {
        match self {
            Toasted::SourDoom => &SOUR_DOOM_SPEC,
            Toasted::Bagelgeist => &BAGELGEIST_SPEC,
            Toasted::RyeIP => &RYE_I_P_SPEC,
            Toasted::PlainWraith => &PLAIN_WRAITH_SPEC,
            Toasted::Poptergeist => &POPTERGEIST_SPEC,
            Toasted::PainPerdu => &PAIN_PERDU_SPEC,
            Toasted::StayPufft => &STAY_PUFFT_SPEC,
        }
    }

    /// The sandwich two of him make. Stay Pufft fights alone and makes none.
    pub(crate) fn sandwich(self) -> Option<&'static SheetSpec> {
        match self {
            Toasted::SourDoom => Some(&SOUR_DOOM_SANDWICH),
            Toasted::Bagelgeist => Some(&BAGELGEIST_SANDWICH),
            Toasted::RyeIP => Some(&RYE_I_P_SANDWICH),
            Toasted::PlainWraith => Some(&PLAIN_WRAITH_SANDWICH),
            Toasted::Poptergeist => Some(&POPTERGEIST_SANDWICH),
            Toasted::PainPerdu => Some(&PAIN_PERDU_SANDWICH),
            Toasted::StayPufft => None,
        }
    }

    pub(crate) fn has_hurt_clip(self) -> bool {
        self == Toasted::SourDoom
    }

    /// The kind marching in classic formation `row`; a row past the roster is its last kind.
    #[cfg(test)]
    pub(crate) fn for_row(row: usize) -> Toasted {
        ROSTER[row.min(ROSTER.len() - 1)]
    }
}

// --- the heroes -------------------------------------------------------------------------

/// The two cannons: Wide defends solo and as player one, Narrow as player two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hero {
    Wide,
    Narrow,
}

/// What one hero is: the sheet and depth, the points of its cell its
/// shots leave from, and its life icon.
pub(crate) struct HeroSpec {
    pub(crate) sheet: &'static SheetSpec,
    pub(crate) depth: f32,
    /// The tip of the squirting jelly, in cell pixels, Y down, on the first `fire` frame,
    /// which is when a shot leaves.
    pub(crate) muzzle_in_cell: Vec2,
    /// The five drops of his shotgun.
    pub(crate) fan: &'static Fan,
    pub(crate) life_icon_clip: &'static str,
    pub(crate) name: &'static str,
}

const WIDE_SPEC: HeroSpec = HeroSpec {
    sheet: &WIDE, depth: WIDE_DEPTH, fan: &WIDE_FAN,
    muzzle_in_cell: Vec2::new(38.5, 2.0), life_icon_clip: LIFE_ICON_WIDE, name: "Wide",
};
const NARROW_SPEC: HeroSpec = HeroSpec {
    sheet: &NARROW, depth: NARROW_DEPTH, fan: &NARROW_FAN,
    muzzle_in_cell: Vec2::new(30.5, 18.0), life_icon_clip: LIFE_ICON_NARROW, name: "Narrow",
};

impl Hero {
    pub(crate) fn spec(self) -> &'static HeroSpec {
        match self {
            Hero::Wide => &WIDE_SPEC,
            Hero::Narrow => &NARROW_SPEC,
        }
    }

    /// Who defends as player `index`.
    pub(crate) fn for_player(index: usize) -> Hero {
        if index == 0 { Hero::Wide } else { Hero::Narrow }
    }

    /// Half the collision envelope's size.
    pub(crate) fn half_envelope(self) -> Vec2 {
        half_size(self.spec().sheet)
    }

    /// Where a shot leaves from, relative to the cannon's position (the envelope's
    /// centre), facing right; facing left mirrors its x.
    pub(crate) fn muzzle_offset(self) -> Vec2 {
        let spec = self.spec();
        let (top_left, bottom_right) = spec.sheet.bounds;
        let envelope_centre = (top_left + bottom_right) * 0.5;
        Vec2::new(
            spec.muzzle_in_cell.x - envelope_centre.x,
            envelope_centre.y - spec.muzzle_in_cell.y,
        )
    }
}

/// Half a sheet's measured box, in world units.
pub(crate) fn half_size(spec: &SheetSpec) -> Vec2 {
    (spec.bounds.1 - spec.bounds.0) * 0.5
}
