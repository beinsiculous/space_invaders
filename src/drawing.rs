use engine_core::players::SeatIdentities;
use engine_core::prelude::*;
use crate::achievements::DISPLAY_SECTIONS;
use crate::art::{PLAIN_CRUMB_COLOR, SAUCER_BURST_COLOR};
use crate::constants::{HUD_FONT_SIZE, ALA_MOAN_POINTS};
use crate::hud::{self, HudLayout, Slot};
use crate::menu::{achievements_panel, mode_hint, mode_select_panel, title_label, TITLE_ITEMS};
use crate::types::*;

impl SpaceInvadersGame {
    fn menu_style(&self) -> MenuStyle {
        MenuStyle::from_theme(&ChaosTheme::for_mode(self.chaos_mode))
    }

    pub(crate) fn draw_ui(&self, ctx: &mut GameContext) {
        if let Some(wardrobe) = self.wardrobe.as_ref().filter(|wardrobe| wardrobe.is_open()) {
            wardrobe.draw(ctx, crate::wardrobe::Jar::preview);
        } else {
            match &self.state {
                GameState::TitleScreen { selection } => self.draw_title(ctx, *selection),
                GameState::ModeSelect { selection } => self.draw_mode_select(ctx, *selection),
                GameState::Achievements => self.draw_achievements(ctx),
                GameState::LevelCard { .. } => {
                    self.draw_hud(ctx);
                    self.draw_level_card(ctx);
                }
                _ => self.draw_gameplay(ctx),
            }
        }
        #[cfg(not(feature = "editor"))]
        {
            use engine_core::players_menu::{route_page_tab, TabUse};
            // Both keyboard layouts also drive a solo match.
            let controls = if matches!(self.state, GameState::Playing | GameState::GameOver { .. }) {
                TabUse::Actions(&[PlayerId::P1, PlayerId::P2])
            } else {
                TabUse::Menu
            };
            route_page_tab(ctx, &self.settings_menu, &self.pause, controls);
        }
    }

    fn draw_title(&self, ctx: &mut GameContext, selection: u8) {
        let style = self.menu_style();
        let layout = title_layout("TOAST BUSTERS", ctx.window_size, self.title_art.as_ref(), &crate::constants::TITLE_MENU, ctx.touch.menu_scale());
        draw_title_art(ctx.ui, ctx.window_size, &layout, self.title_art.as_ref());
        let panel = layout.panel;
        let mut y = panel.begin(ctx.ui, &style);
        for (i, &item) in TITLE_ITEMS.iter().enumerate() {
            let label = if item == crate::menu::TitleItem::Players {
                ctx.strings.tr_or("players.profileTitle", title_label(item))
            } else if item == crate::menu::TitleItem::TwoPlayerCoop {
                ctx.touch.wording(title_label(item), "Co-op (2nd on pad or keys)")
            } else { title_label(item) };
            y = panel.item(ctx.ui, y, label, i as u8 == selection, &style);
        }
        panel.hint(ctx.ui, ctx.touch.wording("W/S or D-Pad navigate - SPACE/ENTER, (A), or click confirm", ""), &style);
        if self.settings_menu.is_open() {
            self.settings_menu.draw_in_context(ctx, &style);
        }
    }

    fn draw_mode_select(&self, ctx: &mut GameContext, selection: u8) {
        let style = self.menu_style();
        let panel = mode_select_panel("SELECT CHAOS MODE", ctx.window_size, ctx.touch.menu_scale());
        let mut y = panel.begin(ctx.ui, &style);
        for (i, &mode) in ChaosMode::ALL.iter().enumerate() {
            // Each entry glows in its chaos mode's banner color.
            let c = ChaosTheme::for_mode(mode).banner_color;
            y = panel.item_colored(ctx.ui, y, mode.label(), c, i as u8 == selection, &style);
        }
        panel.hint(
            ctx.ui,
            mode_hint(ChaosMode::ALL[selection as usize % ChaosMode::ALL.len()]),
            &style,
        );
    }

    fn draw_achievements(&self, ctx: &mut GameContext) {
        let style = self.menu_style();
        let cx = ctx.window_size.x / 2.0;
        let total = ctx.achievements.total();
        let unlocked = ctx.achievements.unlocked_count();

        // Tall window; the section list draws left-aligned inside it.
        let panel = achievements_panel("ACHIEVEMENTS", ctx.window_size);
        let first_y = panel.begin(ctx.ui, &style);
        let rect = panel.panel_rect();
        ctx.ui.label_centered(
            &format!("{unlocked} / {total} unlocked"),
            Vec2::new(cx, first_y - 8.0),
        );

        let left = rect.x + 28.0;
        let mut y = first_y + 18.0;

        let locked_color = Color::new(0.45, 0.45, 0.5, 1.0);
        let unlocked_color = Color::new(1.0, 0.85, 0.25, 1.0);
        let desc_color = Color::new(0.75, 0.75, 0.8, 1.0);
        let header_color = Color::new(0.6, 0.75, 1.0, 1.0);

        for (section, ids) in DISPLAY_SECTIONS {
            ctx.ui.label_styled(section, Vec2::new(left, y), header_color, 16.0);
            y += 22.0;
            for id in *ids {
                let is_unlocked = ctx.achievements.is_unlocked(id);
                // Registry always has entries for these ids (registered in `register_achievements`).
                let Some(ach) = ctx.achievements.get(id) else { continue };

                let (marker, name_color) = if is_unlocked {
                    ("[X]", unlocked_color)
                } else {
                    ("[ ]", locked_color)
                };

                ctx.ui.label_styled(
                    &format!("{marker} {}", ach.name),
                    Vec2::new(left + 8.0, y),
                    name_color,
                    14.0,
                );
                ctx.ui.label_styled(&ach.description, Vec2::new(left + 52.0, y + 16.0), desc_color, 12.0);
                y += 36.0;
            }
            y += 6.0;
        }

        panel.hint(ctx.ui, ctx.touch.wording("ESC, SPACE, or click to go back", "Tap to go back"), &style);
    }

    fn draw_gameplay(&self, ctx: &mut GameContext) {
        let centre = ctx.window_size / 2.0;
        self.draw_hud(ctx);
        if self.state == GameState::Playing && self.is_boss_level() {
            self.draw_boss_bar(ctx);
        }

        if let GameState::GameOver { won } = &self.state {
            let message = if *won { "ALL RIGHT, THIS SLICE IS TOAST!" } else { "TOASTED" };
            let style = self.menu_style();
            let panel = MenuPanel::new(message, centre, 400.0, 2).scaled(ctx.touch.menu_scale());
            let mut y = panel.begin(ctx.ui, &style);
            y = panel.line(ctx.ui, y, &self.final_score_line(ctx.identities), &style);
            let players = ctx.players.for_match(self.mode == GameMode::SinglePlayer);
            let fire = |player| players.prompt_label(player, GameAction::Action1);
            let again = match ctx.touch.label(GameAction::Action1) {
                Some(button) => format!("{button} to play again"),
                None => format!("{} or {} to play again", fire(PlayerId::P1), fire(PlayerId::P2)),
            };
            panel.line(ctx.ui, y, &again, &style);
            panel.hint(ctx.ui, ctx.touch.wording("ESC for title screen", "Menu for title screen"), &style);
        }

        if self.pause.is_active() {
            let style = self.menu_style();
            self.pause.draw_with_settings(ctx, &style);
        }
    }

    /// The HUD's labels and art share the same screen-space layout.
    fn draw_hud(&self, ctx: &mut GameContext) {
        let layout = HudLayout::for_view(ctx.game_ui_bounds());
        if layout.scale == 0.0 {
            return;
        }
        if let [wide, narrow] = &self.players[..] {
            let positions = [wide, narrow].map(|player| {
                // A one-shot can finish just before the respawn timer.
                let position = |actor| crate::gameplay::entity_position(ctx.world, actor);
                player
                    .hurt_entity
                    .and_then(position)
                    .or_else(|| player.entity.and_then(position))
            });
            let plates = hud::seat_markers(ctx.game_ui_bounds(), &ctx.game_ui_camera(), positions);
            let labels = [PlayerId::P1, PlayerId::P2].map(|seat| ctx.identities.label(seat));
            let colors = [PlayerId::P1, PlayerId::P2].map(|seat| ctx.identities.color(seat).color());
            engine_core::players_menu::markers::draw_labels(ctx.ui, plates, [(&labels[0], colors[0]), (&labels[1], colors[1])]);
        }
        let scaled = ctx.touch.menu_scale() > 1.0;
        let font_size = ctx.touch.hud_font_size(HUD_FONT_SIZE, 12.0);
        let icon_sheet = &self.sheets.life_icon;
        for (player, state) in self.players.iter().enumerate() {
            let score = match self.mode {
                GameMode::SinglePlayer => format!("SCORE {}", state.score),
                GameMode::TwoPlayerCoop => format!("{} {}", ctx.identities.label(PlayerId(player as u8)), state.score),
            };
            let score_box = if scaled {
                hud::phone_score_box(player)
            } else {
                hud::slot_box(Slot::Score { player })
            };
            draw_in_box(
                ctx,
                &layout,
                score_box,
                hud::slot_alignment(Slot::Score { player }),
                &score,
                ctx.identities.color(PlayerId(player as u8)).color(),
                font_size,
            );
            if !scaled && state.shot_streak >= 3 {
                draw_in_slot(ctx, &layout, Slot::Streak { player }, &format!("STREAK x{}", state.shot_streak), HUD_TEXT_COLOR);
            }
            if !scaled {
                if let Some(name) = self.wardrobe.as_ref().and_then(|wardrobe| wardrobe.label(player)) {
                    draw_in_slot(ctx, &layout, Slot::Name { player }, &name, HUD_TEXT_COLOR);
                }
            }
            let icon = self.wardrobe.as_ref().map_or(state.hero.spec().life_icon_clip, |wardrobe| wardrobe.equipped(player).icon(player));
            if let Some(frame) = icon_sheet.clips.iter()
                .find(|(name, _)| name == icon)
                .and_then(|(_, clip)| clip.frame_indices.first())
            {
                let region = icon_sheet.grid.uv_rect(*frame);
                for index in 0..state.lives {
                    let box_rect = if scaled {
                        hud::phone_life_icon_box(player, index)
                    } else {
                        hud::life_icon_box(player, index)
                    };
                    let bounds = layout.place(box_rect);
                    ctx.ui.image_region(bounds, icon_sheet.texture.id, Color::WHITE, region);
                }
            }
        }

        let theme = ChaosTheme::for_mode(self.chaos_mode);
        let stage_tag = format!("L{}/{}", self.current_level + 1, crate::levels::LEVEL_COUNT);
        let banner_label = match theme.banner_text {
            Some(banner) => format!("{stage_tag} {banner}"),
            None => stage_tag,
        };
        let banner_color = if theme.banner_text.is_some() {
            Color::from(theme.banner_color)
        } else {
            HUD_TEXT_COLOR
        };
        if scaled {
            if let Some((notice, _)) = self.notice {
                draw_in_box(
                    ctx,
                    &layout,
                    hud::phone_banner_box(),
                    TextAlign::Center,
                    &notice_text(notice, self.mode, ctx.identities),
                    notice_color(notice),
                    font_size,
                );
            } else {
                draw_in_box(
                    ctx,
                    &layout,
                    hud::phone_banner_box(),
                    TextAlign::Center,
                    &banner_label,
                    banner_color,
                    font_size,
                );
            }
        } else {
            draw_in_slot(ctx, &layout, Slot::Banner, &banner_label, banner_color);
            if let Some((notice, _)) = self.notice {
                draw_in_slot(ctx, &layout, Slot::Transient, &notice_text(notice, self.mode, ctx.identities), notice_color(notice));
            }
        }
    }

    /// Game-over final-score line: one score in single player, both in co-op.
    fn final_score_line(&self, identities: &SeatIdentities) -> String {
        match self.mode {
            GameMode::SinglePlayer => {
                format!("Final score: {}", self.players[0].score)
            }
            GameMode::TwoPlayerCoop => {
                let scores = [PlayerId::P1, PlayerId::P2].map(|seat| {
                    let score = self.players.get(seat.index()).map_or(0, |player| player.score);
                    format!("{} {score}", identities.label(seat))
                });
                scores.join("   ")
            }
        }
    }
}

const HUD_TEXT_COLOR: Color = Color::new(0.96, 0.92, 0.84, 1.0);

/// Draw `text` in `slot`'s box, aligned as the slot reads.
fn draw_in_slot(ctx: &mut GameContext, layout: &HudLayout, slot: Slot, text: &str, color: Color) {
    draw_in_box(ctx, layout, hud::slot_box(slot), hud::slot_alignment(slot), text, color, HUD_FONT_SIZE);
}

fn draw_in_box(
    ctx: &mut GameContext,
    layout: &HudLayout,
    slot_rect: Rect,
    align: TextAlign,
    text: &str,
    color: Color,
    font_size: f32,
) {
    let bounds = layout.place(slot_rect);
    let size = font_size * layout.scale;
    let width = ctx.ui.measure_text_styled(text, size).x;
    let fitted = size * (bounds.width / width.max(1.0)).min(1.0);
    ctx.ui.label_in_bounds_styled(text, bounds, align, color, fitted, 0.0);
}

/// What the transient slot says. A clog reads as the jar's own complaint solo,
/// and names the player in co-op.
pub(crate) fn notice_text(notice: Notice, mode: GameMode, identities: &SeatIdentities) -> String {
    match notice {
        Notice::SaucerBonus(bonus) => format!("SAUCER +{bonus}"),
        Notice::AlaMoanSaved => format!("THE ALA-MOAN +{ALA_MOAN_POINTS}"),
        Notice::Sandwich(bonus) => format!("SANDWICH! +{bonus}"),
        Notice::ButterPals => "BUTTER TO THE RESCUE!".to_string(),
        Notice::Clogged { player } => match mode {
            GameMode::SinglePlayer => "CRUMBS IN THE JAR!".to_string(),
            GameMode::TwoPlayerCoop => format!("{} CLOGGED!", identities.label(PlayerId(player as u8))),
        },
    }
}

fn notice_color(notice: Notice) -> Color {
    match notice {
        Notice::SaucerBonus(_) => Color::from(SAUCER_BURST_COLOR),
        Notice::AlaMoanSaved | Notice::ButterPals | Notice::Sandwich(_) | Notice::Clogged { .. } => Color::from(PLAIN_CRUMB_COLOR),
    }
}

