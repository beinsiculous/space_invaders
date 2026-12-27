//! Jar silhouettes and shot rules belong to seats. Players supply spreads and lids.
use crate::art::Spread;
use crate::types::{Sheets, SpaceInvadersGame};
use engine_core::{
    players::{Roster, Seat},
    players_menu::{matching_sheet, wear, Base, Choice, Entry, ListedLook, Preview, Wardrobe, WardrobeListing},
    prelude::*,
};

const SPREADS: [Choice; 4] = [
    Choice::new("strawberry", "jar.strawberry", "Strawberry"),
    Choice::new("grape", "jar.grape", "Grape"),
    Choice::new("choco_nut", "jar.choco_nut", "Choco-nut"),
    Choice::new("peanut_butter", "jar.peanut_butter", "Peanut butter"),
];
const LIDS: [Choice; 4] = [
    Choice::new("gold", "jar.gold", "Gold lid"),
    Choice::new("gingham", "jar.gingham", "Gingham"),
    Choice::new("crown", "jar.crown", "Crown"),
    Choice::new("frosting", "jar.frosting", "Frosting"),
];
const POSES: [Choice; 4] = [
    Choice::new("idle", "jar.idle", "Idle"),
    Choice::new("walk", "jar.walk", "Move"),
    Choice::new("fire", "jar.fire", "Fire"),
    Choice::new("hurt", "jar.hurt", "Hurt"),
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn optional_asset(path: &str) -> bool {
    let required = [crate::art::WIDE, crate::art::NARROW, crate::art::JET];
    let required = required.iter().any(|spec| path.starts_with(spec.path.trim_end_matches("png")));
    !required && SPREADS.iter().any(|spread| path.starts_with(&format!("sprites/ai_{}_", spread.id)))
}

pub(crate) struct Jar {
    pub(crate) spread: Spread,
    icons: [String; 2],
    bodies: [SpriteSheet; 2],
    shot: SpriteSheet,
}

fn variant(assets: &mut AssetManager, reference: &SpriteSheet, path: &str) -> Option<SpriteSheet> {
    match assets.load_sprite_sheet(path) {
        Ok(sheet) if matching_sheet(assets, reference, &sheet) => Some(sheet),
        Ok(_) => {
            log::warn!("Incompatible jar animation in {path}");
            None
        }
        Err(error) => {
            log::warn!("Cannot load optional jar sheet {path}: {error}");
            None
        }
    }
}

impl Jar {
    pub(crate) fn icon(&self, index: usize) -> &str {
        &self.icons[index]
    }

    pub(crate) fn preview(ui: &mut UIContext, preview: Preview<'_>, jar: &Self) {
        let index = usize::from(preview.seat == Seat::Two);
        preview.draw(ui, &jar.bodies[index], preview.pose.id, Vec2::splat(64.));
    }
}

/// The sheet of one jar: `role` is the wide or the narrow silhouette.
fn jar_sheet(role: &str, spread: &str, lid: Option<&str>) -> String {
    match (role, spread == SPREADS[0].id, lid) {
        ("wide", true, None) => crate::art::WIDE.path.to_owned(),
        ("narrow", true, None) => crate::art::NARROW.path.to_owned(),
        (_, _, Some(lid)) => format!("sprites/ai_{spread}_{role}_{lid}_3d.png"),
        (_, _, None) => format!("sprites/ai_{spread}_{role}_3d.png"),
    }
}

/// Every spread and lid, pictured on the first player's jar.
pub(crate) fn listing() -> WardrobeListing {
    let looks = SPREADS
        .iter()
        .map(|spread| ListedLook {
            choice: *spread,
            sheet: jar_sheet("wide", spread.id, None),
            gear: LIDS.iter().map(|lid| (*lid, jar_sheet("wide", spread.id, Some(lid.id)))).collect(),
        })
        .collect();
    WardrobeListing { looks, clip: POSES[0].id.to_owned() }
}

/// The players saved on this machine. A test and the editor start with none and keep none.
pub(crate) fn saved_players(ctx: &GameContext) -> Roster {
    if cfg!(any(test, feature = "editor")) || !ctx.settings.has_game_slot() {
        Roster::default()
    } else {
        Roster::for_player_profiles("toast-busters")
    }
}

pub(crate) fn load(ctx: &mut GameContext, sheets: &Sheets, roster: Roster) -> Wardrobe<Jar> {
    let bases = SPREADS.map(|choice| Base {
        choice,
        gear: LIDS.to_vec(),
    });
    Wardrobe::load(roster, bases, &POSES, |look| {
        let strawberry = look.base == SPREADS[0].id;
        let spread = Spread::ALL.into_iter().find(|spread| spread.id() == look.base)?;
        let shot = if strawberry {
            sheets.wide_jet.clone()
        } else {
            variant(ctx.assets, &sheets.wide_jet, &format!("sprites/ai_{}_jet_16x16.png", look.base))?
        };
        let suffix = look
            .accessory
            .as_ref()
            .map(|id| format!("_{id}"))
            .unwrap_or_default();
        let icons = ["wide", "narrow"].map(|role| format!("{}_{role}{suffix}", look.base));
        let bodies = if strawberry && look.accessory.is_none() {
            [sheets.wide.clone(), sheets.narrow.clone()]
        } else {
            [
                variant(ctx.assets, &sheets.wide, &jar_sheet("wide", &look.base, look.accessory.as_deref()))?,
                variant(ctx.assets, &sheets.narrow, &jar_sheet("narrow", &look.base, look.accessory.as_deref()))?,
            ]
        };
        Some(Jar {
            spread,
            shot,
            icons,
            bodies,
        })
    })
    .expect("the required strawberry pair and its poses")
    .with_codes()
}

impl SpaceInvadersGame {
    pub(crate) fn open_players(&mut self, ctx: &mut GameContext, entry: Entry) {
        if let Some(wardrobe) = &mut self.wardrobe {
            wardrobe.open(ctx, entry);
        }
    }

    /// Start the chosen mode, first asking whoever has no code or color yet.
    pub(crate) fn start_when_players_are_ready(&mut self, ctx: &mut GameContext) {
        let humans = self.mode.humans();
        if self.wardrobe.as_mut().is_none_or(|wardrobe| wardrobe.ready_to_play(ctx, humans)) {
            self.start_game(ctx);
        }
    }

    pub(crate) fn update_players(&mut self, ctx: &mut GameContext) -> bool {
        let Some(wardrobe) = self.wardrobe.as_mut() else {
            return false;
        };
        let update = wardrobe.update(ctx, self.mode.humans());
        if update.refresh {
            self.refresh_actors(ctx);
        }
        if update.begin {
            self.start_game(ctx);
        }
        update.consumed
    }

    pub(crate) fn refresh_actors(&mut self, ctx: &mut GameContext) {
        let Some(wardrobe) = &self.wardrobe else {
            return;
        };
        for (index, player) in self.players.iter().enumerate() {
            let jar = wardrobe.equipped(index);
            let body = &jar.bodies[index];
            let (current, projectile) = if index == 0 {
                (&mut self.sheets.wide, &mut self.sheets.wide_jet)
            } else {
                (&mut self.sheets.narrow, &mut self.sheets.narrow_jet)
            };
            current.clone_from(body);
            projectile.clone_from(&jar.shot);
            for entity in [player.entity, player.hurt_entity].into_iter().flatten() {
                if let Some(sprite) = ctx.world.get_mut::<Sprite>(entity) {
                    wear(sprite, body);
                }
            }
        }
    }
}
