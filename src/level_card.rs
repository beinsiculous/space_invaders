//! Inter-level title cards (with § 5 flavor quips and chaos-tinted bread preview)
//! and the Stay Pufft finale boss health bar.

use engine_core::prelude::*;

use crate::art::STAY_PUFFT;
use crate::levels::{level_def, toast_shade, LEVEL_COUNT};
use crate::types::{GameMode, GameState, SpaceInvadersGame};

/// Duration a level card remains visible before automatically launching play.
pub(crate) const LEVEL_CARD_SECONDS: f32 = 2.4;

fn fitted_label(
    ui: &mut UIContext,
    text: &str,
    bounds: Rect,
    align: TextAlign,
    color: Color,
    preferred: f32,
) {
    let max_height = (bounds.height - 2.0).max(8.0);
    let target = preferred.min(max_height);
    let natural = ui.measure_text_styled(text, target).x;
    let available = (bounds.width - 8.0).max(8.0);
    let size = (target * (available / natural.max(1.0)).min(1.0)).max(7.0);
    ui.label_in_bounds_styled(text, bounds, align, color, size, 0.0);
}

pub(crate) fn level_card_panel(view: Rect) -> Rect {
    let margin_x = (view.width * 0.06).clamp(12.0, 60.0);
    let margin_y = (view.height * 0.08).clamp(12.0, 48.0);
    let width = (view.width - margin_x * 2.0).clamp(240.0, 520.0);
    let height = (view.height - margin_y * 2.0).clamp(180.0, 310.0);
    Rect::centered(view.center(), Vec2::new(width, height))
}

impl SpaceInvadersGame {
    pub(crate) fn update_level_card(&mut self, ctx: &mut GameContext, seconds_left: f32) {
        let level = level_def(self.current_level);
        let heading = if level.is_boss {
            format!("FINALE - {}", level.title)
        } else {
            format!("LEVEL {} OF {LEVEL_COUNT} - {}", level.number, level.title)
        };
        ctx.ui.set_menu_selection(&heading, level.tagline);

        let players = ctx.players.for_match(self.mode == GameMode::SinglePlayer);
        let fire = players.just_activated_any(GameAction::Action1, ctx.input)
            || MenuInput::read(ctx.input).confirm;
        let menu = players.just_activated_any(GameAction::Menu, ctx.input)
            || MenuInput::read(ctx.input).back;
        let mouse = ctx.input.mouse_position();
        let clicked = ctx.input.is_mouse_button_just_pressed(MouseButton::Left)
            && level_card_panel(ctx.game_ui_bounds()).contains(Vec2::new(mouse.x, mouse.y));

        if menu {
            self.reset_to_title(ctx.world);
            return;
        }

        let remaining = seconds_left - ctx.delta_time.max(0.0);
        if fire || clicked || remaining <= 0.0 {
            self.state = GameState::Playing;
        } else {
            self.state = GameState::LevelCard {
                seconds_left: remaining,
            };
        }
    }

    pub(crate) fn draw_level_card(&self, ctx: &mut GameContext) {
        let level = level_def(self.current_level);
        let view = ctx.game_ui_bounds();
        let panel = level_card_panel(view);
        let compact = panel.height < 230.0;
        let style = MenuStyle::from_theme(&ChaosTheme::for_mode(self.chaos_mode));

        let background = Color::new(
            style.background.x,
            style.background.y,
            style.background.z,
            style.background.w,
        );
        let border = Color::new(style.border.x, style.border.y, style.border.z, style.border.w);
        ctx.ui.panel_styled(panel, background, border, 2.0);

        let pad_x = if compact { 12.0 } else { 18.0 };
        let pad_y = if compact { 8.0 } else { 14.0 };
        let inner_left = panel.x + pad_x;
        let inner_width = (panel.width - pad_x * 2.0).max(120.0);

        let title_height = if compact { 24.0 } else { 32.0 };
        let title_rect = Rect::new(inner_left, panel.y + pad_y, inner_width, title_height);
        let heading = if level.is_boss {
            format!("FINALE - {}", level.title)
        } else {
            format!("LEVEL {} OF {LEVEL_COUNT} - {}", level.number, level.title)
        };
        fitted_label(
            ctx.ui,
            &heading,
            title_rect,
            TextAlign::Center,
            Color::new(1.0, 0.92, 0.36, 1.0),
            if compact { 16.0 } else { 22.0 },
        );

        let line_gap = if compact { 2.0 } else { 5.0 };
        let line_height = if compact { 17.0 } else { 22.0 };
        let footer_height = line_height * 3.0 + line_gap * 2.0;

        let sprite_top = title_rect.bottom() + if compact { 4.0 } else { 8.0 };
        let sprite_bottom =
            (panel.bottom() - pad_y - footer_height - if compact { 4.0 } else { 8.0 })
                .max(sprite_top + 28.0);
        let sprite_height = (sprite_bottom - sprite_top).min(if level.is_boss { 88.0 } else { 64.0 });
        let aspect = if level.is_boss {
            STAY_PUFFT.cell.x / STAY_PUFFT.cell.y
        } else {
            1.0
        };
        let sprite_width = (sprite_height * aspect).min(inner_width * 0.6);
        let sprite_rect = Rect::centered(
            Vec2::new(panel.center().x, (sprite_top + sprite_bottom) * 0.5),
            Vec2::new(sprite_width, sprite_height),
        );
        let sheet = self.sheets.toasted(level.kind);
        let shade = toast_shade(self.chaos_mode);
        ctx.ui.image_region(
            sprite_rect,
            sheet.texture.id,
            Color::new(shade.x, shade.y, shade.z, shade.w),
            sheet.grid.uv_rect(0),
        );

        let mut cursor_y = sprite_bottom + if compact { 4.0 } else { 8.0 };
        let tagline_rect = Rect::new(inner_left, cursor_y, inner_width, line_height);
        fitted_label(
            ctx.ui,
            &format!("\"{}\"", level.tagline),
            tagline_rect,
            TextAlign::Center,
            Color::new(1.0, 0.94, 0.80, 1.0),
            if compact { 12.0 } else { 15.0 },
        );
        cursor_y += line_height + line_gap;

        let hint_rect = Rect::new(inner_left, cursor_y, inner_width, line_height);
        fitted_label(
            ctx.ui,
            level.mechanic_hint,
            hint_rect,
            TextAlign::Center,
            Color::new(0.84, 0.90, 1.0, 1.0),
            if compact { 11.0 } else { 13.0 },
        );
        cursor_y += line_height + line_gap;

        let prompt_rect = Rect::new(inner_left, cursor_y, inner_width, line_height);
        let prompt = ctx.touch.wording("SPACE/ENTER or click to start - ESC title", "Tap to start");
        fitted_label(
            ctx.ui,
            prompt,
            prompt_rect,
            TextAlign::Center,
            Color::new(0.72, 0.75, 0.84, 1.0),
            if compact { 10.0 } else { 12.0 },
        );
    }

    /// Draw Stay Pufft's health bar in the upper counter strip (flyby lane is quiet on L7).
    pub(crate) fn draw_boss_bar(&self, ctx: &mut GameContext) {
        let Some((hp, max_hp)) = self.boss_hp() else {
            return;
        };
        let view = ctx.game_ui_bounds();
        let hud_bottom = view.top() + (view.height * (48.0 / crate::constants::WIN_H)).max(36.0);
        let bar_width = (view.width * 0.48).clamp(160.0, 340.0);
        let bar_height = (view.height * 0.022).clamp(10.0, 14.0);
        let label_height = (view.height * 0.026).clamp(12.0, 16.0);

        let label_rect = Rect::new(
            view.center().x - bar_width * 0.5,
            hud_bottom + 2.0,
            bar_width,
            label_height,
        );
        fitted_label(
            ctx.ui,
            &format!("STAY PUFFT  {hp} / {max_hp}"),
            label_rect,
            TextAlign::Center,
            Color::new(1.0, 0.92, 0.76, 1.0),
            13.0,
        );

        let bar_rect = Rect::new(
            view.center().x - bar_width * 0.5,
            label_rect.bottom() + 2.0,
            bar_width,
            bar_height,
        );
        ctx.ui.panel_styled(
            bar_rect,
            Color::new(0.14, 0.09, 0.14, 0.92),
            Color::new(0.95, 0.78, 0.42, 0.9),
            1.5,
        );
        let fraction = (hp as f32 / max_hp.max(1) as f32).clamp(0.0, 1.0);
        let inner = Rect::new(
            bar_rect.x + 2.0,
            bar_rect.y + 2.0,
            ((bar_rect.width - 4.0) * fraction).max(0.0),
            (bar_rect.height - 4.0).max(2.0),
        );
        if inner.width > 0.0 {
            ctx.ui.rect(inner, Color::new(0.88, 0.30, 0.32, 1.0));
        }
    }
}
