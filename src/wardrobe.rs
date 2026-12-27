//! Jar silhouettes and shot rules belong to seats. Players supply spreads and lids.
use crate::types::{GameMode, Sheets, SpaceInvadersGame};
use engine_core::{
    players::{Roster, Seat},
    players_menu::{matching_sheet, wear, Base, Choice, Entry, Preview, Wardrobe},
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
    let required = [crate::art::WIDE, crate::art::NARROW, crate::art::JET, crate::art::DROP];
    let required = required.iter().any(|spec| path.starts_with(spec.path.trim_end_matches("png")));
    !required && SPREADS.iter().any(|spread| path.starts_with(&format!("sprites/ai_{}_", spread.id)))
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
    let bases = SPREADS.map(|choice| Base {
        choice,
        gear: LIDS.to_vec(),
    });
    Wardrobe::load(roster, bases, &POSES, |look| {
        let strawberry = look.base == SPREADS[0].id;
        let filling = match look.base.as_str() {
            "grape" => crate::art::GRAPE,
            "choco_nut" => crate::art::CHOCO_NUT,
            "peanut_butter" => crate::art::PEANUT_BUTTER,
            _ => crate::art::STRAWBERRY,
        };
        let shots = if strawberry {
            [sheets.jet.clone(), sheets.drop.clone()]
        } else {
            [
                variant(ctx.assets, &sheets.jet, &format!("{}_jet_16x16", look.base))?,
                variant(ctx.assets, &sheets.drop, &format!("{}_drop_16x16", look.base))?,
            ]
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
                variant(ctx.assets, &sheets.wide, &format!("{}_3d", icons[0]))?,
                variant(ctx.assets, &sheets.narrow, &format!("{}_3d", icons[1]))?,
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
