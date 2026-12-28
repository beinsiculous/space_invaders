//! The art contract: every number `art.rs` and `constants.rs` measured from the synced
//! sheets is re-measured here from the PNGs themselves, and every clip the game types is
//! held against its sidecar. A redrawn sheet that moves a box, a muzzle, the hole or a
//! bunker slice fails here, not on the screen.

use std::collections::BTreeSet;

use engine_core::prelude::*;
use image::RgbaImage;

use crate::art::*;
use crate::constants::*;
use crate::spawning::{RAPID_POSES, SPREAD_POSES};
use crate::test_support::{asset_base, sidecar};
use crate::types::BunkerState;

/// The synced PNG behind `spec`, decoded.
fn pixels(spec: &SheetSpec) -> RgbaImage {
    let path = asset_base().join(spec.path);
    image::open(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display())).to_rgba8()
}

/// The frames `clips` play on `spec`'s sheet, from its sidecar.
fn frames(spec: &SheetSpec, clips: &[&str]) -> Vec<u32> {
    let sheet = sidecar(spec).sheet;
    clips.iter()
        .flat_map(|name| {
            let (_, clip) = sheet.clips.iter().find(|(clip_name, _)| clip_name == name)
                .unwrap_or_else(|| panic!("{} has no clip {name}", spec.path));
            clip.frame_indices.clone()
        })
        .collect()
}

/// The opaque box of `frame`, in cell pixels, bottom-right one past the last pixel.
fn frame_box(image: &RgbaImage, spec: &SheetSpec, frame: u32) -> Option<(Vec2, Vec2)> {
    let columns = image.width() / spec.cell.x as u32;
    let origin = (frame % columns * spec.cell.x as u32, frame / columns * spec.cell.y as u32);
    let mut found: Option<(Vec2, Vec2)> = None;
    for y in 0..spec.cell.y as u32 {
        for x in 0..spec.cell.x as u32 {
            if image.get_pixel(origin.0 + x, origin.1 + y)[3] == 0 {
                continue;
            }
            let (low, high) = (Vec2::new(x as f32, y as f32), Vec2::new(x as f32 + 1.0, y as f32 + 1.0));
            found = Some(found.map_or((low, high), |(min, max)| (min.min(low), max.max(high))));
        }
    }
    found
}

/// The union of the opaque boxes over `clips`.
fn measured(spec: &SheetSpec, clips: &[&str]) -> (Vec2, Vec2) {
    measured_in(&pixels(spec), spec, clips)
}

fn measured_in(image: &RgbaImage, spec: &SheetSpec, clips: &[&str]) -> (Vec2, Vec2) {
    frames(spec, clips).into_iter()
        .filter_map(|frame| frame_box(image, spec, frame))
        .reduce(|(min, max), (low, high)| (min.min(low), max.max(high)))
        .unwrap_or_else(|| panic!("{} draws nothing in {clips:?}", spec.path))
}

/// Every sheet the game draws, with the clips it types and which of them play once.
fn every_sheet() -> Vec<(&'static SheetSpec, Vec<&'static str>, Vec<&'static str>)> {
    vec![
        (&SOUR_DOOM, vec![MARCH, HURT], vec![HURT]),
        (&BAGELGEIST, vec![MARCH], vec![]),
        (&RYE_I_P, vec![MARCH], vec![]),
        (&PLAIN_WRAITH, vec![MARCH], vec![]),
        (&POPTERGEIST, vec![MARCH, JUMP], vec![JUMP]),
        (&PAIN_PERDU, vec![MARCH], vec![]),
        (&STAY_PUFFT, vec![MARCH, ATTACK], vec![]),
        (&SAUCER, vec![FLY], vec![]),
        (&ALA_MOAN, vec![MARCH, ATTACK], vec![]),
        (&BUTTER_STICK, vec![IDLE, WALK, CHEER, PATCH], vec![]),
        (&BUTTERKNIFE, vec![IDLE, WALK, CHEER, SWIPE], vec![SWIPE]),
        (&WIDE, vec![IDLE, WALK, FIRE, RAPID, SPREAD, HURT], vec![FIRE, SPREAD, HURT]),
        (&NARROW, vec![IDLE, WALK, FIRE, RAPID, SPREAD, HURT], vec![FIRE, SPREAD, HURT]),
        (&JET, vec![FLY], vec![]),
        (&BURNT_CRUMB, vec![FLY], vec![]),
        (&DRY_CRUMB, vec![FLY], vec![]),
        (&ICE_BURST, vec![BURST_HIT], vec![BURST_HIT]),
        (&BUTTER_SPLASH, vec![SPLAT], vec![SPLAT]),
        (&BUTTER_BUNKER, BUNKER_STATE_CLIPS.to_vec(), vec![]),
        (&COUNTERTOP, vec![], vec![]),
        (&LIFE_ICON, vec![LIFE_ICON_WIDE, LIFE_ICON_NARROW], vec![]),
    ]
}

#[test]
fn every_clip_the_game_types_is_declared_and_every_one_shot_plays_once() {
    for (spec, clips, one_shots) in every_sheet() {
        let sheet = sidecar(spec).sheet;
        for name in clips {
            let (_, clip) = sheet.clips.iter().find(|(clip_name, _)| clip_name == name)
                .unwrap_or_else(|| panic!("{} has no clip {name}", spec.path));
            assert_eq!(!clip.looping, one_shots.contains(&name), "{} {name}'s looping", spec.path);
        }
    }
}

#[test]
fn every_toasted_has_a_change_and_a_dance_in_every_spread() {
    let kinds = [&SOUR_DOOM, &BAGELGEIST, &RYE_I_P, &PLAIN_WRAITH, &POPTERGEIST, &PAIN_PERDU, &STAY_PUFFT, &ALA_MOAN];
    for spec in kinds {
        let sheet = sidecar(spec).sheet;
        for spread in Spread::ALL {
            let clip = |wanted: String| sheet.clips.iter().find(|(name, _)| *name == wanted)
                .unwrap_or_else(|| panic!("{} has no {wanted}", spec.path)).1.clone();
            let (saved, happy) = (clip(spread.saved_clip()), clip(spread.happy_clip()));
            assert!(!saved.looping && happy.looping, "{}", spec.path);
            let change = saved.frame_indices.len() as f32 / saved.fps;
            assert!((change - SAVED_CHANGE_SECONDS).abs() < 0.001, "{} changes in {change} s", spec.path);
        }
    }
}

#[test]
fn every_sandwich_starts_where_its_toasts_stand_and_joins_every_pair_before_it_pops() {
    let breads = [Toasted::SourDoom, Toasted::Bagelgeist, Toasted::RyeIP, Toasted::PlainWraith, Toasted::Poptergeist, Toasted::PainPerdu];
    for bread in breads {
        let (toast, spec) = (bread.spec().sheet, bread.sandwich().expect("a sandwich"));
        let sheet = sidecar(spec).sheet;
        for (index, left) in Spread::ALL.into_iter().enumerate() {
            for right in Spread::ALL.into_iter().skip(index) {
                let clip = |wanted: String| sheet.clips.iter().find(|(name, _)| *name == wanted)
                    .unwrap_or_else(|| panic!("{} has no {wanted}", spec.path)).1.clone();
                let (join, dance) = (clip(left.join_clip(right)), clip(left.sandwich_clip(right)));
                assert!(!join.looping && dance.looping, "{}", spec.path);
                assert!((join.frame_indices.len() as f32) / join.fps < SAVED_STAYS_SECONDS, "{}", spec.path);
            }
        }
        // `join_` opens on the two toasts as they are when they stop sliding: the box of that frame
        // is one toast's either side, `SANDWICH_APART` from the middle.
        let first = |spec: &SheetSpec, clip: &str| {
            let frame = frames(spec, &[clip])[0];
            frame_box(&pixels(spec), spec, frame).expect("a drawn frame")
        };
        let one = first(toast, "happy_strawberry");
        let pair = first(spec, "join_strawberry_strawberry");
        let aside = Vec2::new(toast.cell.x / 2.0, 0.0);
        let (low, high) = (one.0 + aside - Vec2::X * SANDWICH_APART, one.1 + aside + Vec2::X * SANDWICH_APART);
        assert!((pair.0 - low).abs().max_element() <= 1.0 && (pair.1 - high).abs().max_element() <= 1.0, "{}: {pair:?}, not {low} {high}", spec.path);
    }
    assert!(Toasted::StayPufft.sandwich().is_none());
}

#[test]
fn the_pals_are_timed_by_their_clips_and_stand_on_the_bunkers_line() {
    let seconds = |spec: &SheetSpec, clip: &str| {
        let sheet = sidecar(spec).sheet;
        let clip = sheet.clips.iter().find(|(name, _)| name == clip).expect("a clip").1.clone();
        clip.frame_indices.len() as f32 / clip.fps
    };
    assert!((seconds(&BUTTER_STICK, PATCH) - PATCH_SECONDS).abs() < 0.001);
    assert!((seconds(&BUTTERKNIFE, SWIPE) - SWIPE_SECONDS).abs() < 0.001);
    for spec in [&BUTTER_STICK, &BUTTERKNIFE] {
        let (_, high) = measured(spec, &[IDLE]);
        assert_eq!(PALS_CELL_Y + spec.cell.y / 2.0 - high.y, BUNKER_CELL_Y - BUNKER_CELL.y / 2.0, "{} stands where they do", spec.path);
    }
    // The butter in the stick's hand meets the bunker he works on, and the knife's tip is where
    // the lunge puts it.
    let (_, hand) = measured(&BUTTER_STICK, &[PATCH]);
    let reach = hand.x - BUTTER_STICK.cell.x / 2.0;
    // Drawn columns of the whole bunker in the middle of its cell, where his hand is.
    let bunker = pixels(&BUTTER_BUNKER);
    let row = BUNKER_CELL.y as u32 / 2;
    let edge = (0..BUNKER_CELL.x as u32).filter(|&x| bunker.get_pixel(x, row).0[3] > 0).max().expect("butter") as f32 + 1.0;
    let gap = STICK_WORK_REACH - reach - (edge - BUNKER_CELL.x / 2.0);
    assert!((-4.0..=1.0).contains(&gap), "{gap} px between the butter in his hand and the bunker");
    let (_, tip) = frame_box(&pixels(&BUTTERKNIFE), &BUTTERKNIFE, frames(&BUTTERKNIFE, &[SWIPE])[8]).expect("drawn");
    assert!((tip.x - BUTTERKNIFE.cell.x / 2.0 - SWIPE_TIP_X).abs() <= 3.0, "{tip}");
    let (top, _) = frame_box(&pixels(&BUTTERKNIFE), &BUTTERKNIFE, frames(&BUTTERKNIFE, &[SWIPE])[8]).expect("drawn");
    assert!((BUTTERKNIFE.cell.y / 2.0 - top.y - SWIPE_TIP_Y).abs() <= 3.0, "{top}");
}

#[test]
fn every_sheet_is_measured_inside_its_own_cell_and_cut_by_it() {
    for (spec, _, _) in every_sheet() {
        assert!(spec.is_within_cell(), "{}", spec.path);
        let image = pixels(spec);
        let grid = sidecar(spec).sheet.grid;
        assert_eq!(
            (image.width(), image.height()),
            (grid.cols * spec.cell.x as u32, grid.rows * spec.cell.y as u32),
            "{}'s cell", spec.path,
        );
    }
}

#[test]
fn every_measured_box_is_the_union_of_the_frames_its_subject_plays() {
    for (spec, clips) in [
        (&SOUR_DOOM, &[MARCH][..]),
        (&BAGELGEIST, &[MARCH]),
        (&RYE_I_P, &[MARCH]),
        (&PLAIN_WRAITH, &[MARCH]),
        (&POPTERGEIST, &[MARCH]),
        (&PAIN_PERDU, &[MARCH]),
        (&STAY_PUFFT, &[MARCH, ATTACK]),
        (&SAUCER, &[FLY]),
        (&ALA_MOAN, &[MARCH, ATTACK]),
        (&JET, &[FLY]),
        (&BURNT_CRUMB, &[FLY]),
        (&DRY_CRUMB, &[FLY]),
    ] {
        assert_eq!(measured(spec, clips), spec.bounds, "{} over {clips:?}", spec.path);
    }
}

/// The first opaque row of `column` in `frame`, in cell pixels.
fn top_of_column(image: &RgbaImage, spec: &SheetSpec, frame: u32, column: u32) -> Option<u32> {
    let columns = image.width() / spec.cell.x as u32;
    let origin = (frame % columns * spec.cell.x as u32, frame / columns * spec.cell.y as u32);
    (0..spec.cell.y as u32).find(|row| image.get_pixel(origin.0 + column, origin.1 + row)[3] != 0)
}

#[test]
fn bagelgeists_hole_is_clear_in_every_march_frame() {
    let image = pixels(&BAGELGEIST);
    let (first, past_last) = BAGELGEIST_HOLE_COLUMNS;
    for frame in frames(&BAGELGEIST, &[MARCH]) {
        let origin_x = frame % (image.width() / 64) * 64;
        let origin_y = frame / (image.width() / 64) * 64;
        let opaque = |x: u32, y: u32| image.get_pixel(origin_x + x, origin_y + y)[3] != 0;
        let ringed = (0..64).any(|y| {
            (first as u32..past_last as u32).all(|x| !opaque(x, y))
                && (0..first as u32).any(|x| opaque(x, y))
                && (past_last as u32..64).any(|x| opaque(x, y))
        });
        assert!(ringed, "frame {frame} has no row of ring with x {first}–{} clear", past_last - 1.0);
    }
}

#[test]
fn the_bunker_slice_table_is_the_sheets_own_pixels() {
    let image = pixels(&BUTTER_BUNKER);
    for state in [BunkerState::Intact, BunkerState::Damaged, BunkerState::Critical, BunkerState::Melted] {
        let frame = frames(&BUTTER_BUNKER, &[state.clip()])[0];
        let origin_x = frame * BUNKER_CELL.x as u32;
        for (row, expected_row) in BUNKER_SLICE_OPAQUE[state.index()].iter().enumerate() {
            for (column, &expected) in expected_row.iter().enumerate() {
                let count = (0..16)
                    .flat_map(|y| (0..16).map(move |x| (x, y)))
                    .filter(|&(x, y)| {
                        image.get_pixel(origin_x + column as u32 * 16 + x, row as u32 * 16 + y)[3] != 0
                    })
                    .count() as u32;
                assert_eq!(count, expected, "{state:?} r{row} c{column}");
            }
        }
    }
}

#[test]
fn each_sheet_draws_at_one_depth_nested_from_the_counter_up_under_the_particles() {
    let ladder = [
        COUNTERTOP_DEPTH, BUNKER_DEPTH, DRY_CRUMB_DEPTH, SAVED_DEPTH, PLAIN_WRAITH_DEPTH, RYE_I_P_DEPTH,
        BAGELGEIST_DEPTH, SOUR_DOOM_DEPTH, POPTERGEIST_DEPTH, PAIN_PERDU_DEPTH, STAY_PUFFT_DEPTH,
        SAUCER_DEPTH, BUTTER_STICK_DEPTH, BUTTERKNIFE_DEPTH, ALA_MOAN_DEPTH, WIDE_DEPTH, NARROW_DEPTH,
        JET_DEPTH, BURNT_CRUMB_DEPTH, ICE_BURST_DEPTH,
        BUTTER_SPLASH_DEPTH,
    ];
    assert!(ladder.windows(2).all(|pair| pair[0] < pair[1]), "the ladder rises, one depth per sheet");
    let distinct: BTreeSet<i32> = ladder.iter().map(|depth| (depth * 100.0) as i32).collect();
    assert_eq!(distinct.len(), ladder.len());
    assert!(ladder.iter().all(|&depth| depth < 0.5), "every sheet under the engine's particles");
    for kind in ROSTER {
        assert!(DRY_CRUMB_DEPTH < kind.spec().depth, "dry crumbs fall behind the formation");
    }
}

/// Every jar the Players menu offers: its look, as the life icons name it, and its hero.
fn jars() -> Vec<(String, Hero)> {
    let mut jars = Vec::new();
    for spread in ["strawberry", "grape", "choco_nut", "peanut_butter"] {
        for (role, hero) in [("wide", Hero::Wide), ("narrow", Hero::Narrow)] {
            for lid in ["", "_gold", "_gingham", "_crown", "_frosting"] {
                jars.push((format!("{spread}_{role}{lid}"), hero));
            }
        }
    }
    jars
}

/// A look as the game draws it: his spread's jar with the gear, in his colours, laid over every cell.
fn dressed(look: &str, hero: Hero) -> (SheetSpec, RgbaImage) {
    use crate::wardrobe::{GEAR_CELLS, OPEN};
    let role = if hero == Hero::Wide { "_wide" } else { "_narrow" };
    let (id, lid) = look.split_once(role).expect("a role");
    let path = |name: String| -> &'static str { Box::leak(format!("sprites/ai_{name}_3d.png").into_boxed_str()) };
    let jar = SheetSpec { path: path(format!("{id}{role}")), ..*hero.spec().sheet };
    let lid = lid.strip_prefix('_').unwrap_or(OPEN);
    let [left, top, width, height] = GEAR_CELLS.into_iter().find(|(each, _)| *each == hero).expect("a role").1;
    let gear = SheetSpec { path: path(format!("jar_{lid}{role}")), cell: Vec2::new(width, height), ..jar };
    let (worn, own) = (sidecar(&gear).sheet, sidecar(&jar).sheet);
    assert_eq!(worn.clips, own.clips, "{look}'s gear and his jar");
    let spread = Spread::ALL.into_iter().find(|spread| spread.id() == id).expect("a spread");
    let dyes: Vec<_> = Spread::Strawberry.jelly().expect("drawn").into_iter().zip(spread.jelly().expect("a jar's")).collect();
    let (mut image, layer) = (pixels(&jar), pixels(&gear));
    assert_eq!((layer.width(), layer.height()), (worn.grid.cols * width as u32, worn.grid.rows * height as u32), "{}'s cell", gear.path);
    for (x, y, pixel) in layer.enumerate_pixels().filter(|(_, _, pixel)| pixel[3] != 0) {
        let cell = y / height as u32 * worn.grid.cols + x / width as u32;
        let (column, row) = (cell % own.grid.cols, cell / own.grid.cols);
        let [red, green, blue, alpha] = pixel.0;
        let rgb = dyes.iter().find(|(drawn, _)| *drawn == [red, green, blue]).map_or([red, green, blue], |(_, dyed)| *dyed);
        image.put_pixel(column * 64 + left as u32 + x % width as u32, row * 64 + top as u32 + y % height as u32, image::Rgba([rgb[0], rgb[1], rgb[2], alpha]));
    }
    (jar, image)
}

/// The jelly the lids are dyed to match is the jelly he is drawn with.
#[test]
fn every_jars_jelly_is_drawn_in_the_colours_his_gear_is_dyed() {
    for spread in Spread::ALL {
        let Some(jelly) = spread.jelly() else { continue };
        let brightness = jelly.map(|[red, green, blue]| 2 * u32::from(red) + 5 * u32::from(green) + u32::from(blue));
        assert!(brightness.is_sorted_by(|darker, lighter| darker < lighter), "{spread:?} runs dark, main, light");
        for hero in [Hero::Wide, Hero::Narrow] {
            let role = if hero == Hero::Wide { "wide" } else { "narrow" };
            let (jar, _) = dressed(&format!("{}_{role}", spread.id()), hero);
            let image = pixels(&jar);
            for colour in jelly {
                assert!(image.pixels().any(|pixel| pixel[3] != 0 && pixel.0[..3] == colour), "{} has no {colour:?}", jar.path);
            }
        }
    }
}

#[test]
fn a_special_cycle_shows_no_drops_of_its_own_and_plays_once() {
    let harness = crate::test_support::harness(crate::types::GameMode::TwoPlayerCoop, ChaosMode::Insane);
    let played = [(SPREAD, &SPREAD_POSES[..], 0.52), (RAPID, &RAPID_POSES[..], 0.24)];
    for player in &harness.game().players {
        let entity = player.entity.expect("a jar");
        let animation = harness.world().get::<SpriteAnimation>(entity).expect("a jar's animation");
        for (name, poses, seconds) in played {
            let source = frames(player.hero.spec().sheet, &[name]);
            let (_, clip) = animation.clips.iter().find(|(key, _)| key == name).expect("special clip");
            assert_eq!(source.len(), poses.len());
            assert_eq!(clip.frame_indices, poses.iter().map(|&pose| source[pose]).collect::<Vec<_>>());
            assert!(!clip.looping);
            assert!((poses.len() as f32 / clip.fps - seconds).abs() < 0.001);
        }
    }
    for (look, hero) in &jars() {
        let (jar, image) = dressed(look, *hero);
        let columns = image.width() / 64;
        for (name, poses, _) in played {
            let source = frames(&jar, &[name]);
            for &pose in poses {
                let (x, y) = (source[pose] % columns * 64, source[pose] / columns * 64);
                let drawn: Vec<bool> = (0..64).map(|row| (0..64).any(|column| image.get_pixel(x + column, y + row)[3] != 0)).collect();
                let starts = (0..64).filter(|&row| drawn[row] && (row == 0 || !drawn[row - 1])).count();
                assert_eq!(starts, 1, "{look}'s {name} pose {pose} floats jelly over the jar");
            }
        }
    }
}

#[test]
fn every_jar_fits_its_role_and_has_a_matching_life_and_release() {
    let icons = sidecar(&LIFE_ICON).sheet;
    let jars = jars();
    assert_eq!(icons.clips.len(), jars.len());
    let mut unions: [Option<(Vec2, Vec2)>; 2] = [None, None];
    for (look, hero) in &jars {
        let (_, icon) = icons.clips.iter().find(|(key, _)| key == look).expect("the matching icon");
        assert_eq!(icon.frame_indices.len(), 1);

        let reference = hero.spec().sheet;
        let (jar, image) = dressed(look, *hero);
        let (low, high) = measured_in(&image, &jar, &[IDLE, WALK, FIRE]);
        let union = &mut unions[usize::from(*hero == Hero::Narrow)];
        *union = Some(union.map_or((low, high), |(min, max)| (min.min(low), max.max(high))));

        let original = sidecar(reference).sheet;
        let candidate = sidecar(&jar).sheet;
        assert_eq!(candidate.grid, original.grid, "{look}");
        assert_eq!(candidate.clips, original.clips, "{look}");

        // A shot leaves as its clip opens, from the tip of the jelly in the air there.
        let muzzle = hero.spec().muzzle_in_cell;
        let opening = frames(&jar, &[FIRE])[0];
        assert_eq!(top_of_column(&image, &jar, opening, muzzle.x as u32), Some(muzzle.y as u32), "{look}");
        let rapid = frames(&jar, &[RAPID])[0];
        assert_eq!(top_of_column(&image, &jar, rapid, muzzle.x as u32), Some(muzzle.y as u32), "{look}");
        let spread = frames(&jar, &[SPREAD])[0];
        for (tip, _) in hero.spec().fan {
            assert_eq!(top_of_column(&image, &jar, spread, tip.x as u32), Some(tip.y as u32), "{look} at column {}", tip.x);
        }
    }
    for (union, spec) in unions.into_iter().zip([&WIDE, &NARROW]) {
        let (low, high) = union.expect("a jar of each role");
        let (top_left, bottom_right) = spec.bounds;
        assert_eq!((low.y, high), (top_left.y, bottom_right), "{}", spec.path);
        assert!((0.0..=1.0).contains(&(low.x - top_left.x)), "{}'s left side", spec.path);
    }
}

#[test]
fn every_spreads_jet_has_the_strawberry_ones_box_and_timing() {
    for spread in ["grape", "choco_nut", "peanut_butter"] {
        let path: &'static str = Box::leak(format!("sprites/ai_{spread}_jet_16x16.png").into_boxed_str());
        let jet = SheetSpec { path, ..JET };
        assert_eq!(measured(&jet, &[FLY]), JET.bounds, "{path}");
        assert_eq!(sidecar(&jet).sheet.clips, sidecar(&JET).sheet.clips, "{path}");
    }
}
