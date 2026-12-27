//! A player makes their character before their first match, through this game's own menus.
use super::*;
use crate::menu::{title_index, TitleItem};
use engine_core::{players::Roster, players_menu::Entry, test_support::{GameHarness, PhoneScreen}};
use std::path::PathBuf;
use KeyCode::{ArrowDown, ArrowRight, Backspace, Enter, Escape};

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

fn choose(harness: &mut GameHarness<SpaceInvadersGame>, label: &str) {
    for _ in 0..12 {
        if harness.draws_text(&format!(">  {label}")) {
            harness.tap(Enter);
            return;
        }
        harness.tap(ArrowDown);
    }
    panic!("no row reads {label}");
}

#[test]
fn a_first_match_waits_for_the_creator_and_shows_what_was_made_there() {
    let folder = Folder::new("first-match");
    let mut harness = folder.launch();
    choose_mode(&mut harness, TitleItem::TwoPlayerCoop);
    assert!(asks(&harness));
    assert!(matches!(harness.game().state, GameState::ModeSelect { .. }));

    choose(&mut harness, "Code   P1");
    for key in [Backspace, Backspace, ArrowDown, ArrowRight, ArrowDown, Enter] {
        harness.tap(key);
    }
    choose(&mut harness, "Use code");
    choose(&mut harness, "Play");
    assert!(asks(&harness), "the second player is asked too");
    choose(&mut harness, "Play");
    assert!(!asks(&harness));
    assert!(matches!(harness.game().state, GameState::LevelCard { .. }));
    harness.tap(Enter);
    for label in ["B", "P2", "B 0", "P2 0"] {
        assert!(harness.draws_text(label), "{label}");
    }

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
                if harness.draws_text(label) || harness.draws_text(&format!(">  {label}")) {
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
        tap(&mut harness, "Color   Green");
        assert!(harness.draws_text("<  Color   Gold  >"));
        tap(&mut harness, "Play");
        assert!(!asks(&harness));
        assert!(matches!(harness.game().state, GameState::LevelCard { .. }));
        assert_eq!(harness.context(|_, ctx| ctx.identities.color(PlayerId::P1).id()), "gold");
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
    harness.tap(ArrowDown);
    harness.tap(ArrowDown);
    harness.tap(ArrowDown);
    for look in &listing.looks {
        assert_eq!(look.gear.len(), 4);
        assert!(harness.draws_text(&format!("<  Look   {}  >", look.choice.label)));
        harness.tap(ArrowDown);
        for (gear, sheet) in &look.gear {
            harness.tap(ArrowRight);
            assert!(harness.draws_text(&format!("<  Gear   {}  >", gear.label)), "{sheet}");
        }
        harness.tap(ArrowRight);
        harness.tap(KeyCode::ArrowUp);
        harness.tap(ArrowRight);
    }
}
