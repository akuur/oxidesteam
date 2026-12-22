use crate::app::OxideSteamApp;
use crate::backend::BackendCommand;
use crate::models::{NavTab, ThemePreset};
use crate::theme;
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Vec2};

enum PaletteAction {
    SwitchTab(NavTab),
    OpenGame(u32),
    LaunchGame(u32),
    ToggleFriends,
    RescanLibrary,
    ReloadPlugins,
    ConnectAnon,
    OpenLogin,
    SetTheme(ThemePreset),
    OpenAddGame,
}

pub fn draw_modal(app: &mut OxideSteamApp, ctx: &egui::Context) {
    if !app.show_command_palette {
        return;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.show_command_palette = false;
        return;
    }

    let mut chosen: Option<PaletteAction> = None;

    egui::Window::new("Command Palette")
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, 110.0))
        .fixed_size(Vec2::new(560.0, 380.0))
        .frame(
            egui::Frame::new()
                .fill(theme::BG_PANEL)
                .stroke(Stroke::new(1.0, theme::BORDER_ACCENT))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(14)),
        )
        .show(ctx, |ui| {
            let te = ui.add_sized(
                [ui.available_width(), 32.0],
                egui::TextEdit::singleline(&mut app.palette_query)
                    .hint_text("Jump to game, tab, plugin, theme, or action… (Esc to close)")
                    .font(theme::font_regular(14.0)),
            );
            te.request_focus();
            ui.add_space(8.0);

            let q = app.palette_query.trim().to_lowercase();
            let mut items: Vec<(String, String, PaletteAction)> = vec![
                (
                    "Library".into(),
                    "Tab".into(),
                    PaletteAction::SwitchTab(NavTab::Library),
                ),
                (
                    "Store".into(),
                    "Tab".into(),
                    PaletteAction::SwitchTab(NavTab::Store),
                ),
                (
                    "Community / News".into(),
                    "Tab".into(),
                    PaletteAction::SwitchTab(NavTab::News),
                ),
                (
                    "Downloads & Depots".into(),
                    "Tab".into(),
                    PaletteAction::SwitchTab(NavTab::Downloads),
                ),
                (
                    "Plugins & Extensions".into(),
                    "Tab".into(),
                    PaletteAction::SwitchTab(NavTab::Plugins),
                ),
                (
                    "Running Processes & Servers".into(),
                    "Tab".into(),
                    PaletteAction::SwitchTab(NavTab::Servers),
                ),
                (
                    "Profile".into(),
                    "Tab".into(),
                    PaletteAction::SwitchTab(NavTab::Profile),
                ),
                (
                    "Settings & Diagnostics".into(),
                    "Tab".into(),
                    PaletteAction::SwitchTab(NavTab::Settings),
                ),
                (
                    "Rescan Local Library".into(),
                    "Action".into(),
                    PaletteAction::RescanLibrary,
                ),
                (
                    "Reload External Plugins".into(),
                    "Action".into(),
                    PaletteAction::ReloadPlugins,
                ),
                (
                    "Toggle Friends & Chat Drawer".into(),
                    "Action".into(),
                    PaletteAction::ToggleFriends,
                ),
                (
                    "Add a Game / Non-Steam Shortcut".into(),
                    "Action".into(),
                    PaletteAction::OpenAddGame,
                ),
                (
                    "Sign In / Manage Account".into(),
                    "Action".into(),
                    PaletteAction::OpenLogin,
                ),
                (
                    "Connect Anonymously to Steam CM".into(),
                    "Action".into(),
                    PaletteAction::ConnectAnon,
                ),
            ];
            for &preset in ThemePreset::ALL {
                items.push((
                    format!("Theme: {}", preset.label()),
                    "Theme".into(),
                    PaletteAction::SetTheme(preset),
                ));
            }
            for g in &app.games {
                items.push((
                    g.name.clone(),
                    if g.installed { "Installed" } else { "Game" }.into(),
                    PaletteAction::OpenGame(g.appid),
                ));
                if g.installed && !g.is_tool_or_runtime {
                    items.push((
                        format!("Play {}", g.name),
                        "Launch".into(),
                        PaletteAction::LaunchGame(g.appid),
                    ));
                }
            }

            items.retain(|(label, kind, _)| {
                q.is_empty()
                    || label.to_lowercase().contains(&q)
                    || kind.to_lowercase().contains(&q)
            });
            items.truncate(20);

            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            egui::ScrollArea::vertical()
                .max_height(310.0)
                .show(ui, |ui| {
                    for (idx, (label, kind, act)) in items.into_iter().enumerate() {
                        let resp = ui.add_sized(
                            [ui.available_width(), 28.0],
                            egui::Button::new(
                                RichText::new(label)
                                    .color(Color32::WHITE)
                                    .font(theme::font_medium(12.5)),
                            )
                            .fill(if idx == 0 {
                                theme::BG_ROW_SELECTED
                            } else {
                                Color32::TRANSPARENT
                            })
                            .corner_radius(CornerRadius::same(5)),
                        );
                        ui.painter().text(
                            egui::pos2(resp.rect.right() - 10.0, resp.rect.center().y),
                            egui::Align2::RIGHT_CENTER,
                            kind,
                            theme::font_regular(10.5),
                            theme::TEXT_MUTED,
                        );
                        if resp.clicked() || (enter && idx == 0) {
                            chosen = Some(act);
                            break;
                        }
                    }
                });
        });

    if let Some(act) = chosen {
        app.show_command_palette = false;
        match act {
            PaletteAction::SwitchTab(t) => app.switch_tab(t),
            PaletteAction::OpenGame(id) => app.select_library_game(id),
            PaletteAction::LaunchGame(id) => app.launch_game_by_id(id),
            PaletteAction::ToggleFriends => {
                app.settings.show_friends_drawer = !app.settings.show_friends_drawer;
                app.save_settings();
            }
            PaletteAction::RescanLibrary => {
                app.rescan_local();
                app.push_toast("Rescanning local Steam libraries", false);
            }
            PaletteAction::ReloadPlugins => {
                app.reload_plugins();
                app.apply_active_theme(ctx);
                app.push_toast("Reloaded plugins", false);
            }
            PaletteAction::ConnectAnon => app.backend.send(BackendCommand::ConnectAnonymous),
            PaletteAction::OpenLogin => app.show_login_modal = true,
            PaletteAction::SetTheme(p) => app.set_theme_preset(ctx, p),
            PaletteAction::OpenAddGame => app.show_add_game_modal = true,
        }
    }
}
