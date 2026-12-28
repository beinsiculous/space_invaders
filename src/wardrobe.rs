//! Jar silhouettes and shot rules belong to seats. Players supply spreads, lids and toppings.
use crate::art::{Hero, Spread};
use crate::types::{Sheets, SpaceInvadersGame};
use engine_core::{
    players::{GearSlot, Roster, Seat},
    players_menu::{
        matching_sheet, wear, Base, Choice, Entry, GearRules, ListedGear, ListedLayer, ListedLook, Preview, Slot, Wardrobe, WardrobeListing,
    },
    prelude::*,
};
use std::collections::HashMap;

const SPREADS: [Choice; 4] = [
    Choice::new("strawberry", "jar.strawberry", "Strawberry"),
    Choice::new("grape", "jar.grape", "Grape"),
    Choice::new("choco_nut", "jar.choco_nut", "Choco-nut"),
    Choice::new("peanut_butter", "jar.peanut_butter", "Peanut butter"),
];
const GEAR: [Choice; 4] = [
    Choice::new("gold", "jar.gold", "Gold lid"),
    Choice::new("gingham", "jar.gingham", "Gingham"),
    Choice::new("crown", "jar.crown", "Crown"),
    Choice::new("frosting", "jar.frosting", "Frosting"),
];
/// A lid screws onto the neck, and a topping goes on whatever is there, a lid or the open jar.
const SLOTS: [Slot; 2] = [
    Slot { worn_on: GearSlot::Neck, name: Choice::new("neck", "jar.lid", "Lid"), gear: &["gold", "gingham"] },
    Slot { worn_on: GearSlot::Head, name: Choice::new("head", "jar.topping", "Topping"), gear: &["crown", "frosting"] },
];
const RULES: GearRules = GearRules { slots: &SLOTS, clashes: &[] };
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
        || GEAR.iter().any(|lid| path.starts_with(&format!("sprites/ai_jar_{}_", lid.id))))
}

/// The heap of jelly on an open jar, which is gear like any lid. Bare, he wears it.
pub(crate) const OPEN: &str = "jelly";
/// Where a role's gear cell lies in his own: left, top, width, height, as `sculpt_jar.py` in
/// deion_assets bakes them.
pub(crate) const GEAR_CELLS: [(Hero, [f32; 4]); 2] = [(Hero::Wide, [2.0, 0.0, 56.0, 36.0]), (Hero::Narrow, [8.0, 8.0, 44.0, 32.0])];

fn gear_path(name: &str, role: usize) -> String {
    format!("sprites/ai_jar_{name}_{}_3d.png", ROLES[role])
}

/// The colours a gear sheet is drawn in, strawberry's, and the ones `spread` has in their place.
fn dyes(spread: Spread) -> Option<Vec<([u8; 3], [u8; 3])>> {
    Some(Spread::Strawberry.jelly()?.into_iter().zip(spread.jelly()?).collect())
}

/// A role's gear in the colours of `spread`.
fn gear(assets: &mut AssetManager, role: usize, body: &SpriteSheet, name: &str, spread: Spread) -> Option<WornSprite> {
    let (hero, [left, top, width, height]) = GEAR_CELLS[role];
    let path = gear_path(name, role);
    let sheet = match assets.load_dyed_sheet(&path, &dyes(spread)?) {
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

/// The part of a jar's cell he and his tallest topping stay within on the player screens, and the cell.
const JAR_IN_CELL: (Rect, Vec2) = (Rect { x: 9.0, y: 1.0, width: 46.0, height: 56.0 }, Vec2::splat(64.0));

pub(crate) struct Jar {
    pub(crate) spread: Spread,
    icons: [String; 2],
    bodies: [SpriteSheet; 2],
    /// What each role wears, in the order it is laid over him.
    pub(crate) gear: [WornSprites; 2],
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
        let cell = JAR_IN_CELL.1;
        preview.close_up(ui, JAR_IN_CELL.0, cell).draw_dressed(ui, &jar.bodies[index], &jar.gear[index], preview.pose.id, cell);
    }
}

/// The sheet of one jar without gear: `role` is the wide or the narrow silhouette.
fn body_sheet(role: &str, spread: &str) -> String {
    match (role, spread == SPREADS[0].id) {
        ("wide", true) => crate::art::WIDE.path.to_owned(),
        ("narrow", true) => crate::art::NARROW.path.to_owned(),
        _ => format!("sprites/ai_{spread}_{role}_3d.png"),
    }
}

fn spread_of(id: &str) -> Option<Spread> {
    Spread::ALL.into_iter().find(|spread| spread.id() == id)
}

/// Every spread, lid and topping, pictured on the first player's jar.
pub(crate) fn listing() -> WardrobeListing {
    let [left, top, ..] = GEAR_CELLS[0].1.map(|side| side as u32);
    let looks = SPREADS
        .iter()
        .filter_map(|choice| Some((choice, dyes(spread_of(choice.id)?)?)))
        .map(|(choice, dyes)| {
            let layer = |name| ListedLayer { sheet: gear_path(name, 0), corner: [left, top], dyes: dyes.clone() };
            ListedLook {
                choice: *choice,
                sheet: body_sheet("wide", choice.id),
                bare: Some(layer(OPEN)),
                usual: Vec::new(),
                gear: GEAR.iter().map(|gear| (*gear, ListedGear::Layer(layer(gear.id)))).collect(),
            }
        })
        .collect();
    WardrobeListing { looks, cells: WardrobeListing::one_cell(POSES[0].id), rules: RULES }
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
    let bases = SPREADS.map(|choice| Base { choice, gear: GEAR.to_vec() });
    // Every combination asks for the same few dyed sheets, and a dyed sheet is a new texture each time.
    let mut dyed: HashMap<(&str, String), Option<[WornSprite; 2]>> = HashMap::new();
    Wardrobe::load_with_rules(roster, bases, &POSES, RULES, |look| {
        let strawberry = look.base == SPREADS[0].id;
        let spread = spread_of(&look.base)?;
        let shot = if strawberry {
            sheets.wide_jet.clone()
        } else {
            variant(ctx.assets, &sheets.wide_jet, &format!("sprites/ai_{}_jet_16x16.png", look.base))?
        };
        let bodies = if strawberry {
            [sheets.wide.clone(), sheets.narrow.clone()]
        } else {
            [
                variant(ctx.assets, &sheets.wide, &body_sheet("wide", &look.base))?,
                variant(ctx.assets, &sheets.narrow, &body_sheet("narrow", &look.base))?,
            ]
        };
        let mut pieces: Vec<&str> = look.pieces().collect();
        // A life icon has room for the piece on top only.
        let suffix = pieces.last().map(|id| format!("_{id}")).unwrap_or_default();
        let icons = ROLES.map(|role| format!("{}_{role}{suffix}", look.base));
        if pieces.is_empty() {
            pieces.push(OPEN);
        }
        let worn: Vec<[WornSprite; 2]> = pieces
            .into_iter()
            .map(|piece| *dyed.entry((spread.id(), piece.to_owned())).or_insert_with(|| pair(ctx.assets, &bodies, piece, spread)))
            .collect::<Option<_>>()?;
        let gear = [0, 1].map(|role| worn.iter().map(|pair| pair[role]).collect());
        Some(Jar { spread, shot, icons, gear, bodies })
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
            let (current, worn, projectile) = if index == 0 {
                (&mut self.sheets.wide, &mut self.sheets.wide_gear, &mut self.sheets.wide_jet)
            } else {
                (&mut self.sheets.narrow, &mut self.sheets.narrow_gear, &mut self.sheets.narrow_jet)
            };
            current.clone_from(body);
            worn.clone_from(&jar.gear[index]);
            projectile.clone_from(&jar.shot);
            for entity in [player.entity, player.hurt_entity].into_iter().flatten() {
                if let Some(sprite) = ctx.world.get_mut::<Sprite>(entity) {
                    wear(sprite, body);
                }
                ctx.world.add_component(&entity, jar.gear[index].clone()).ok();
            }
        }
    }
}
