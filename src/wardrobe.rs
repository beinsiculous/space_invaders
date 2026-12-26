//! Jar silhouettes and shot rules belong to seats. Players supply fruit and lids.
use crate::types::{GameMode, Sheets, SpaceInvadersGame};
use engine_core::{
    players::{Roster, Seat},
    players_menu::{matching_sheet, wear, Base, Choice, Entry, Preview, Wardrobe},
    prelude::*,
};

const FRUITS: [Choice; 2] = [
    Choice::new("strawberry", "jar.strawberry", "Strawberry"),
    Choice::new("grape", "jar.grape", "Grape"),
];
const LIDS: [Choice; 2] = [
    Choice::new("gold", "jar.gold", "Gold lid"),
    Choice::new("gingham", "jar.gingham", "Gingham"),
];
const POSES: [Choice; 4] = [
    Choice::new("idle", "jar.idle", "Idle"),
    Choice::new("walk", "jar.walk", "Move"),
    Choice::new("fire", "jar.fire", "Fire"),
    Choice::new("hurt", "jar.hurt", "Hurt"),
];

#[cfg(target_arch = "wasm32")]
pub(crate) fn optional_asset(path: &str) -> bool {
    path.starts_with("sprites/ai_grape_")
        || (path.starts_with("sprites/ai_strawberry_")
            && LIDS
                .iter()
                .any(|lid| path.contains(&format!("_{}.", lid.id))))
}

pub(crate) struct Jar {
    pub(crate) filling: Vec4,
    icons: [String; 2],
    bodies: [SpriteSheet; 2],
    shots: [SpriteSheet; 2],
}

fn variant(assets: &mut AssetManager, reference: &SpriteSheet, name: &str) -> Option<SpriteSheet> {
    let path = format!("sprites/ai_{name}.png");
    match assets.load_sprite_sheet(&path) {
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

pub(crate) fn load(ctx: &mut GameContext, sheets: &Sheets) -> Wardrobe<Jar> {
    let roster = if cfg!(any(test, feature = "editor")) || !ctx.settings.has_game_slot() {
        Roster::default()
    } else {
        Roster::for_game("toast-busters")
    };
    let grape_shots = variant(ctx.assets, &sheets.jet, "grape_jet_16x16")
        .zip(variant(ctx.assets, &sheets.drop, "grape_drop_16x16"))
        .map(|(jet, drop)| [jet, drop]);
    let bases = FRUITS.map(|choice| Base {
        choice,
        gear: LIDS.to_vec(),
    });
    Wardrobe::load(roster, bases, &POSES, |look| {
        let strawberry = look.base == FRUITS[0].id;
        let (filling, shots) = if strawberry {
            (
                crate::art::STRAWBERRY,
                [sheets.jet.clone(), sheets.drop.clone()],
            )
        } else {
            (crate::art::GRAPE, grape_shots.as_ref()?.clone())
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
                variant(ctx.assets, &sheets.wide, &icons[0])?,
                variant(ctx.assets, &sheets.narrow, &icons[1])?,
            ]
        };
        Some(Jar {
            filling,
            shots,
            icons,
            bodies,
        })
    })
    .expect("the required strawberry pair and its poses")
}

impl SpaceInvadersGame {
    pub(crate) fn open_players(&mut self, ctx: &mut GameContext, entry: Entry) {
        if let Some(wardrobe) = &mut self.wardrobe {
            wardrobe.open(ctx, entry);
        }
    }

    pub(crate) fn update_players(&mut self, ctx: &mut GameContext) -> bool {
        let Some(wardrobe) = self.wardrobe.as_mut() else {
            return false;
        };
        let update = wardrobe.update(ctx, [true, self.mode == GameMode::TwoPlayerCoop]);
        if update.refresh {
            self.refresh_actors(ctx);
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
            let shot = &jar.shots[index];
            let (current, projectile) = if index == 0 {
                (&mut self.sheets.wide, &mut self.sheets.jet)
            } else {
                (&mut self.sheets.narrow, &mut self.sheets.drop)
            };
            current.clone_from(body);
            projectile.clone_from(shot);
            for entity in [player.entity, player.hurt_entity].into_iter().flatten() {
                if let Some(sprite) = ctx.world.get_mut::<Sprite>(entity) {
                    wear(sprite, body);
                }
            }
        }
    }
}
