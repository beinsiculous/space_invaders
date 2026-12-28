use engine_core::prelude::*;

use crate::art::{Hero, Spread, Toasted, BUNKER_STATE_CLIPS};
use crate::constants::{BUNKER_COUNT, BUNKER_STATE_DAMAGE, STARTING_LIVES};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum GameState {
    TitleScreen { selection: u8 },
    ModeSelect { selection: u8 },
    Achievements,
    LevelCard { seconds_left: f32 },
    Playing,
    GameOver { won: bool },
}

/// How many cannons defend the counter: Wide alone, or Wide and Narrow sharing the
/// formation but keeping their own lives and scores.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum GameMode {
    SinglePlayer,
    TwoPlayerCoop,
}

impl GameMode {
    /// Number of cannons this mode fields.
    pub(crate) fn player_count(self) -> usize {
        match self {
            GameMode::SinglePlayer => 1,
            GameMode::TwoPlayerCoop => 2,
        }
    }

    /// Which seats a person plays.
    pub(crate) fn humans(self) -> [bool; 2] {
        [true, self == GameMode::TwoPlayerCoop]
    }
}

/// The way a cannon faces: the way it last moved. The heroes are drawn facing right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Facing {
    Right,
    Left,
}

impl Facing {
    pub(crate) fn toward(direction: f32) -> Facing {
        if direction < 0.0 { Facing::Left } else { Facing::Right }
    }

    /// +1 facing right, -1 facing left: the x-scale's sign and the muzzle's mirror.
    pub(crate) fn sign(self) -> f32 {
        match self {
            Facing::Right => 1.0,
            Facing::Left => -1.0,
        }
    }
}

/// Each fan spends its own butter allowance and can miss only as a whole.
pub(crate) struct FanVolley {
    pub(crate) remaining: Vec<EntityId>,
    pub(crate) butter_hits: usize,
    pub(crate) hit_target: bool,
}

/// One cannon's per-match state.
pub(crate) struct PlayerState {
    /// The cannon's body; `None` once it runs out of lives.
    pub(crate) entity: Option<EntityId>,
    pub(crate) hurt_entity: Option<EntityId>,
    pub(crate) hero: Hero,
    /// The game's own x for the cannon — authoritative over the transform, so a
    /// respawn is never read back from where the body was.
    pub(crate) x: f32,
    pub(crate) facing: Facing,
    pub(crate) shots: Vec<EntityId>,
    pub(crate) fans: Vec<FanVolley>,
    pub(crate) fire_cooldown: f32,
    pub(crate) score: u32,
    pub(crate) lives: u32,
    pub(crate) shot_streak: u32,
    /// Seconds left clogged by dry crumbs: no shot until it runs out.
    pub(crate) clogged_for: f32,
    /// While set, the cannon is hidden and inert for this many more seconds after a
    /// surviving hit; it reappears at its spawn when it runs out.
    pub(crate) respawn_in: Option<f32>,
}

impl PlayerState {
    /// A cannon at the start of a match: no body yet, full lives.
    pub(crate) fn fresh(hero: Hero, x: f32) -> Self {
        Self {
            entity: None,
            hurt_entity: None,
            hero,
            x,
            facing: Facing::Right,
            shots: Vec::new(),
            fans: Vec::new(),
            fire_cooldown: 0.0,
            score: 0,
            lives: STARTING_LIVES,
            shot_streak: 0,
            clogged_for: 0.0,
            respawn_in: None,
        }
    }

    /// Whether this cannon can be hit, move and fire this frame.
    pub(crate) fn is_active(&self) -> bool {
        self.entity.is_some() && self.respawn_in.is_none()
    }
}

/// A live Toasted: its entity, the formation slot it marches in (fixed — the whole
/// formation moves as one offset), its kind and the hits it can still take.
pub(crate) struct Invader {
    pub(crate) entity: EntityId,
    pub(crate) row: usize,
    pub(crate) column: usize,
    pub(crate) kind: Toasted,
    pub(crate) hits_left: u32,
}

/// A Toasted that a spread has saved, or the sandwich two of them made, on the way off the screen.
pub(crate) struct SavedToast {
    pub(crate) entity: EntityId,
    /// Where he stands, less the march when he goes along with it.
    pub(crate) place: Vec2,
    pub(crate) marches: bool,
    pub(crate) age: f32,
    /// How near the sides the middle of him, or of his pair, comes before he turns back.
    pub(crate) side_room: f32,
    /// What he brings to a sandwich; `None` for anyone who makes none.
    pub(crate) half: Option<SandwichHalf>,
}

/// One toast's part in a sandwich.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SandwichHalf {
    pub(crate) bread: Toasted,
    pub(crate) spread: Spread,
    /// The player who saved him, and is paid again when he finds a partner; the knife is not paid.
    pub(crate) player: Option<usize>,
    pub(crate) pairing: Option<Pairing>,
}

/// The sandwich a changing toast is on his way to.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Pairing {
    pub(crate) partner: EntityId,
    pub(crate) is_left: bool,
    /// The middle between the two when they met, where the sandwich will stand.
    pub(crate) middle: Vec2,
    /// How far he slides each second to be at his side of it in time.
    pub(crate) slide: Vec2,
    /// The height of his way round his partner: up, down, or 0 when nobody is in his way.
    pub(crate) hop: f32,
    pub(crate) seconds_left: f32,
}

/// The two allies on the field. Nothing touches them, and nobody steers them.
pub(crate) struct ButterPals {
    /// Gone once he has patched his bunker and walked off.
    pub(crate) stick: Option<ButterStick>,
    pub(crate) knife: Butterknife,
}

pub(crate) struct ButterStick {
    pub(crate) entity: EntityId,
    pub(crate) x: f32,
    /// The side he comes from, works on and leaves by: -1.0 left, +1.0 right.
    pub(crate) side: f32,
    pub(crate) bunker: usize,
    pub(crate) task: StickTask,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum StickTask {
    Arriving,
    /// Seconds until the bunker has its next state back, and how many he has left to give.
    Patching { next_in: f32, rounds: u32 },
    Leaving,
}

pub(crate) struct Butterknife {
    pub(crate) entity: EntityId,
    pub(crate) x: f32,
    pub(crate) rest: f32,
    pub(crate) swipe: Option<Swipe>,
}

/// One swipe under way, at the Toasted he went for.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Swipe {
    pub(crate) target: EntityId,
    pub(crate) from_x: f32,
    pub(crate) side: f32,
    pub(crate) age: f32,
    /// How far up, or down, his tip has to go to be in the Toasted.
    pub(crate) leap: f32,
}

/// What an enemy shot is: a burnt crumb from the formation, or dry crumbs from The Ala-Moan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EnemyShotKind {
    Crumb,
    DryCrumb,
}

impl EnemyShotKind {
    pub(crate) fn sheet(self) -> &'static SheetSpec {
        match self {
            Self::Crumb => &crate::art::BURNT_CRUMB,
            Self::DryCrumb => &crate::art::DRY_CRUMB,
        }
    }
}

pub(crate) struct EnemyShot {
    pub(crate) entity: EntityId,
    pub(crate) kind: EnemyShotKind,
}

/// What crosses the flyby lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FlyerKind {
    Saucer,
    AlaMoan,
}

pub(crate) struct Flyer {
    pub(crate) entity: EntityId,
    pub(crate) kind: FlyerKind,
    /// +1.0 flying right, -1.0 flying left.
    pub(crate) direction: f32,
    /// Seconds until The Ala-Moan's next shake.
    pub(crate) crumbs_in: f32,
}

/// The one message the HUD's transient slot shows; a newer one replaces the older.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Notice {
    SaucerBonus(u32),
    AlaMoanSaved,
    Sandwich(u32),
    ButterPals,
    Clogged { player: usize },
}

/// A bunker's four damage states, which its blocks draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum BunkerState {
    Intact,
    Damaged,
    Critical,
    Melted,
}

impl BunkerState {
    /// The state a bunker with `damage` blocks lost draws.
    pub(crate) fn for_damage(damage: u32) -> BunkerState {
        match BUNKER_STATE_DAMAGE.iter().filter(|&&threshold| damage >= threshold).count() {
            0 => BunkerState::Intact,
            1 => BunkerState::Damaged,
            2 => BunkerState::Critical,
            _ => BunkerState::Melted,
        }
    }

    /// The fewest blocks lost that draw it.
    pub(crate) fn least_damage(self) -> u32 {
        self.index().checked_sub(1).map_or(0, |index| BUNKER_STATE_DAMAGE[index])
    }

    /// The state it was in before this one.
    pub(crate) fn before(self) -> BunkerState {
        match self {
            BunkerState::Intact | BunkerState::Damaged => BunkerState::Intact,
            BunkerState::Critical => BunkerState::Damaged,
            BunkerState::Melted => BunkerState::Critical,
        }
    }

    pub(crate) fn index(self) -> usize {
        self as usize
    }

    pub(crate) fn clip(self) -> &'static str {
        BUNKER_STATE_CLIPS[self.index()]
    }
}

/// A butter bunker: how many of its blocks have been destroyed, and the state that
/// makes it draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Bunker {
    pub(crate) damage: u32,
    pub(crate) state: BunkerState,
}

impl Bunker {
    pub(crate) const FRESH: Bunker = Bunker { damage: 0, state: BunkerState::Intact };
}

/// One 16 px block of a bunker, drawing its slice of the bunker's current state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BunkerBlock {
    pub(crate) entity: EntityId,
    pub(crate) bunker: usize,
    pub(crate) row: usize,
    pub(crate) column: usize,
}

/// Every loaded sheet, plus the white texture the particles use.
pub(crate) struct Sheets {
    pub(crate) white: u32,
    pub(crate) sour_doom: SpriteSheet,
    pub(crate) bagelgeist: SpriteSheet,
    pub(crate) rye_i_p: SpriteSheet,
    pub(crate) plain_wraith: SpriteSheet,
    pub(crate) poptergeist: SpriteSheet,
    pub(crate) pain_perdu: SpriteSheet,
    pub(crate) stay_pufft: SpriteSheet,
    pub(crate) saucer: SpriteSheet,
    pub(crate) ala_moan: SpriteSheet,
    pub(crate) butter_stick: SpriteSheet,
    pub(crate) butterknife: SpriteSheet,
    /// This level's bread and the sandwich two of it make. One at a time: a sheet is 15 MB of
    /// texture, and a level has one bread.
    pub(crate) sandwich: Option<(Toasted, SpriteSheet)>,
    pub(crate) wide: SpriteSheet,
    pub(crate) narrow: SpriteSheet,
    /// What each jar has on its mouth: a lid, a topping, both, or the heap of jelly on an open one.
    pub(crate) wide_gear: WornSprites,
    pub(crate) narrow_gear: WornSprites,
    /// Each jar's shot is the same jet in the flavour it wears.
    pub(crate) wide_jet: SpriteSheet,
    pub(crate) narrow_jet: SpriteSheet,
    pub(crate) burnt_crumb: SpriteSheet,
    pub(crate) dry_crumb: SpriteSheet,
    pub(crate) ice_burst: SpriteSheet,
    pub(crate) butter_splash: SpriteSheet,
    pub(crate) butter_bunker: SpriteSheet,
    pub(crate) countertop: SpriteSheet,
    pub(crate) life_icon: SpriteSheet,
}

impl Sheets {
    pub(crate) fn toasted(&self, kind: Toasted) -> &SpriteSheet {
        match kind {
            Toasted::SourDoom => &self.sour_doom,
            Toasted::Bagelgeist => &self.bagelgeist,
            Toasted::RyeIP => &self.rye_i_p,
            Toasted::PlainWraith => &self.plain_wraith,
            Toasted::Poptergeist => &self.poptergeist,
            Toasted::PainPerdu => &self.pain_perdu,
            Toasted::StayPufft => &self.stay_pufft,
        }
    }

    pub(crate) fn hero(&self, hero: Hero) -> &SpriteSheet {
        match hero {
            Hero::Wide => &self.wide,
            Hero::Narrow => &self.narrow,
        }
    }

    pub(crate) fn hero_gear(&self, hero: Hero) -> &WornSprites {
        match hero {
            Hero::Wide => &self.wide_gear,
            Hero::Narrow => &self.narrow_gear,
        }
    }

    pub(crate) fn hero_shot(&self, hero: Hero) -> &SpriteSheet {
        match hero {
            Hero::Wide => &self.wide_jet,
            Hero::Narrow => &self.narrow_jet,
        }
    }

    pub(crate) fn flyer(&self, kind: FlyerKind) -> &SpriteSheet {
        match kind {
            FlyerKind::Saucer => &self.saucer,
            FlyerKind::AlaMoan => &self.ala_moan,
        }
    }

    pub(crate) fn enemy_shot(&self, kind: EnemyShotKind) -> &SpriteSheet {
        match kind {
            EnemyShotKind::Crumb => &self.burnt_crumb,
            EnemyShotKind::DryCrumb => &self.dry_crumb,
        }
    }
}

impl Default for Sheets {
    fn default() -> Self {
        Self {
            white: 0,
            sour_doom: SpriteSheet::placeholder(),
            bagelgeist: SpriteSheet::placeholder(),
            rye_i_p: SpriteSheet::placeholder(),
            plain_wraith: SpriteSheet::placeholder(),
            poptergeist: SpriteSheet::placeholder(),
            pain_perdu: SpriteSheet::placeholder(),
            stay_pufft: SpriteSheet::placeholder(),
            saucer: SpriteSheet::placeholder(),
            ala_moan: SpriteSheet::placeholder(),
            butter_stick: SpriteSheet::placeholder(),
            butterknife: SpriteSheet::placeholder(),
            sandwich: None,
            wide: SpriteSheet::placeholder(),
            narrow: SpriteSheet::placeholder(),
            wide_gear: WornSprites::default(),
            narrow_gear: WornSprites::default(),
            wide_jet: SpriteSheet::placeholder(),
            narrow_jet: SpriteSheet::placeholder(),
            burnt_crumb: SpriteSheet::placeholder(),
            dry_crumb: SpriteSheet::placeholder(),
            ice_burst: SpriteSheet::placeholder(),
            butter_splash: SpriteSheet::placeholder(),
            butter_bunker: SpriteSheet::placeholder(),
            countertop: SpriteSheet::placeholder(),
            life_icon: SpriteSheet::placeholder(),
        }
    }
}

pub struct SpaceInvadersGame {
    pub(crate) wardrobe: Option<engine_core::players_menu::Wardrobe<crate::wardrobe::Jar>>,
    pub(crate) physics: PhysicsSystem,
    pub(crate) sheets: Sheets,
    /// Toast Busters' title art over the title menu; `None` keeps the plain centred menu.
    pub(crate) title_art: Option<TitleArt>,

    pub(crate) invaders: Vec<Invader>,
    /// What is crossing the flyby lane, if anything: one flyer at a time.
    pub(crate) flyer: Option<Flyer>,
    /// The HUD's transient slot and the seconds it has left.
    pub(crate) notice: Option<(Notice, f32)>,
    pub(crate) bunkers: [Bunker; BUNKER_COUNT],
    pub(crate) bunker_blocks: Vec<BunkerBlock>,
    /// The Toasted's burnt crumbs and The Ala-Moan's dry ones: one list, so a hit, a restart and the
    /// culling cover both.
    pub(crate) enemy_shots: Vec<EnemyShot>,
    /// A player shot that started touching a Bagelgeist through its hole, and that
    /// bagel: their contacts are ignored until the two part or either goes.
    pub(crate) passing: Vec<(EntityId, EntityId)>,
    /// The countertop's `Tilemap`, under everything; it stays up under the menus.
    pub(crate) countertop: Option<EntityId>,
    /// Detached one-shots — bursts, splashes and the cannons' hurts — kept so a restart
    /// or a quit ends every one of them.
    pub(crate) transient_visuals: Vec<EntityId>,
    pub(crate) saved: Vec<SavedToast>,
    pub(crate) pals: Option<ButterPals>,
    /// The first bunker of the level to melt badly: the pals come for it, once.
    pub(crate) melting_bunker: Option<usize>,
    /// Seconds until the next level or the win, once nobody is left to save: long enough to see
    /// the last one dance.
    pub(crate) wave_over_in: Option<f32>,

    /// The defending cannons: one in single player, two in co-op.
    pub(crate) players: Vec<PlayerState>,
    pub(crate) mode: GameMode,
    pub(crate) state: GameState,
    /// Pause state + menu, driven from the `Playing` state each frame.
    pub(crate) pause: PauseMenu,
    /// The Settings menu the pause menu also carries, opened from the title screen.
    pub(crate) settings_menu: SettingsMenu,
    pub(crate) chaos_mode: ChaosMode,
    pub(crate) frame_count: u32,

    /// Horizontal march direction: +1.0 right, -1.0 left.
    pub(crate) march_dir: f32,
    /// Formation displacement from the spawn layout (march + descents).
    pub(crate) formation_offset: Vec2,
    /// Zero-based index into `levels::LEVELS` (0..=6).
    pub(crate) current_level: usize,
    /// Wall bounces completed on the active bread wave (drives Poptergeist pop-up).
    pub(crate) bounce_count: u32,
    /// Active Stay Pufft finale boss state (`Some` only on Level 7).
    pub(crate) boss: Option<crate::gameplay::BossState>,

    /// F1 toggles magenta collider outlines over the sprites.
    pub(crate) debug_colliders: bool,

    /// RU-D2: the song, its moments' counts and the fleet's bob.
    pub(crate) music: crate::music::Music,
}

impl Default for SpaceInvadersGame {
    fn default() -> Self {
        Self {
            physics: PhysicsSystem::with_config(PhysicsConfig::top_down()),
            sheets: Sheets::default(),
            title_art: None,
            invaders: Vec::new(),
            flyer: None,
            notice: None,
            bunkers: [Bunker::FRESH; BUNKER_COUNT],
            bunker_blocks: Vec::new(),
            enemy_shots: Vec::new(),
            passing: Vec::new(),
            countertop: None,
            transient_visuals: Vec::new(),
            saved: Vec::new(),
            pals: None,
            melting_bunker: None,
            wave_over_in: None,
            // One cannon until the title menu picks a mode and `start_game` rebuilds
            // the roster.
            players: vec![PlayerState::fresh(Hero::Wide, 0.0)],
            mode: GameMode::SinglePlayer,
            state: GameState::TitleScreen { selection: 0 },
            pause: PauseMenu::with_settings(crate::menu::settings_descriptor()).with_profile(),
            wardrobe: None,
            settings_menu: SettingsMenu::new(crate::menu::settings_descriptor()),
            chaos_mode: ChaosMode::Normal,
            frame_count: 0,
            march_dir: 1.0,
            formation_offset: Vec2::ZERO,
            current_level: 0,
            bounce_count: 0,
            boss: None,
            debug_colliders: false,
            music: crate::music::Music::default(),
        }
    }
}
