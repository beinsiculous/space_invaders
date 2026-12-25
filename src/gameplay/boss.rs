//! Level 7 finale: Stay Pufft, the giant croissant boss.
//!
//! While `self.boss.is_some()`, `update_gameplay` runs `update_boss` in place of
//! ordinary formation marching, random formation fire, flyers, landing checks, and
//! beat-bobbing. Boss defeat removes Stay Pufft from `self.invaders` so the single
//! shared `check_win_condition` path owns run completion.

use engine_core::prelude::*;

use crate::art::{half_size, Toasted, ATTACK, BURNT_CRUMB, BURNT_CRUMB_DEPTH, MARCH, STAY_PUFFT};
use crate::constants::{CRUMB_SPEED, INSANE_MARCH_MULT};
use crate::levels::toast_shade;
use crate::spawning::{spawn_shot, ShotRecipe};
use crate::types::{EnemyShot, EnemyShotKind, SpaceInvadersGame};

/// Stay Pufft's home cell Y on the upper counter, cleanly clear of both the HUD/boss bar
/// and the butter bunkers below.
pub(crate) const STAY_PUFFT_CELL_Y: f32 = 112.0;
/// Horizontal travel bound for Stay Pufft's body center (keeps 105 px body inside 800 px).
pub(crate) const STAY_PUFFT_BOUND_X: f32 = 310.0;
const BOSS_SPEED_MIN: f32 = 90.0;
const BOSS_SPEED_MAX: f32 = 210.0;
const BOSS_HOVER_AMPLITUDE: f32 = 12.0;
const BOSS_HOVER_FREQUENCY: f32 = 2.2;
const BOSS_ATTACK_DURATION: f32 = 0.72;
const BOSS_ATTACK_FIRE_AT: f32 = 0.36;
const BOSS_HIT_FLASH_SECONDS: f32 = 0.08;
const BOSS_CRUMB_SPREAD_THREE: [f32; 3] = [-95.0, 0.0, 95.0];
const BOSS_CRUMB_SPREAD_FIVE: [f32; 5] = [-150.0, -75.0, 0.0, 75.0, 150.0];

/// Boss health scaled to the active chaos mode's player firepower.
pub(crate) fn boss_max_hp(mode: ChaosMode) -> u32 {
    match mode {
        ChaosMode::Normal => 24,
        ChaosMode::Insane => 36,
        ChaosMode::Ridiculous => 60,
        ChaosMode::Insiculous => 84,
    }
}

pub(crate) fn boss_attack_cooldown(mode: ChaosMode) -> f32 {
    if mode.is_ridiculous() {
        1.3
    } else {
        2.2
    }
}

/// Live state for the Stay Pufft finale encounter.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BossState {
    pub(crate) max_hp: u32,
    pub(crate) x: f32,
    pub(crate) direction: f32,
    pub(crate) elapsed: f32,
    pub(crate) attack_cooldown: f32,
    /// `Some((elapsed_in_attack, fired_spread))` while playing the `attack` clip.
    pub(crate) attacking: Option<(f32, bool)>,
    pub(crate) hit_flash: f32,
}

impl BossState {
    pub(crate) fn new(mode: ChaosMode) -> Self {
        Self {
            max_hp: boss_max_hp(mode),
            x: 0.0,
            direction: 1.0,
            elapsed: 0.0,
            attack_cooldown: boss_attack_cooldown(mode) * 0.65,
            attacking: None,
            hit_flash: 0.0,
        }
    }

    pub(crate) fn trigger_hit_flash(&mut self) {
        self.hit_flash = BOSS_HIT_FLASH_SECONDS;
    }
}

pub(crate) fn boss_speed(hits_left: u32, max_hp: u32, insane: bool) -> f32 {
    let max_hp = max_hp.max(1);
    let ratio = 1.0 - (hits_left.min(max_hp) as f32 / max_hp as f32);
    let base = BOSS_SPEED_MIN + (BOSS_SPEED_MAX - BOSS_SPEED_MIN) * ratio;
    if insane {
        base * INSANE_MARCH_MULT
    } else {
        base
    }
}

pub(crate) fn boss_spread_velocities(
    hits_left: u32,
    max_hp: u32,
    mode: ChaosMode,
) -> &'static [f32] {
    if mode.is_ridiculous() && hits_left * 2 <= max_hp.max(1) {
        &BOSS_CRUMB_SPREAD_FIVE
    } else {
        &BOSS_CRUMB_SPREAD_THREE
    }
}

impl SpaceInvadersGame {
    pub(crate) fn is_boss_level(&self) -> bool {
        self.boss.is_some()
    }

    /// Current and maximum HP of Stay Pufft when the boss is alive.
    pub(crate) fn boss_hp(&self) -> Option<(u32, u32)> {
        let boss = self.boss.as_ref()?;
        let live = self
            .invaders
            .iter()
            .find(|invader| invader.kind == Toasted::StayPufft)?;
        Some((live.hits_left, boss.max_hp))
    }

    /// Drive Stay Pufft's horizontal patrol, hover, hit flash, and telegraphed crumb spreads.
    pub(crate) fn update_boss(&mut self, ctx: &mut GameContext) {
        let Some(live) = self
            .invaders
            .iter()
            .find(|invader| invader.kind == Toasted::StayPufft)
            .map(|invader| (invader.entity, invader.hits_left))
        else {
            return;
        };
        let (entity, hits_left) = live;
        let mode = self.chaos_mode;
        let delta = ctx.delta_time;

        let (target_position, start_attack, end_attack, fire_spread, tint) = {
            let Some(boss) = self.boss.as_mut() else {
                return;
            };
            boss.elapsed += delta;
            if boss.hit_flash > 0.0 {
                boss.hit_flash = (boss.hit_flash - delta).max(0.0);
            }

            let speed = boss_speed(hits_left, boss.max_hp, mode.is_insane());
            boss.x += boss.direction * speed * delta;
            if boss.x >= STAY_PUFFT_BOUND_X {
                boss.x = STAY_PUFFT_BOUND_X;
                boss.direction = -1.0;
            } else if boss.x <= -STAY_PUFFT_BOUND_X {
                boss.x = -STAY_PUFFT_BOUND_X;
                boss.direction = 1.0;
            }

            let hover_y = (boss.elapsed * BOSS_HOVER_FREQUENCY).sin() * BOSS_HOVER_AMPLITUDE;
            let position = STAY_PUFFT.position_for_cell(Vec2::new(boss.x, STAY_PUFFT_CELL_Y + hover_y));

            let mut start_attack = false;
            let mut end_attack = false;
            let mut fire_spread = None;

            if let Some((attack_time, fired)) = &mut boss.attacking {
                *attack_time += delta;
                if !*fired && *attack_time >= BOSS_ATTACK_FIRE_AT {
                    *fired = true;
                    fire_spread = Some(boss_spread_velocities(hits_left, boss.max_hp, mode));
                }
                if *attack_time >= BOSS_ATTACK_DURATION {
                    boss.attacking = None;
                    boss.attack_cooldown = boss_attack_cooldown(mode);
                    end_attack = true;
                }
            } else {
                boss.attack_cooldown -= delta;
                if boss.attack_cooldown <= 0.0 {
                    boss.attacking = Some((0.0, false));
                    start_attack = true;
                }
            }

            let tint = if boss.hit_flash > 0.0 {
                Vec4::new(1.0, 1.0, 1.0, 1.0)
            } else {
                toast_shade(mode)
            };
            (position, start_attack, end_attack, fire_spread, tint)
        };

        self.physics.set_kinematic_target(entity, target_position, 0.0);
        if let Some(sprite) = ctx.world.get_mut::<Sprite>(entity) {
            sprite.color = tint;
        }
        if start_attack {
            set_clip_state(ctx.world, entity, ATTACK);
        } else if end_attack {
            set_clip_state(ctx.world, entity, MARCH);
        }
        if let Some(velocities_x) = fire_spread {
            let spawn_y = target_position.y - half_size(&STAY_PUFFT).y - half_size(&BURNT_CRUMB).y - 2.0;
            for &vx in velocities_x {
                let recipe = ShotRecipe {
                    name: "Burnt Crumb",
                    spec: &BURNT_CRUMB,
                    sheet: self.sheets.enemy_shot(EnemyShotKind::Crumb),
                    depth: BURNT_CRUMB_DEPTH,
                    half_collider: half_size(&BURNT_CRUMB),
                };
                let shot = spawn_shot(
                    ctx.world,
                    &mut self.physics,
                    &recipe,
                    Vec2::new(target_position.x, spawn_y),
                    Vec2::new(vx, -CRUMB_SPEED),
                );
                self.enemy_shots.push(EnemyShot {
                    entity: shot,
                    kind: EnemyShotKind::Crumb,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boss_hp_and_spreads_scale_across_chaos_modes() {
        assert_eq!(boss_max_hp(ChaosMode::Normal), 24);
        assert_eq!(boss_max_hp(ChaosMode::Insane), 36);
        assert_eq!(boss_max_hp(ChaosMode::Ridiculous), 60);
        assert_eq!(boss_max_hp(ChaosMode::Insiculous), 84);

        assert_eq!(boss_spread_velocities(24, 24, ChaosMode::Normal).len(), 3);
        assert_eq!(boss_spread_velocities(5, 24, ChaosMode::Normal).len(), 3);
        assert_eq!(boss_spread_velocities(50, 60, ChaosMode::Ridiculous).len(), 3);
        assert_eq!(boss_spread_velocities(30, 60, ChaosMode::Ridiculous).len(), 5);
    }

    #[test]
    fn boss_speed_ramps_as_health_drops() {
        let full = boss_speed(24, 24, false);
        let half = boss_speed(12, 24, false);
        let low = boss_speed(1, 24, false);
        assert!(full < half && half < low);
        assert!((boss_speed(24, 24, true) - full * INSANE_MARCH_MULT).abs() < 0.01);
    }
}
