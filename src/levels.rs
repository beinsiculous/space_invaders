//! Toast Busters' seven-level bread progression, chaos-tier toast shading, and
//! Poptergeist's pop-up bounce rule.

use engine_core::prelude::*;

use crate::art::Toasted;
use crate::constants::{DESCEND_STEP, FORMATION_COLUMNS, ROW_CELL_Y};

pub(crate) const LEVEL_WHITE_BREAD: usize = 0;
#[cfg(test)]
pub(crate) const LEVEL_RYE: usize = 1;
#[cfg(test)]
pub(crate) const LEVEL_SOURDOUGH: usize = 3;
#[cfg(test)]
pub(crate) const LEVEL_TOASTER_PASTRIES: usize = 4;
#[cfg(test)]
pub(crate) const LEVEL_STAY_PUFFT: usize = 6;
pub(crate) const LEVEL_COUNT: usize = 7;

/// Vertical pop-up height on Poptergeist's odd wall bounces.
pub(crate) const POPTERGEIST_POP_UP: f32 = 16.0;
/// Vertical drop on Poptergeist's even wall bounces (net -12 px per two-bounce cycle).
pub(crate) const POPTERGEIST_DROP: f32 = 28.0;

/// One stage in Toast Busters' seven-level run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LevelDef {
    pub(crate) number: usize,
    pub(crate) title: &'static str,
    pub(crate) tagline: &'static str,
    pub(crate) mechanic_hint: &'static str,
    pub(crate) kind: Toasted,
    pub(crate) rows: usize,
    pub(crate) columns: usize,
    pub(crate) march_speed_mult: f32,
    pub(crate) fire_rate_mult: f32,
    pub(crate) is_boss: bool,
}

pub(crate) const LEVELS: [LevelDef; LEVEL_COUNT] = [
    LevelDef {
        number: 1,
        title: "WHITE BREAD",
        tagline: "Who ya gonna call? TOAST BUSTERS!",
        mechanic_hint: "Plain Wraiths march in classic formation.",
        kind: Toasted::PlainWraith,
        rows: ROW_CELL_Y.len(),
        columns: FORMATION_COLUMNS,
        march_speed_mult: 1.0,
        fire_rate_mult: 1.0,
        is_boss: false,
    },
    LevelDef {
        number: 2,
        title: "RYE",
        tagline: "Awkward grain, in your neighborhood? Who ya gonna call?",
        mechanic_hint: "Rye.I.P. marches brisker across the counter.",
        kind: Toasted::RyeIP,
        rows: ROW_CELL_Y.len(),
        columns: FORMATION_COLUMNS,
        march_speed_mult: 1.1,
        fire_rate_mult: 1.05,
        is_boss: false,
    },
    LevelDef {
        number: 3,
        title: "BAGELS",
        tagline: "When someone asks you if you're a bagel, you say YES!",
        mechanic_hint: "Shots through a Bagelgeist's hole pass right through.",
        kind: Toasted::Bagelgeist,
        rows: ROW_CELL_Y.len(),
        columns: FORMATION_COLUMNS,
        march_speed_mult: 1.05,
        fire_rate_mult: 1.1,
        is_boss: false,
    },
    LevelDef {
        number: 4,
        title: "SOURDOUGH",
        tagline: "Listen... do you smell something?",
        mechanic_hint: "Sour-Doom tanks two hits before crumbling.",
        kind: Toasted::SourDoom,
        rows: ROW_CELL_Y.len(),
        columns: FORMATION_COLUMNS,
        march_speed_mult: 1.0,
        fire_rate_mult: 1.1,
        is_boss: false,
    },
    LevelDef {
        number: 5,
        title: "TOASTER PASTRIES",
        tagline: "We're bready to believe you.",
        mechanic_hint: "Poptergeists pop UP on alternate wall bounces.",
        kind: Toasted::Poptergeist,
        rows: ROW_CELL_Y.len(),
        columns: FORMATION_COLUMNS,
        march_speed_mult: 1.12,
        fire_rate_mult: 1.15,
        is_boss: false,
    },
    LevelDef {
        number: 6,
        title: "FRENCH TOAST",
        tagline: "We came, we saw, we buttered it.",
        mechanic_hint: "Pain Perdu takes two hits and rains heavy crumbs.",
        kind: Toasted::PainPerdu,
        rows: ROW_CELL_Y.len(),
        columns: FORMATION_COLUMNS,
        march_speed_mult: 1.15,
        fire_rate_mult: 1.2,
        is_boss: false,
    },
    LevelDef {
        number: 7,
        title: "STAY PUFFT",
        tagline: "Choose the form of the Destructor... a croissant.",
        mechanic_hint: "Dodge Stay Pufft's crumb spreads and bring down the finale!",
        kind: Toasted::StayPufft,
        rows: 1,
        columns: 1,
        march_speed_mult: 1.0,
        fire_rate_mult: 1.0,
        is_boss: true,
    },
];

pub(crate) fn level_def(index: usize) -> &'static LevelDef {
    &LEVELS[index.min(LEVEL_COUNT - 1)]
}

/// Runtime toast setting by chaos tier: golden as drawn in Normal, darkening through
/// toasted amber and dark crust to carbonized charcoal-brown in Insiculous.
pub(crate) fn toast_shade(mode: ChaosMode) -> Vec4 {
    match mode {
        ChaosMode::Normal => Vec4::ONE,
        ChaosMode::Insane => Vec4::new(0.92, 0.78, 0.56, 1.0),
        ChaosMode::Ridiculous => Vec4::new(0.72, 0.52, 0.36, 1.0),
        ChaosMode::Insiculous => Vec4::new(0.46, 0.38, 0.36, 1.0),
    }
}

/// Vertical formation offset after wall bounce `bounce_number` (1-based).
///
/// Ordinary breads always step down by `DESCEND_STEP`. Poptergeist springs UP on odd
/// bounces (clamped at `0.0` so the top row never enters the flyby lane) and drops
/// further on even bounces, keeping net progress downward. Returns `(new_offset_y, popped_up)`.
pub(crate) fn bounce_vertical_step(
    kind: Toasted,
    bounce_number: u32,
    current_offset_y: f32,
) -> (f32, bool) {
    if kind == Toasted::Poptergeist {
        if bounce_number % 2 == 1 {
            return ((current_offset_y + POPTERGEIST_POP_UP).min(0.0), true);
        }
        return (current_offset_y - POPTERGEIST_DROP, false);
    }
    (current_offset_y - DESCEND_STEP, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_levels_follow_settled_bread_order_and_finale() {
        let kinds: Vec<Toasted> = LEVELS.iter().map(|level| level.kind).collect();
        assert_eq!(
            kinds,
            vec![
                Toasted::PlainWraith,
                Toasted::RyeIP,
                Toasted::Bagelgeist,
                Toasted::SourDoom,
                Toasted::Poptergeist,
                Toasted::PainPerdu,
                Toasted::StayPufft,
            ]
        );
        for (index, level) in LEVELS.iter().enumerate() {
            assert_eq!(level.number, index + 1);
            assert!(!level.title.is_empty());
            assert!(!level.tagline.is_empty());
            assert!(!level.mechanic_hint.is_empty());
            assert_eq!(level.is_boss, index == LEVEL_STAY_PUFFT);
        }
    }

    #[test]
    fn toast_shade_darkens_monotonically_with_chaos_tier() {
        let shades = [
            toast_shade(ChaosMode::Normal),
            toast_shade(ChaosMode::Insane),
            toast_shade(ChaosMode::Ridiculous),
            toast_shade(ChaosMode::Insiculous),
        ];
        assert_eq!(shades[0], Vec4::ONE, "Normal draws golden as authored");
        let luminance = |color: Vec4| 0.299 * color.x + 0.587 * color.y + 0.114 * color.z;
        for pair in shades.windows(2) {
            assert!(
                luminance(pair[0]) > luminance(pair[1]),
                "toast gets darker as chaos climbs: {:?} vs {:?}",
                pair[0],
                pair[1]
            );
        }
    }

    #[test]
    fn poptergeist_pops_up_on_odd_bounces_clamped_below_lane_and_drifts_down_overall() {
        // First bounce from y=0 clamps at 0.0 while still signaling a pop-up jump.
        let (after_one, popped_one) = bounce_vertical_step(Toasted::Poptergeist, 1, 0.0);
        assert_eq!(after_one, 0.0);
        assert!(popped_one);

        // Second bounce drops by POPTERGEIST_DROP (-28).
        let (after_two, popped_two) = bounce_vertical_step(Toasted::Poptergeist, 2, after_one);
        assert_eq!(after_two, -28.0);
        assert!(!popped_two);

        // Third bounce pops up by +16 to -12 (net -12 below start).
        let (after_three, popped_three) = bounce_vertical_step(Toasted::Poptergeist, 3, after_two);
        assert_eq!(after_three, -12.0);
        assert!(popped_three);

        // Ordinary bread descends by DESCEND_STEP every bounce.
        assert_eq!(bounce_vertical_step(Toasted::PlainWraith, 1, 0.0), (-DESCEND_STEP, false));
    }
}
