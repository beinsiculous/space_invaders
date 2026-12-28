//! A player makes their character before their first match, through this game's own menus.
use super::*;
use crate::menu::{title_index, TitleItem};
use engine_core::{players::Roster, players_menu::Entry, test_support::{GameHarness, PhoneScreen}};
use std::path::PathBuf;
use KeyCode::{ArrowDown, Enter, Escape};

/// A folder of the test's own, gone when it ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("toast-busters-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    /// A title screen whose players are kept here.
    fn launch(&self) -> GameHarness<SpaceInvadersGame> {
        let mut harness = title_harness();
        harness.context(|game, ctx| {
            let players = Roster::at(self.0.join("players.json"));
            game.wardrobe = Some(crate::wardrobe::load(ctx, &game.sheets, players));
        });
        harness.step(FRAME, &[]);
        harness
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn choose_mode(harness: &mut GameHarness<SpaceInvadersGame>, item: TitleItem) {
    for _ in 0..title_index(item) {
        harness.tap(ArrowDown);
    }
    harness.tap(Enter);
    harness.tap(Enter);
}

fn asks(harness: &GameHarness<SpaceInvadersGame>) -> bool {
    harness.game().wardrobe.as_ref().unwrap().is_open()
}

#[test]
fn a_first_match_waits_for_the_creator_and_shows_what_was_made_there() {
    let folder = Folder::new("first-match");
    let mut harness = folder.launch();
    choose_mode(&mut harness, TitleItem::TwoPlayerCoop);
    assert!(asks(&harness));
    assert!(matches!(harness.game().state, GameState::ModeSelect { .. }));

    harness.choose_on_player_screen("Next");
    harness.choose_on_player_screen("Gold");
    // The big button alone gets through the rest of this player, and all of the next one.
    for _ in 0..4 {
        harness.tap(Enter);
    }
    assert!(asks(&harness), "the second player is asked too");
    for _ in 0..5 {
        assert!(asks(&harness));
        harness.tap(Enter);
    }
    assert!(!asks(&harness));
    assert!(matches!(harness.game().state, GameState::LevelCard { .. }));
    harness.tap(Enter);
    for label in ["P1", "P2", "P1 0", "P2 0"] {
        assert!(harness.draws_text(label), "{label}");
    }

    assert_eq!(harness.context(|_, ctx| ctx.identities.color(PlayerId::P1).id()), "gold");

    let mut again = folder.launch();
    choose_mode(&mut again, TitleItem::TwoPlayerCoop);
    assert!(!asks(&again), "saved players just load");
    assert!(matches!(again.game().state, GameState::LevelCard { .. }));
}

#[test]
fn a_finger_alone_gets_through_the_creator_on_a_phone_held_either_way() {
    for (screen, name) in [(PhoneScreen::Portrait, "portrait"), (PhoneScreen::Landscape, "landscape")] {
        let folder = Folder::new(name);
        let mut harness = folder.launch();
        harness.use_phone(screen);
        harness.steps(3, FRAME);
        let tap = |harness: &mut GameHarness<SpaceInvadersGame>, label: &str| {
            for _ in 0..3 {
                if harness.draws_text(label) {
                    break;
                }
                let next = harness.context(|_, ctx| {
                    Vec2::new(ctx.window_size.x, 0.) + Vec2::new(-32., 32.) * ctx.touch.menu_scale()
                });
                harness.tap_window(next);
                harness.steps(3, FRAME);
            }
            let row = harness.ui_commands().iter().find_map(|command| match command {
                DrawCommand::Text { data, .. } if data.text.trim_start_matches(['▶', '>', ' ']) == label => Some(data.position),
                _ => None,
            });
            harness.tap_window(row.unwrap_or_else(|| panic!("no row reads {label}")));
            harness.steps(3, FRAME);
        };
        tap(&mut harness, "1 Player");
        harness.tap_control(GameAction::Action1);
        harness.steps(3, FRAME);
        assert!(asks(&harness), "{screen:?}");
        for _ in 0..4 {
            tap(&mut harness, "Next");
        }
        tap(&mut harness, "Play");
        assert!(!asks(&harness));
        assert!(matches!(harness.game().state, GameState::LevelCard { .. }));
    }
}

#[test]
fn leaving_the_creator_returns_to_the_mode_list() {
    let folder = Folder::new("leaving");
    let mut harness = folder.launch();
    choose_mode(&mut harness, TitleItem::OnePlayer);
    assert!(asks(&harness));
    harness.tap(Escape);
    assert!(!asks(&harness));
    assert_eq!(harness.game().state, GameState::ModeSelect { selection: 0 });
}

#[test]
fn every_listed_outfit_can_be_put_on() {
    let listing = SpaceInvadersGame::default().list_wardrobe();
    assert_eq!(listing.looks.len(), 4);
    let mut harness = title_harness();
    harness.context(|game, ctx| assert!(game.wardrobe.as_mut().unwrap().open(ctx, Entry::Title)));
    harness.step(FRAME, &[]);
    harness.choose_on_player_screen("Continue");
    for look in &listing.looks {
        harness.choose_on_player_screen("Look");
        harness.choose_on_player_screen(look.choice.label);
        assert_eq!(look.gear.len(), 4);
        for (gear, _) in &look.gear {
            let slot = listing.rules.slots.iter().find(|slot| slot.gear.contains(&gear.id)).unwrap();
            harness.choose_on_player_screen(slot.name.label);
            harness.choose_on_player_screen(gear.label);
        }
    }
}

#[test]
fn the_second_jar_is_dressed_before_the_first_match_for_two() {
    let folder = Folder::new("second-jar");
    let mut game = folder.launch();
    choose_mode(&mut game, TitleItem::TwoPlayerCoop);
    for _ in 0..5 {
        assert!(asks(&game));
        game.tap(Enter);
    }
    for name in ["Look", "Grape", "Lid", "Gold lid", "Next", "Play"] {
        game.choose_on_player_screen(name);
    }
    assert!(!asks(&game));
    game.tap(Enter);
    assert_eq!(game.game().state, GameState::Playing);
    let jars = &game.game().sheets;
    assert_eq!(game.game().players.len(), 2);
    assert_eq!(jars.wide.path, "sprites/ai_strawberry_wide_3d.png");
    assert_eq!(jars.narrow.path, "sprites/ai_grape_narrow_3d.png");
    let actual = game.world().get::<Sprite>(cannon(&game, 1)).unwrap();
    assert_eq!(actual.texture_handle, jars.narrow.texture.id);
    let worn = |index| game.world().get::<WornSprites>(cannon(&game, index)).cloned().unwrap();
    assert_eq!((worn(0), worn(1)), (jars.wide_gear.clone(), jars.narrow_gear.clone()));
    let wardrobe = game.game().wardrobe.as_ref().unwrap();
    for (index, icon) in ["strawberry_wide", "grape_narrow_gold"].into_iter().enumerate() {
        assert_eq!(wardrobe.equipped(index).icon(index), icon);
        assert_eq!(worn(index), wardrobe.equipped(index).gear[index]);
    }
}
