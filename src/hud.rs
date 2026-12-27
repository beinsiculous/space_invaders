//! The HUD band's map in 800 × 600 board coordinates. One layout maps its text
//! and life icons into the visible game area, independently of the world camera.
//!
//! Row one holds each score with its life icons and streak beside the chaos banner.
//! Row two holds the player names and the one centred transient. Every
//! slot is a box, so a test can hold the map: inside the band, clear of the flyby lane,
//! and no two labels that can show at once overlapping.

use engine_core::prelude::*;

use crate::constants::*;

/// A text slot in the band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    Score { player: usize },
    Streak { player: usize },
    Name { player: usize },
    Banner,
    Transient,
}

pub(crate) struct HudLayout {
    origin: Vec2,
    pub(crate) scale: f32,
}

impl HudLayout {
    pub(crate) fn for_view(view: Rect) -> Self {
        let size = Vec2::new(WIN_W, WIN_H);
        let scale = (view.width / size.x).min(view.height / size.y).clamp(0.0, 1.0);
        Self { origin: view.center() - size * (scale / 2.0), scale }
    }

    pub(crate) fn place(&self, bounds: Rect) -> Rect {
        Rect::from_pos_size(self.origin + bounds.position() * self.scale, bounds.size() * self.scale)
    }
}

/// Player `player`'s side of the band: player one's on the left, player two's on the
/// right.
fn is_right_side(player: usize) -> bool {
    player > 0
}

fn column_x(player: usize, margin: f32, width: f32) -> f32 {
    if is_right_side(player) {
        WIN_W - margin - width
    } else {
        margin
    }
}

fn row_rect(x: f32, width: f32, row: (f32, f32)) -> Rect {
    Rect::new(x, row.0, width, row.1 - row.0)
}

/// A slot's box in board space.
pub(crate) fn slot_box(slot: Slot) -> Rect {
    let side = |player, margin, width, row| row_rect(column_x(player, margin, width), width, row);
    match slot {
        Slot::Score { player } => side(player, HUD_TEXT_MARGIN, HUD_SCORE_WIDTH, HUD_ROW_ONE),
        Slot::Name { player } => {
            let width = (WIN_W - HUD_TRANSIENT_WIDTH) / 2.0 - HUD_TEXT_MARGIN - LIFE_ICON_GAP;
            side(player, HUD_TEXT_MARGIN, width, HUD_ROW_TWO)
        }
        Slot::Streak { player } => {
            let lives = STARTING_LIVES as f32 * (LIFE_ICON_SIZE + LIFE_ICON_GAP);
            let margin = HUD_TEXT_MARGIN + HUD_SCORE_WIDTH + lives + LIFE_ICON_GAP;
            let width = (WIN_W - HUD_BANNER_WIDTH) / 2.0 - margin - LIFE_ICON_GAP;
            side(player, margin, width, HUD_ROW_ONE)
        }
        Slot::Banner => row_rect((WIN_W - HUD_BANNER_WIDTH) / 2.0, HUD_BANNER_WIDTH, HUD_ROW_ONE),
        Slot::Transient => row_rect((WIN_W - HUD_TRANSIENT_WIDTH) / 2.0, HUD_TRANSIENT_WIDTH, HUD_ROW_TWO),
    }
}

/// How a slot's text aligns in its box: a right-side score reads toward the window's
/// edge.
pub(crate) fn slot_alignment(slot: Slot) -> TextAlign {
    match slot {
        Slot::Name { player } | Slot::Score { player } | Slot::Streak { player } if is_right_side(player) => TextAlign::Right,
        Slot::Name { .. } | Slot::Score { .. } | Slot::Streak { .. } => TextAlign::Left,
        Slot::Banner | Slot::Transient => TextAlign::Center,
    }
}

/// The score, streaks, names and transient all end above this row.
pub(crate) const HUD_BAND_HEIGHT: f32 = 45.0;

/// Both jars sit on the ground. Work in units of the projected gap below
/// the butter. At high zoom a jar may be taller than the editor panel, but
/// its lid can still have room for a number.
pub(crate) fn seat_markers(
    view: Rect,
    camera: &Camera,
    positions: [Option<Vec2>; 2],
) -> [Option<Rect>; 2] {
    use crate::art::Hero;
    let layout = HudLayout::for_view(view);
    let scale = camera.zoom.min(1.);
    if scale <= 0. || layout.scale == 0. {
        return [None; 2];
    }
    let top = layout.origin.y + HUD_BAND_HEIGHT * layout.scale;
    let field = Rect::from_min_max(Vec2::new(view.left(), top) / scale, view.max() / scale);
    let lid = camera.world_to_screen(Vec2::new(0., INVASION_Y)).y / scale;
    let ground = camera.world_to_screen(Vec2::new(0., GROUND_Y)).y / scale;
    let reach = Hero::Wide.half_envelope() * camera.zoom;
    let lids = positions.map(|player| {
        let center = camera.world_to_screen(player?);
        let jar = Rect::centered(center, reach * 2.);
        (jar.right() > view.left()
            && jar.left() < view.right()
            && jar.bottom() > top
            && jar.top() < view.bottom())
        .then_some(Vec2::new(center.x / scale, lid))
    });
    // Zero reach because the anchor is the top edge, not the center.
    engine_core::players_menu::markers::layout(field, lids, 0.).map(|label| {
        let mut plate = label?;
        if plate.bottom() > lid {
            // A pan has pushed the lid behind the score. Use the space
            // under the jar, or the last visible row for a tight crop.
            plate.y = (ground + 2.)
                .max(field.top())
                .min(field.bottom() - plate.height);
        }
        Some(Rect::from_pos_size(
            plate.position() * scale,
            plate.size() * scale,
        ))
    })
}

const LIFE_ICON_SIZE: f32 = 16.0;

/// Life icon `index`'s box in board space: beside its player's score, outward from the
/// banner — after player one's score, before player two's.
pub(crate) fn life_icon_box(player: usize, index: u32) -> Rect {
    let score = slot_box(Slot::Score { player });
    let step = LIFE_ICON_SIZE + LIFE_ICON_GAP;
    let x = if is_right_side(player) {
        score.x - LIFE_ICON_GAP - LIFE_ICON_SIZE - index as f32 * step
    } else {
        score.x + score.width + LIFE_ICON_GAP + index as f32 * step
    };
    let row_center = (HUD_ROW_ONE.0 + HUD_ROW_ONE.1) / 2.0;
    Rect::new(x, row_center - LIFE_ICON_SIZE / 2.0, LIFE_ICON_SIZE, LIFE_ICON_SIZE)
}

const PHONE_SCORE_WIDTH: f32 = 180.0;
const PHONE_ROW: (f32, f32) = (4.0, 40.0);

/// Wider single-row score box used when the playfield is scaled down on a phone,
/// staying strictly inside the 45 px HUD band above the saucer flyby lane.
pub(crate) fn phone_score_box(player: usize) -> Rect {
    row_rect(column_x(player, HUD_TEXT_MARGIN, PHONE_SCORE_WIDTH), PHONE_SCORE_WIDTH, PHONE_ROW)
}

pub(crate) fn phone_banner_box() -> Rect {
    row_rect((WIN_W - HUD_BANNER_WIDTH) / 2.0, HUD_BANNER_WIDTH, PHONE_ROW)
}

pub(crate) fn phone_life_icon_box(player: usize, index: u32) -> Rect {
    let score = phone_score_box(player);
    let icon_size = 20.0;
    let step = icon_size + LIFE_ICON_GAP;
    let x = if is_right_side(player) {
        score.x - LIFE_ICON_GAP - icon_size - index as f32 * step
    } else {
        score.x + score.width + LIFE_ICON_GAP + index as f32 * step
    };
    let row_center = (PHONE_ROW.0 + PHONE_ROW.1) / 2.0;
    Rect::new(x, row_center - icon_size / 2.0, icon_size, icon_size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::{SAUCER, half_size};
    use crate::types::GameMode;

    /// Every slot `mode` can show, solo or co-op.
    fn slots(mode: GameMode) -> Vec<Slot> {
        let mut slots = Vec::new();
        for player in 0..mode.player_count() {
            slots.push(Slot::Score { player });
            slots.push(Slot::Streak { player });
            slots.push(Slot::Name { player });
        }
        slots.push(Slot::Banner);
        slots.push(Slot::Transient);
        slots
    }

    fn overlaps(first: Rect, second: Rect) -> bool {
        first.left() < second.right()
            && second.left() < first.right()
            && first.top() < second.bottom()
            && second.top() < first.bottom()
    }

    fn every_box(mode: GameMode) -> Vec<(String, Rect)> {
        let mut boxes: Vec<(String, Rect)> =
            slots(mode).into_iter().map(|slot| (format!("{slot:?}"), slot_box(slot))).collect();
        for player in 0..mode.player_count() {
            for index in 0..STARTING_LIVES {
                boxes.push((format!("life {player} {index}"), life_icon_box(player, index)));
            }
        }
        boxes
    }

    #[test]
    fn every_hud_box_sits_inside_the_band_and_none_overlaps_another_solo_or_coop() {
        for mode in [GameMode::SinglePlayer, GameMode::TwoPlayerCoop] {
            let boxes = every_box(mode);
            for (name, bounds) in &boxes {
                assert!(bounds.top() >= 0.0 && bounds.bottom() <= HUD_BAND_HEIGHT, "{mode:?} {name} {bounds:?}");
                assert!(bounds.left() >= 0.0 && bounds.right() <= WIN_W, "{mode:?} {name} {bounds:?}");
            }
            for (index, (name, bounds)) in boxes.iter().enumerate() {
                for (other_name, other) in &boxes[index + 1..] {
                    assert!(!overlaps(*bounds, *other), "{mode:?}: {name} overlaps {other_name}");
                }
            }
        }
    }

    #[test]
    fn crossing_jars_keep_distinct_markers_in_their_own_order_even_at_the_edges() {
        use crate::art::Hero;
        let wide_limit = cannon_max_x(Hero::Wide);
        let narrow_limit = cannon_max_x(Hero::Narrow);
        for wide in [-wide_limit, 0.0, wide_limit] {
            for offset in [-40.0, -10.0, 0.0, 10.0, 40.0] {
                let narrow = (wide + offset).clamp(-narrow_limit, narrow_limit);
                let view = Rect::new(0., 0., WIN_W, WIN_H);
                let camera = Camera::new(Vec2::ZERO, view.size());
                let jars = [
                    Some(Vec2::new(wide, cannon_y(Hero::Wide))),
                    Some(Vec2::new(narrow, cannon_y(Hero::Narrow))),
                ];
                let [first, second] = seat_markers(view, &camera, jars).map(Option::unwrap);
                assert!(!overlaps(first, second));
                assert_eq!(first.left() < second.left(), wide <= narrow);
                for marker in [first, second] {
                    assert!(marker.left() >= 0.0 && marker.right() <= WIN_W);
                    assert!(marker.top() > WIN_H / 2.0 - BUNKER_CELL_Y + 24.0);
                    assert!(marker.bottom() < WIN_H / 2.0 - INVASION_Y);
                }
            }
        }
    }

    #[test]
    fn a_docked_camera_tracks_the_jar_and_omits_missing_or_offscreen_actors() {
        use crate::art::Hero;
        let view = Rect::new(120., 100., 680., 440.);
        let camera = Camera::new(Vec2::new(-80., -170.), Vec2::new(960., 620.)).with_zoom(1.5);
        let first = Vec2::new(-120., cannon_y(Hero::Wide));
        let far = Vec2::new(340., cannon_y(Hero::Narrow));
        for second in [None, Some(far)] {
            let [wide, narrow] = seat_markers(view, &camera, [Some(first), second]);
            assert!(narrow.is_none());
            let plate = wide.unwrap();
            let lid = camera.world_to_screen(Vec2::new(first.x, INVASION_Y));
            assert_eq!(plate.center().x, lid.x);
            assert_eq!(plate.bottom(), lid.y - 2.);
        }
    }

    #[test]
    fn the_plate_fits_between_the_projected_butter_and_lid_at_small_scales() {
        use crate::art::Hero;
        let view = Rect::new(0., 0., WIN_W, WIN_H);
        let first = Vec2::new(0., cannon_y(Hero::Wide));
        for zoom in [0.25, 0.5, 0.7, 1.] {
            let camera = Camera::new(Vec2::ZERO, view.size()).with_zoom(zoom);
            let plates = seat_markers(view, &camera, [Some(first); 2]).map(Option::unwrap);
            let bottom = BUNKER_CELL_Y - crate::art::BUNKER_CELL.y / 2.;
            let butter = camera.world_to_screen(Vec2::new(0., bottom));
            let lid = camera.world_to_screen(Vec2::new(0., INVASION_Y));
            assert!(!overlaps(plates[0], plates[1]));
            for plate in plates {
                assert!(plate.top() > butter.y && plate.bottom() < lid.y);
            }
        }
    }

    #[test]
    fn a_short_editor_panel_keeps_both_numbers_clear_of_the_score_at_high_zoom_and_after_panning() {
        use crate::art::Hero;
        let view = Rect::new(120., 100., 680., 440.);
        let layout = HudLayout::for_view(view);
        let top = layout.origin.y + HUD_BAND_HEIGHT * layout.scale;
        for (zoom, center_y) in [(10., 360.), (8., 350.), (1., 60.)] {
            let position = Vec2::new(0., cannon_y(Hero::Wide));
            let pan = (center_y - view.height * 0.5) / zoom;
            let camera = Camera::new(position + Vec2::Y * pan, view.center() * 2.).with_zoom(zoom);
            let plates = seat_markers(view, &camera, [Some(position); 2]).map(Option::unwrap);
            assert!(!overlaps(plates[0], plates[1]));
            let lid = camera.world_to_screen(Vec2::new(0., INVASION_Y));
            let base = camera.world_to_screen(Vec2::new(0., GROUND_Y));
            for plate in plates {
                assert!(
                    plate.top() >= top && plate.bottom() <= view.bottom(),
                    "{plate:?}"
                );
                assert!(plate.bottom() < lid.y || plate.top() > base.y);
            }
        }
    }

    #[test]
    fn the_band_ends_above_the_flyby_lane() {
        let saucer_top = SAUCER.position_for_cell(Vec2::new(0.0, FLYBY_CELL_Y)).y + half_size(&SAUCER).y;
        assert!(saucer_top <= WIN_H / 2.0 - HUD_BAND_HEIGHT, "the saucer reaches {saucer_top}");
    }

}
