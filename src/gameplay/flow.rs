//! Match lifecycle: state input during play, starting and ending a match, and what a
//! restart or a quit clears.

use engine_core::prelude::*;

use crate::art::Hero;
use crate::constants::*;
use crate::spawning;
use crate::types::*;

impl SpaceInvadersGame {
    /// Actions that change the game state while the match screens are up. Play pauses
    /// and restarts through the pause gate in `update_gameplay`; here only game over
    /// reacts — Action1 restarts and Menu returns to the title.
    pub(crate) fn handle_state_input(&mut self, ctx: &mut GameContext) {
        if let GameState::GameOver { .. } = &self.state {
            if ctx.players.for_match(self.mode == GameMode::SinglePlayer).just_activated_any(GameAction::Action1, ctx.input) {
                self.start_game(ctx);
            } else if ctx.players.just_activated_any(GameAction::Menu, ctx.input) {
                self.reset_to_title(ctx.world);
            }
        }
    }

    /// Build a fresh roster for the chosen mode, spawn Level 1's bread wave and butter
    /// bunkers, and open the Level 1 card. Called from mode select and game-over restart.
    pub(crate) fn start_game(&mut self, ctx: &mut GameContext) {
        self.start_run_at_level(ctx, crate::levels::LEVEL_WHITE_BREAD, true);
    }

    /// Immediate Level 1 restart from the pause menu without replaying the opening card.
    pub(crate) fn restart_match(&mut self, ctx: &mut GameContext) {
        self.start_run_at_level(ctx, crate::levels::LEVEL_WHITE_BREAD, false);
    }

    #[cfg(test)]
    pub(crate) fn start_level_immediately(&mut self, ctx: &mut GameContext, level_index: usize) {
        self.start_run_at_level(ctx, level_index, false);
    }

    fn start_run_at_level(&mut self, ctx: &mut GameContext, level_index: usize, show_card: bool) {
        self.clear_match(ctx.world);
        self.current_level = level_index.min(crate::levels::LEVEL_COUNT - 1);

        let count = self.mode.player_count();
        self.players = (0..count)
            .map(|index| PlayerState::fresh(Hero::for_player(index), cannon_spawn_x(count, index)))
            .collect();
        for index in 0..count {
            let (hero, x) = (self.players[index].hero, self.players[index].x);
            let entity = spawning::spawn_cannon(ctx.world, self.sheets.hero(hero), hero, x);
            self.players[index].entity = Some(entity);
        }

        if let Some(wardrobe) = &mut self.wardrobe {
            wardrobe.begin_match(ctx, self.mode.humans());
        }
        self.refresh_actors(ctx);
        self.spawn_current_wave(ctx.world);
        self.load_sandwich(ctx.assets);
        self.state = if show_card {
            GameState::LevelCard {
                seconds_left: crate::level_card::LEVEL_CARD_SECONDS,
            }
        } else {
            GameState::Playing
        };
        self.music.restart(ctx, &self.invaders);
        for (player, jar) in [(PlayerId::P1, "Wide jar"), (PlayerId::P2, "Narrow jar")].into_iter().take(count) {
            let label = format!("{} — {jar}", ctx.identities.label(player));
            ctx.emit_room_cue(&RoomCue::identity(player, label, ctx.identities.color(player).hex()));
        }
    }

    /// Advance to the next bread wave (or Stay Pufft finale) while preserving surviving
    /// cannons, scores, lives, and streaks.
    pub(crate) fn advance_to_next_level(&mut self, ctx: &mut GameContext) {
        self.clear_wave_transients(ctx.world);
        self.current_level = (self.current_level + 1).min(crate::levels::LEVEL_COUNT - 1);
        self.spawn_current_wave(ctx.world);
        self.load_sandwich(ctx.assets);
        self.state = GameState::LevelCard {
            seconds_left: crate::level_card::LEVEL_CARD_SECONDS,
        };
    }

    /// Reconcile live wave entities and preserved cannon timers between stages so
    /// transition-cancelled shots never count as misses or leak shot-cap slots.
    fn clear_wave_transients(&mut self, world: &mut World) {
        self.destroy_all_shots(world);
        self.destroy_flyer(world);
        self.music.rest_bob(world, &self.invaders);
        self.clear_transient_visuals(world);
        self.notice = None;
        for index in 0..self.players.len() {
            if self.players[index].respawn_in.is_some() {
                self.respawn_cannon(world, index);
            }
            self.players[index].clogged_for = 0.0;
            self.players[index].fire_cooldown = 0.0;
        }
        let wave_bodies: Vec<EntityId> = self
            .invaders
            .drain(..)
            .map(|invader| invader.entity)
            .chain(self.bunker_blocks.drain(..).map(|block| block.entity))
            .collect();
        for entity in wave_bodies {
            self.physics.destroy_entity(world, entity);
        }
        self.bunkers = [Bunker::FRESH; BUNKER_COUNT];
    }

    fn spawn_current_wave(&mut self, world: &mut World) {
        self.march_dir = 1.0;
        self.formation_offset = Vec2::ZERO;
        self.bounce_count = 0;
        let level = crate::levels::level_def(self.current_level);
        self.boss = if level.is_boss {
            Some(crate::gameplay::BossState::new(self.chaos_mode))
        } else {
            None
        };
        self.invaders = spawning::spawn_level_invaders(world, &self.sheets, level, self.chaos_mode);
        self.bunker_blocks = spawning::spawn_bunkers(world, &self.sheets.butter_bunker);
    }

    /// End the match, win or lose. The scene stays on screen behind the game-over panel;
    /// the next start rebuilds it.
    pub(crate) fn finish_game(&mut self, ctx: &mut GameContext, won: bool) {
        // Both co-op cannons can fall to the same frame's crumbs: the first call ends the
        // match, a second must not re-submit scores.
        if let GameState::GameOver { .. } = self.state {
            return;
        }
        // A surviving cannon caught mid-hurt by the match's end stands back up for the
        // game-over scene: nothing runs its respawn timer after this.
        for index in 0..self.players.len() {
            if self.players[index].respawn_in.is_some() {
                self.respawn_cannon(ctx.world, index);
            }
        }
        self.destroy_all_shots(ctx.world);
        self.destroy_flyer(ctx.world);
        self.music.rest_bob(ctx.world, &self.invaders);
        // A win's went in when the last Toasted was saved.
        if !won {
            self.submit_scores(ctx);
            self.pals_take_it_in(ctx.world, false);
        }
        self.state = GameState::GameOver { won };
    }

    pub(crate) fn submit_scores(&self, ctx: &mut GameContext) {
        let mode = match self.mode {
            GameMode::SinglePlayer => "single",
            GameMode::TwoPlayerCoop => "coop",
        };
        for player in &self.players {
            let _ = ctx.scores.submit(mode, u64::from(player.score));
        }
    }

    /// Leave the match for the title: every shot, flyer and one-shot goes, so nothing
    /// plays on under the menus.
    pub(crate) fn reset_to_title(&mut self, world: &mut World) {
        self.destroy_all_shots(world);
        self.destroy_flyer(world);
        self.music.rest_bob(world, &self.invaders);
        self.clear_transient_visuals(world);
        self.notice = None;
        self.boss = None;
        self.state = GameState::TitleScreen { selection: 0 };
    }

    /// Everything a match spawned, gone: cannons, fleet, bunkers, shots, the flyer, the
    /// life icons and every one-shot still playing.
    fn clear_match(&mut self, world: &mut World) {
        self.destroy_all_shots(world);
        self.destroy_flyer(world);
        self.clear_transient_visuals(world);
        self.notice = None;
        self.passing.clear();
        self.boss = None;
        self.bounce_count = 0;
        let bodies: Vec<EntityId> = self.players.iter_mut().filter_map(|player| player.entity.take())
            .chain(self.invaders.drain(..).map(|invader| invader.entity))
            .chain(self.bunker_blocks.drain(..).map(|block| block.entity))
            .collect();
        for entity in bodies {
            self.physics.destroy_entity(world, entity);
        }
        self.bunkers = [Bunker::FRESH; BUNKER_COUNT];
    }

    pub(crate) fn destroy_all_shots(&mut self, world: &mut World) {
        let mut shots: Vec<EntityId> = self.enemy_shots.drain(..).map(|shot| shot.entity).collect();
        for player in &mut self.players {
            shots.append(&mut player.shots);
            player.fans.clear();
        }
        for shot in shots {
            self.physics.destroy_entity(world, shot);
        }
        self.passing.clear();
    }

    /// End every burst, splash, hurt and saved toast still playing, send the pals off, and the wait for the last of them.
    pub(crate) fn clear_transient_visuals(&mut self, world: &mut World) {
        for player in &mut self.players {
            player.hurt_entity = None;
        }
        self.wave_over_in = None;
        self.clear_pals(world);
        for entity in self.transient_visuals.drain(..).chain(self.saved.drain(..).map(|toast| toast.entity)) {
            world.remove_entity(&entity).ok();
        }
    }
}
