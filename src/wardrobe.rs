//! Jar silhouettes and shot rules belong to seats. Players supply spreads and lids.
use crate::art::{Hero, Spread};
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
const ROLES: [&str; 2] = ["wide", "narrow"];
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
    !required && (SPREADS.iter().any(|spread| path.starts_with(&format!("sprites/ai_{}_", spread.id)))
        || LIDS.iter().any(|lid| path.starts_with(&format!("sprites/ai_jar_{}_", lid.id))))
}

/// The heap of jelly on an open jar, which is gear like any lid.
pub(crate) const OPEN: &str = "jelly";
/// Where a role's gear cell lies in his own: left, top, width, height, as `sculpt_jar.py` in
/// deion_assets bakes them.
pub(crate) const GEAR_CELLS: [(Hero, [f32; 4]); 2] = [(Hero::Wide, [2.0, 0.0, 56.0, 36.0]), (Hero::Narrow, [8.0, 8.0, 44.0, 32.0])];

/// A role's gear in the colours of `spread`. Its sheet is drawn in strawberry.
fn gear(assets: &mut AssetManager, role: usize, body: &SpriteSheet, name: &str, spread: Spread) -> Option<WornSprite> {
    let (hero, [left, top, width, height]) = GEAR_CELLS[role];
    let path = format!("sprites/ai_jar_{name}_{}_3d.png", ROLES[role]);
    let dyes: Vec<_> = Spread::Strawberry.jelly()?.into_iter().zip(spread.jelly()?).collect();
    let sheet = match assets.load_dyed_sheet(&path, &dyes) {
        Ok(sheet) => sheet,
        Err(error) => {
            log::warn!("Cannot load optional jar gear {path}: {error}");
            return None;
        }
    };
    let size = (sheet.grid.cols * width as u32, sheet.grid.rows * height as u32);
    if sheet.clips != body.clips || assets.texture_size(sheet.texture) != Some(size) {
        log::warn!("Incompatible jar animation in {path}");
        assets.unload_texture(sheet.texture);
        return None;
    }
    let (cell, wearer) = (Vec2::new(width, height), hero.spec().sheet.cell);
    let middle = Vec2::new(left, top) + cell / 2.0 - wearer / 2.0;
    Some(WornSprite::new(sheet.texture.id, sheet.grid, cell, body.grid, wearer, Vec2::new(middle.x, -middle.y)))
}

/// Both roles' gear, or neither: a dyed texture has no owner but the look that holds it.
pub(crate) fn pair(assets: &mut AssetManager, bodies: &[SpriteSheet; 2], name: &str, spread: Spread) -> Option<[WornSprite; 2]> {
    let wide = gear(assets, 0, &bodies[0], name, spread)?;
    let narrow = gear(assets, 1, &bodies[1], name, spread);
    if narrow.is_none() {
        assets.unload_texture(TextureHandle { id: wide.texture_handle });
    }
    Some([wide, narrow?])
}

pub(crate) struct Jar {
    pub(crate) spread: Spread,
    icons: [String; 2],
    bodies: [SpriteSheet; 2],
    pub(crate) gear: [WornSprite; 2],
    shot: SpriteSheet,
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
        preview.draw_dressed(ui, &jar.bodies[index], Some(&jar.gear[index]), preview.pose.id, Vec2::splat(64.));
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
        let spread = Spread::ALL.into_iter().find(|spread| spread.id() == look.base)?;
        let shot = if strawberry {
            sheets.wide_jet.clone()
        } else {
            variant(ctx.assets, &sheets.wide_jet, &format!("{}_jet_16x16", look.base))?
        };
        let suffix = look
            .accessory
            .as_ref()
            .map(|id| format!("_{id}"))
            .unwrap_or_default();
        let icons = ROLES.map(|role| format!("{}_{role}{suffix}", look.base));
        let bodies = if strawberry {
            [sheets.wide.clone(), sheets.narrow.clone()]
        } else {
            [
                variant(ctx.assets, &sheets.wide, &format!("{}_wide_3d", look.base))?,
                variant(ctx.assets, &sheets.narrow, &format!("{}_narrow_3d", look.base))?,
            ]
        };
        let lid = look.accessory.as_deref().unwrap_or(OPEN);
        let gear = pair(ctx.assets, &bodies, lid, spread)?;
        Some(Jar {
            spread,
            shot,
            icons,
            gear,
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
            let (current, worn, projectile) = if index == 0 {
                (&mut self.sheets.wide, &mut self.sheets.wide_gear, &mut self.sheets.wide_jet)
            } else {
                (&mut self.sheets.narrow, &mut self.sheets.narrow_gear, &mut self.sheets.narrow_jet)
            };
            current.clone_from(body);
            *worn = Some(jar.gear[index]);
            projectile.clone_from(&jar.shot);
            for entity in [player.entity, player.hurt_entity].into_iter().flatten() {
                if let Some(sprite) = ctx.world.get_mut::<Sprite>(entity) {
                    wear(sprite, body);
                }
                ctx.world.add_component(&entity, jar.gear[index]).ok();
            }
        }
    }
}
