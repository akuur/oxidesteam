pub mod downloads;
pub mod friends;
pub mod icons;
pub mod library;
pub mod login;
pub mod news;
pub mod palette;
pub mod plugins;
pub mod profile;
pub mod servers;
pub mod settings;
pub mod store;

use crate::app::OxideSteamApp;
use crate::backend::BackendCommand;
use crate::models::{CmConnectionState, NavTab, PersonaStatus, format_unix_time};
use crate::theme;
use egui::{
    Align, Color32, CornerRadius, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2, pos2,
};

/// Sleek 2-row flagship Steam-style desktop top chrome.
pub fn draw_top_bar(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    let top_frame = egui::Frame::new()
        .fill(theme::CHROME_BG)
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x0c, 0x0f, 0x14)))
        .inner_margin(Margin::symmetric(14, 0));

    egui::Panel::top("steam_top_chrome")
        .exact_size(72.0)
        .frame(top_frame)
        .show(ui, |ui| {
            let full = ui.max_rect();
            theme::paint_v_gradient(ui.painter(), full, theme::CHROME_TOP, theme::CHROME_BG);
            ui.painter().line_segment(
                [
                    pos2(full.left(), full.bottom() - 0.5),
                    pos2(full.right(), full.bottom() - 0.5),
                ],
                Stroke::new(1.0, Color32::from_white_alpha(12)),
            );

            ui.spacing_mut().item_spacing.y = 0.0;

            // ROW 1: Micro Menu Bar (26px) split cleanly into non-overlapping left/right rects
            let (row1_rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
            let split_x = (row1_rect.right() - 290.0).max(row1_rect.left() + 260.0);
            let left_r = Rect::from_min_max(row1_rect.min, pos2(split_x, row1_rect.bottom()));
            let right_r = Rect::from_min_max(pos2(split_x, row1_rect.top()), row1_rect.max);

            let mut left_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(left_r)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            left_ui.spacing_mut().item_spacing.x = 6.0;
            {
                let ui = &mut left_ui;
                let (logo_rect, logo_resp) =
                    ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                if let Some(tex) = &app.brand_logo {
                    egui::Image::from_texture(egui::load::SizedTexture::from_handle(tex))
                        .paint_at(ui, logo_rect);
                } else {
                    icons::draw_steam_logo(
                        ui.painter(),
                        logo_rect.center(),
                        7.2,
                        theme::ACCENT_BLUE_SOFT,
                    );
                }
                logo_resp.on_hover_text("OxideSteam");

                {
                    let v = ui.visuals_mut();
                    v.widgets.inactive.bg_fill = Color32::TRANSPARENT;
                    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                    v.widgets.inactive.bg_stroke = Stroke::NONE;
                    v.widgets.hovered.bg_stroke = Stroke::NONE;
                    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x26, 0x30, 0x3f);
                    v.widgets.open.bg_stroke = Stroke::NONE;
                }

                ui.menu_button(
                    RichText::new("Steam")
                        .font(theme::font_medium(11.2))
                        .color(theme::TEXT_NAV_MICRO),
                    |ui| {
                        if ui.button("Sign In / Manage Account…").clicked() {
                            app.show_login_modal = true;
                            ui.close();
                        }
                        if ui.button("Connect Anonymously to CM").clicked() {
                            app.backend.send(BackendCommand::ConnectAnonymous);
                            ui.close();
                        }
                        if app.cm_state.is_signed_in() && ui.button("Sign Out").clicked() {
                            app.backend.send(BackendCommand::SignOut);
                            ui.close();
                        }
                        ui.separator();
                        if ui.button("Settings").clicked() {
                            app.switch_tab(NavTab::Settings);
                            ui.close();
                        }
                        if ui.button("Plugins & Extensions").clicked() {
                            app.switch_tab(NavTab::Plugins);
                            ui.close();
                        }
                        if ui.button("Processes & Servers").clicked() {
                            app.switch_tab(NavTab::Servers);
                            ui.close();
                        }
                        if ui.button("Command Palette (Ctrl+K)").clicked() {
                            app.show_command_palette = true;
                            app.palette_query.clear();
                            ui.close();
                        }
                        if ui.button("Rescan Local Library").clicked() {
                            app.rescan_local();
                            ui.close();
                        }
                        ui.separator();
                        if ui.button("Exit").clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    },
                );

                ui.menu_button(
                    RichText::new("View")
                        .font(theme::font_medium(11.2))
                        .color(theme::TEXT_NAV_MICRO),
                    |ui| {
                        if ui.button("Library").clicked() {
                            app.go_library_home();
                            ui.close();
                        }
                        if ui.button("Store").clicked() {
                            app.switch_tab(NavTab::Store);
                            ui.close();
                        }
                        if ui.button("Community / News").clicked() {
                            app.switch_tab(NavTab::News);
                            ui.close();
                        }
                        if ui.button("Profile").clicked() {
                            app.switch_tab(NavTab::Profile);
                            ui.close();
                        }
                        ui.separator();
                        if ui.button("Downloads").clicked() {
                            app.switch_tab(NavTab::Downloads);
                            ui.close();
                        }
                        if ui.button("Plugins & Extensions").clicked() {
                            app.switch_tab(NavTab::Plugins);
                            ui.close();
                        }
                        if ui.button("Running Games & Servers").clicked() {
                            app.switch_tab(NavTab::Servers);
                            ui.close();
                        }
                        if ui.button("Friends List").clicked() {
                            app.settings.show_friends_drawer = !app.settings.show_friends_drawer;
                            app.save_settings();
                            ui.close();
                        }
                    },
                );

                ui.menu_button(
                    RichText::new("Friends")
                        .font(theme::font_medium(11.2))
                        .color(theme::TEXT_NAV_MICRO),
                    |ui| {
                        if ui.button("View Friends List").clicked() {
                            app.settings.show_friends_drawer = true;
                            app.save_settings();
                            ui.close();
                        }
                        ui.separator();
                        for st in [
                            PersonaStatus::Online,
                            PersonaStatus::Away,
                            PersonaStatus::Busy,
                            PersonaStatus::Invisible,
                        ] {
                            if ui.button(st.label()).clicked() {
                                app.set_self_status(st);
                                ui.close();
                            }
                        }
                    },
                );

                ui.menu_button(
                    RichText::new("Games")
                        .font(theme::font_medium(11.2))
                        .color(theme::TEXT_NAV_MICRO),
                    |ui| {
                        if ui.button("View Games Library").clicked() {
                            app.go_library_home();
                            ui.close();
                        }
                        if ui.button("Inspect App Depots…").clicked() {
                            app.switch_tab(NavTab::Downloads);
                            app.show_depot_inspector = true;
                            ui.close();
                        }
                        if ui.button("Add a Game / Inspect ID…").clicked() {
                            app.show_add_game_modal = true;
                            ui.close();
                        }
                        if app.cm_state.is_signed_in() && ui.button("Sync Owned Games").clicked() {
                            app.backend.send(BackendCommand::SyncOwnedGames);
                            ui.close();
                        }
                    },
                );

                ui.menu_button(
                    RichText::new("Help")
                        .font(theme::font_medium(11.2))
                        .color(theme::TEXT_NAV_MICRO),
                    |ui| {
                        if ui.button("System & Steam Diagnostics").clicked() {
                            app.switch_tab(NavTab::Settings);
                            ui.close();
                        }
                        if ui.button("Steam Store in Browser").clicked() {
                            let _ = open::that("https://store.steampowered.com/");
                            ui.close();
                        }
                    },
                );
            }

            let mut right_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(right_r)
                    .layout(Layout::right_to_left(Align::Center)),
            );
            right_ui.spacing_mut().item_spacing.x = 6.0;
            {
                let ui = &mut right_ui;

                // Account pill
                let (acct_text, acct_color, status_dot) = match &app.cm_state {
                    CmConnectionState::SignedIn { persona_name, .. } => (
                        persona_name.clone(),
                        theme::ONLINE_CYAN,
                        theme::persona_color(app.self_status, false),
                    ),
                    CmConnectionState::Anonymous { .. } => (
                        "anonymous".to_string(),
                        theme::WARN_AMBER,
                        theme::WARN_AMBER,
                    ),
                    CmConnectionState::Connecting => (
                        "connecting…".to_string(),
                        theme::ACCENT_BLUE_SOFT,
                        theme::ACCENT_BLUE_SOFT,
                    ),
                    _ => (
                        "Sign In".to_string(),
                        theme::TEXT_PRIMARY,
                        Color32::from_rgb(0x6d, 0x78, 0x87),
                    ),
                };

                let pill_resp = egui::Frame::new()
                    .fill(theme::CHROME_BTN)
                    .stroke(Stroke::new(1.0, Color32::from_white_alpha(14)))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(8, 2))
                    .show(ui, |ui| {
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            let (av, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                            if let CmConnectionState::SignedIn {
                                avatar_hash: Some(h),
                                ..
                            } = &app.cm_state
                            {
                                let url = format!("https://avatars.steamstatic.com/{h}_medium.jpg");
                                let tex = app.images.get_or_load(&url);
                                paint_cover_image(ui, av, tex, "", 2);
                            } else {
                                ui.painter().rect_filled(av, 2.0, status_dot);
                            }
                            ui.label(
                                RichText::new(acct_text)
                                    .font(theme::font_medium(11.0))
                                    .color(acct_color),
                            );
                            let (ch, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                            icons::draw_chevron_down(
                                ui.painter(),
                                ch.center(),
                                2.8,
                                theme::TEXT_SECONDARY,
                            );
                        });
                    })
                    .response
                    .interact(Sense::click());
                if pill_resp.hovered() {
                    ui.painter().rect_stroke(
                        pill_resp.rect,
                        CornerRadius::same(4),
                        Stroke::new(1.0, theme::BORDER_ACCENT),
                        egui::StrokeKind::Inside,
                    );
                }
                if pill_resp.clicked() {
                    app.show_login_modal = true;
                }

                // Quick Settings gear icon
                let (gear_r, gear_resp) =
                    ui.allocate_exact_size(Vec2::new(26.0, 20.0), Sense::click());
                ui.painter().rect_filled(
                    gear_r,
                    CornerRadius::same(4),
                    if gear_resp.hovered() || app.active_tab == NavTab::Settings {
                        theme::CHROME_BTN_HOVER
                    } else {
                        theme::CHROME_BTN
                    },
                );
                icons::draw_gear(
                    ui.painter(),
                    gear_r.center(),
                    5.0,
                    if app.active_tab == NavTab::Settings {
                        theme::ACCENT_BLUE_SOFT
                    } else {
                        theme::TEXT_SECONDARY
                    },
                );
                if gear_resp.on_hover_text("Settings & Diagnostics").clicked() {
                    app.switch_tab(NavTab::Settings);
                }

                // Quick Plugins button
                let plug_active = app.active_tab == NavTab::Plugins;
                let (pl_r, pl_resp) = ui.allocate_exact_size(Vec2::new(56.0, 20.0), Sense::click());
                ui.painter().rect_filled(
                    pl_r,
                    CornerRadius::same(4),
                    if pl_resp.hovered() || plug_active {
                        theme::CHROME_BTN_HOVER
                    } else {
                        theme::CHROME_BTN
                    },
                );
                ui.painter().text(
                    pl_r.center(),
                    egui::Align2::CENTER_CENTER,
                    "Plugins",
                    theme::font_medium(10.5),
                    if plug_active {
                        theme::ACCENT_CYAN
                    } else {
                        theme::TEXT_SECONDARY
                    },
                );
                if pl_resp
                    .on_hover_text("Plugins, Themes, ProtonDB & Storage Analyzer")
                    .clicked()
                {
                    app.switch_tab(NavTab::Plugins);
                }

                // Quick Command Palette button (Ctrl+K)
                let (kp_r, kp_resp) = ui.allocate_exact_size(Vec2::new(48.0, 20.0), Sense::click());
                ui.painter().rect_filled(
                    kp_r,
                    CornerRadius::same(4),
                    if kp_resp.hovered() {
                        theme::CHROME_BTN_HOVER
                    } else {
                        theme::CHROME_BTN
                    },
                );
                ui.painter().text(
                    kp_r.center(),
                    egui::Align2::CENTER_CENTER,
                    "Ctrl+K",
                    theme::font_medium(9.5),
                    theme::TEXT_MUTED,
                );
                if kp_resp.on_hover_text("Quick Command Palette").clicked() {
                    app.show_command_palette = true;
                    app.palette_query.clear();
                }

                // Bell notifications button
                let (bell_r, bell_resp) =
                    ui.allocate_exact_size(Vec2::new(26.0, 20.0), Sense::click());
                ui.painter().rect_filled(
                    bell_r,
                    CornerRadius::same(4),
                    if bell_resp.hovered() || app.show_notifications_popup {
                        theme::CHROME_BTN_HOVER
                    } else {
                        theme::CHROME_BTN
                    },
                );
                icons::draw_bell(
                    ui.painter(),
                    bell_r.center(),
                    5.0,
                    if app.unread_notifications > 0 {
                        theme::INGAME_GREEN
                    } else {
                        theme::TEXT_SECONDARY
                    },
                );
                if app.unread_notifications > 0 {
                    ui.painter().circle_filled(
                        pos2(bell_r.right() - 6.0, bell_r.top() + 5.0),
                        3.0,
                        theme::INGAME_GREEN,
                    );
                }
                if bell_resp.on_hover_text("Notifications").clicked() {
                    app.show_notifications_popup = !app.show_notifications_popup;
                    app.unread_notifications = 0;
                }

                // Megaphone "What's New" button
                let (meg_r, meg_resp) =
                    ui.allocate_exact_size(Vec2::new(26.0, 20.0), Sense::click());
                ui.painter().rect_filled(
                    meg_r,
                    CornerRadius::same(4),
                    if meg_resp.hovered() {
                        theme::CHROME_BTN_HOVER
                    } else {
                        theme::CHROME_BTN
                    },
                );
                icons::draw_megaphone(ui.painter(), meg_r.center(), 5.2, theme::TEXT_SECONDARY);
                if meg_resp
                    .on_hover_text("What's New & Announcements")
                    .clicked()
                {
                    app.switch_tab(NavTab::News);
                }
            }

            // ROW 2: Primary Steam Navigation Bar (46px)
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), 46.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 22.0;

                    // Back / Forward history arrows
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let (back_r, back_resp) =
                            ui.allocate_exact_size(Vec2::new(24.0, 26.0), Sense::click());
                        let can_b = app.can_go_back();
                        if back_resp.hovered() && can_b {
                            ui.painter()
                                .rect_filled(back_r, 4.0, Color32::from_white_alpha(16));
                        }
                        let b_col = if can_b {
                            if back_resp.hovered() {
                                Color32::WHITE
                            } else {
                                theme::TEXT_PRIMARY
                            }
                        } else {
                            Color32::from_rgb(0x41, 0x4b, 0x58)
                        };
                        icons::draw_arrow_left(ui.painter(), back_r.center(), 5.5, b_col);
                        if back_resp.clicked() && can_b {
                            app.go_back();
                        }

                        let (fwd_r, fwd_resp) =
                            ui.allocate_exact_size(Vec2::new(24.0, 26.0), Sense::click());
                        let can_f = app.can_go_forward();
                        if fwd_resp.hovered() && can_f {
                            ui.painter()
                                .rect_filled(fwd_r, 4.0, Color32::from_white_alpha(16));
                        }
                        let f_col = if can_f {
                            if fwd_resp.hovered() {
                                Color32::WHITE
                            } else {
                                theme::TEXT_PRIMARY
                            }
                        } else {
                            Color32::from_rgb(0x41, 0x4b, 0x58)
                        };
                        icons::draw_arrow_right(ui.painter(), fwd_r.center(), 5.5, f_col);
                        if fwd_resp.clicked() && can_f {
                            app.go_forward();
                        }
                    });

                    let profile_label = match &app.cm_state {
                        CmConnectionState::SignedIn { persona_name, .. } => {
                            persona_name.to_uppercase()
                        }
                        _ => "PROFILE".to_string(),
                    };

                    let tabs: [(NavTab, &str); 4] = [
                        (NavTab::Store, "STORE"),
                        (NavTab::Library, "LIBRARY"),
                        (NavTab::News, "COMMUNITY"),
                        (NavTab::Profile, &profile_label),
                    ];

                    for (tab, label) in tabs {
                        let active = app.active_tab == tab;
                        let resp = ui.add(
                            egui::Label::new(
                                RichText::new(label).font(theme::font_bold(15.5)).color(
                                    if active {
                                        theme::ACCENT_CYAN
                                    } else {
                                        theme::TEXT_SECONDARY
                                    },
                                ),
                            )
                            .sense(Sense::click()),
                        );
                        let ht = ui
                            .ctx()
                            .animate_bool_responsive(resp.id, resp.hovered() || active);
                        if resp.hovered() && !active {
                            ui.painter().text(
                                resp.rect.center(),
                                egui::Align2::CENTER_CENTER,
                                label,
                                theme::font_bold(15.5),
                                Color32::WHITE,
                            );
                        }
                        if active {
                            let ul = Rect::from_min_max(
                                pos2(resp.rect.left(), resp.rect.bottom() + 4.0),
                                pos2(resp.rect.right(), resp.rect.bottom() + 7.0),
                            );
                            theme::paint_colored_glow(
                                ui.painter(),
                                ul,
                                CornerRadius::same(2),
                                theme::ACCENT_BLUE,
                                8,
                                120,
                                0,
                            );
                            ui.painter()
                                .rect_filled(ul, CornerRadius::same(2), theme::ACCENT_CYAN);
                        } else if ht > 0.01 {
                            let ul = Rect::from_min_max(
                                pos2(resp.rect.left(), resp.rect.bottom() + 4.0),
                                pos2(resp.rect.right(), resp.rect.bottom() + 6.0),
                            );
                            ui.painter().rect_filled(
                                ul,
                                CornerRadius::same(1),
                                Color32::from_white_alpha((ht * 65.0) as u8),
                            );
                        }
                        if resp.clicked() {
                            if tab == NavTab::Library {
                                app.go_library_home();
                            } else {
                                app.switch_tab(tab);
                            }
                        }
                    }

                    // Far right connection status chip
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (cm_label, cm_col) = match &app.cm_state {
                            CmConnectionState::SignedIn { server_count, .. } => {
                                (format!("CM Online · {server_count}"), theme::INGAME_GREEN)
                            }
                            CmConnectionState::Anonymous { server_count, .. } => {
                                (format!("CM Anon · {server_count}"), theme::WARN_AMBER)
                            }
                            CmConnectionState::Connecting => {
                                ("Connecting…".to_string(), theme::ACCENT_BLUE_SOFT)
                            }
                            CmConnectionState::Error(_) => {
                                ("CM Error".to_string(), theme::DANGER_RED)
                            }
                            CmConnectionState::Disconnected => {
                                ("Offline".to_string(), theme::TEXT_MUTED)
                            }
                        };
                        let resp = egui::Frame::new()
                            .fill(Color32::from_rgb(0x18, 0x20, 0x2b))
                            .stroke(Stroke::new(1.0, Color32::from_white_alpha(12)))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::symmetric(9, 3))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0;
                                    let (dot_r, _) =
                                        ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                    if app.cm_state.is_connected() {
                                        theme::paint_radial_glow(
                                            ui.painter(),
                                            dot_r.center(),
                                            7.0,
                                            Color32::from_rgba_unmultiplied(
                                                cm_col.r(),
                                                cm_col.g(),
                                                cm_col.b(),
                                                120,
                                            ),
                                            Color32::TRANSPARENT,
                                        );
                                    }
                                    ui.painter().circle_filled(dot_r.center(), 3.0, cm_col);
                                    ui.label(
                                        RichText::new(cm_label)
                                            .font(theme::font_medium(10.5))
                                            .color(theme::TEXT_SECONDARY),
                                    );
                                });
                            })
                            .response
                            .interact(Sense::click());
                        if resp.on_hover_text("Steam CM Connection Status").clicked() {
                            app.show_login_modal = true;
                        }
                    });
                },
            );
        });
}

/// Sleek bottom bar: `+ Add a Game` | centered `Manage Downloads` | `Friends & Chat`
pub fn draw_bottom_bar(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    let frame = egui::Frame::new()
        .fill(theme::CHROME_BG)
        .stroke(Stroke::new(1.0, theme::CHROME_BORDER))
        .inner_margin(Margin::symmetric(14, 0));

    egui::Panel::bottom("steam_bottom_bar")
        .exact_size(34.0)
        .frame(frame)
        .show(ui, |ui| {
            let full = ui.max_rect();
            theme::paint_specular_top(ui.painter(), full, 0.0, 12);

            ui.horizontal_centered(|ui| {
                let add_resp = ui
                    .horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (ic, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                        icons::draw_plus_square(
                            ui.painter(),
                            ic.center(),
                            5.5,
                            theme::TEXT_SECONDARY,
                        );
                        ui.label(
                            RichText::new("Add a Game")
                                .font(theme::font_medium(11.5))
                                .color(theme::TEXT_SECONDARY),
                        );
                    })
                    .response
                    .interact(Sense::click());
                if add_resp.clicked() {
                    app.show_add_game_modal = true;
                }

                ui.add_space(14.0);
                let running_n = app.process_snapshots.iter().filter(|p| p.alive).count();
                let srv_label = if running_n > 0 {
                    format!("{running_n} Running · Servers")
                } else {
                    "Servers & Running".to_string()
                };
                let srv_col = if running_n > 0 {
                    theme::INGAME_GREEN
                } else if app.active_tab == NavTab::Servers {
                    theme::ACCENT_CYAN
                } else {
                    theme::TEXT_SECONDARY
                };
                let srv_resp = ui.add(
                    egui::Label::new(
                        RichText::new(srv_label)
                            .font(theme::font_medium(11.0))
                            .color(srv_col),
                    )
                    .sense(Sense::click()),
                );
                if srv_resp.clicked() {
                    app.switch_tab(NavTab::Servers);
                }

                if app.self_pss_bytes > 0 {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(format!(
                            "{} RAM",
                            crate::models::format_bytes(app.self_pss_bytes)
                        ))
                        .font(theme::font_mono(10.0))
                        .color(theme::TEXT_MUTED),
                    );
                }

                // Compact MPRIS Media Mini-Player (Linux D-Bus)
                if app.settings.show_media_player
                    && let Some(track) = app.media_track.clone()
                {
                    ui.add_space(12.0);
                    let short_title: String = track.title.chars().take(22).collect();
                    let svc = track.service.clone();
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        if ui.small_button("<").on_hover_text("Previous").clicked() {
                            crate::backend::mpris::send_action(
                                &svc,
                                crate::backend::mpris::MediaAction::Previous,
                            );
                        }
                        if ui
                            .small_button(if track.playing { "||" } else { ">" })
                            .on_hover_text(if track.playing { "Pause" } else { "Play" })
                            .clicked()
                        {
                            crate::backend::mpris::send_action(
                                &svc,
                                crate::backend::mpris::MediaAction::PlayPause,
                            );
                        }
                        if ui.small_button(">").on_hover_text("Next").clicked() {
                            crate::backend::mpris::send_action(
                                &svc,
                                crate::backend::mpris::MediaAction::Next,
                            );
                        }
                        let lbl = if track.artist.is_empty() {
                            short_title
                        } else {
                            format!(
                                "{short_title} - {}",
                                track.artist.chars().take(12).collect::<String>()
                            )
                        };
                        ui.label(RichText::new(lbl).size(10.5).color(theme::ACCENT_BLUE_SOFT))
                            .on_hover_text(format!("{} — {}", track.player_name, track.title));
                    });
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let unread: u32 = app.friends.iter().map(|f| f.unread_count).sum();
                    let label = if unread > 0 {
                        format!("Friends & Chat ({unread})")
                    } else {
                        "Friends & Chat".to_string()
                    };
                    let fg = if app.settings.show_friends_drawer || unread > 0 {
                        theme::ONLINE_CYAN
                    } else {
                        theme::TEXT_SECONDARY
                    };
                    let resp = ui
                        .horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(
                                RichText::new(label)
                                    .font(theme::font_medium(11.5))
                                    .color(fg),
                            );
                            let (ic, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            icons::draw_friends_icon(ui.painter(), ic.center(), 7.5, fg);
                        })
                        .response
                        .interact(Sense::click());
                    if resp.clicked() {
                        app.settings.show_friends_drawer = !app.settings.show_friends_drawer;
                        app.save_settings();
                    }
                });
            });

            let active_dl = app.downloads.iter().find(|d| d.status.is_active()).cloned();
            let center_rect = Rect::from_center_size(full.center(), Vec2::new(260.0, 24.0));
            let dl_resp = ui.interact(
                center_rect,
                ui.scope_id().with("bottom_manage_dl"),
                Sense::click(),
            );
            let dl_col = if dl_resp.hovered() || app.active_tab == NavTab::Downloads {
                Color32::WHITE
            } else {
                theme::TEXT_SECONDARY
            };
            if let Some(dl) = active_dl {
                let text = format!("DOWNLOADING {} ({:.0}%)", dl.name, dl.progress() * 100.0);
                ui.painter().text(
                    pos2(center_rect.center().x, center_rect.top() + 7.0),
                    egui::Align2::CENTER_CENTER,
                    text,
                    theme::font_bold(10.5),
                    theme::ACCENT_CYAN,
                );
                let bar = Rect::from_min_max(
                    pos2(center_rect.left() + 30.0, center_rect.bottom() - 7.0),
                    pos2(center_rect.right() - 30.0, center_rect.bottom() - 3.0),
                );
                ui.painter().rect_filled(
                    bar,
                    CornerRadius::same(2),
                    Color32::from_rgb(0x22, 0x2d, 0x3b),
                );
                let fill_w = bar.width() * dl.progress();
                ui.painter().rect_filled(
                    Rect::from_min_size(bar.min, Vec2::new(fill_w, bar.height())),
                    CornerRadius::same(2),
                    theme::ACCENT_CYAN,
                );
            } else {
                let tx = center_rect.center();
                icons::draw_download_arrow(ui.painter(), pos2(tx.x - 63.0, tx.y), 5.0, dl_col);
                ui.painter().text(
                    pos2(tx.x + 8.0, tx.y),
                    egui::Align2::CENTER_CENTER,
                    "Manage Downloads",
                    theme::font_medium(11.5),
                    dl_col,
                );
            }
            if dl_resp.clicked() {
                app.switch_tab(NavTab::Downloads);
            }
        });
}

pub fn draw_notifications_popup(app: &mut OxideSteamApp, ctx: &egui::Context) {
    if !app.show_notifications_popup {
        return;
    }
    egui::Area::new(egui::Id::unique("steam_notifications_area"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0, 32.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(0x18, 0x20, 0x2b))
                .stroke(Stroke::new(1.0, theme::BORDER_ACCENT))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(300.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("NOTIFICATIONS")
                                .font(theme::font_bold(11.0))
                                .color(theme::TEXT_PRIMARY),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("Close").clicked() {
                                app.show_notifications_popup = false;
                            }
                            if ui.small_button("Clear").clicked() {
                                app.notification_log.clear();
                            }
                        });
                    });
                    ui.separator();
                    if app.notification_log.is_empty() {
                        ui.label(
                            RichText::new("You're all caught up.")
                                .size(12.0)
                                .color(theme::TEXT_MUTED),
                        );
                    } else {
                        egui::ScrollArea::vertical()
                            .max_height(240.0)
                            .show(ui, |ui| {
                                for (msg, is_err, ts) in app.notification_log.iter().rev().take(15)
                                {
                                    let col = if *is_err {
                                        theme::DANGER_RED
                                    } else {
                                        theme::TEXT_SECONDARY
                                    };
                                    ui.label(
                                        RichText::new(format!(
                                            "[{}] {}",
                                            format_unix_time(*ts),
                                            msg
                                        ))
                                        .size(11.5)
                                        .color(col),
                                    );
                                    ui.add_space(3.0);
                                }
                            });
                    }
                });
        });
}

pub fn draw_add_game_modal(app: &mut OxideSteamApp, ctx: &egui::Context) {
    if !app.show_add_game_modal {
        return;
    }
    let modal = egui::Modal::new(egui::Id::unique("steam_add_game_modal")).frame(
        egui::Frame::new()
            .fill(Color32::from_rgb(0x18, 0x20, 0x2c))
            .stroke(Stroke::new(1.0, theme::BORDER_ACCENT))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(20)),
    );
    let resp = modal.show(ctx, |ui| {
        ui.set_width(370.0);
        ui.label(
            RichText::new("Add / Inspect a Steam App")
                .font(theme::font_bold(17.0))
                .color(Color32::WHITE),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Enter any Steam App ID to inspect its PICS branches, manifests, and depots via Steam CM:",
            )
            .size(12.0)
            .color(theme::TEXT_SECONDARY),
        );
        ui.add_space(8.0);
        ui.add_sized(
            [ui.available_width(), 30.0],
            egui::TextEdit::singleline(&mut app.add_game_appid_buf)
                .hint_text("e.g. 480, 440, 105600"),
        );
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if theme::primary_button(ui, "Inspect Depots", theme::ACCENT_BLUE, Vec2::new(128.0, 32.0))
                .clicked()
            {
                if let Ok(appid) = app.add_game_appid_buf.trim().parse::<u32>() {
                    app.show_add_game_modal = false;
                    app.open_depot_inspector(appid);
                } else {
                    app.push_toast("Enter a valid numeric App ID".to_string(), true);
                }
            }
            if theme::secondary_button(ui, "Open Store").clicked()
                && let Ok(appid) = app.add_game_appid_buf.trim().parse::<u32>()
            {
                app.show_add_game_modal = false;
                app.open_store_details(appid);
            }
            if theme::secondary_button(ui, "Cancel").clicked() {
                app.show_add_game_modal = false;
            }
        });

        ui.add_space(14.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(
            RichText::new("Add Non-Steam Shortcut")
                .font(theme::font_bold(14.5))
                .color(Color32::WHITE),
        );
        ui.add_space(4.0);
        ui.add_sized(
            [ui.available_width(), 26.0],
            egui::TextEdit::singleline(&mut app.add_shortcut_name_buf).hint_text("Display name"),
        );
        ui.add_space(4.0);
        ui.add_sized(
            [ui.available_width(), 26.0],
            egui::TextEdit::singleline(&mut app.add_shortcut_exe_buf)
                .hint_text("Executable path (e.g. /usr/bin/retroarch)"),
        );
        ui.add_space(4.0);
        ui.add_sized(
            [ui.available_width(), 26.0],
            egui::TextEdit::singleline(&mut app.add_shortcut_args_buf)
                .hint_text("Optional launch arguments"),
        );
        ui.add_space(8.0);
        if theme::primary_button(
            ui,
            "Add Shortcut",
            theme::PLAY_GREEN,
            Vec2::new(124.0, 28.0),
        )
        .clicked()
        {
            let name = app.add_shortcut_name_buf.trim().to_string();
            let exe = std::path::PathBuf::from(app.add_shortcut_exe_buf.trim());
            let args = app.add_shortcut_args_buf.trim().to_string();
            if name.is_empty() || app.add_shortcut_exe_buf.trim().is_empty() {
                app.push_toast("Enter both shortcut name and executable path", true);
            } else {
                app.add_non_steam_shortcut(name, exe, args);
                app.add_shortcut_name_buf.clear();
                app.add_shortcut_exe_buf.clear();
                app.add_shortcut_args_buf.clear();
                app.show_add_game_modal = false;
            }
        }
    });
    if resp.should_close() {
        app.show_add_game_modal = false;
    }
}

pub fn draw_toasts(app: &OxideSteamApp, ctx: &egui::Context) {
    if app.toasts.is_empty() {
        return;
    }
    egui::Area::new(egui::Id::unique("toast_overlay"))
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-16.0, -44.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.set_max_width(360.0);
                for toast in app.toasts.iter().rev().take(3) {
                    let accent = if toast.is_error {
                        theme::DANGER_RED
                    } else {
                        theme::INGAME_GREEN
                    };
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x18, 0x21, 0x2d))
                        .stroke(Stroke::new(1.0, accent))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(14, 9))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(&toast.message)
                                    .font(theme::font_medium(12.0))
                                    .color(theme::TEXT_PRIMARY),
                            );
                        });
                }
            });
        });
}

/// Anti-aliased rounded cover-crop image painter using `egui::Image::corner_radius`.
pub fn paint_cover_image(
    ui: &egui::Ui,
    rect: Rect,
    texture: Option<&egui::TextureHandle>,
    fallback_title: &str,
    rounding: u8,
) {
    let cr = CornerRadius::same(rounding);
    if let Some(tex) = texture {
        let [tw, th] = tex.resolution();
        let tex_aspect = tw as f32 / (th.max(1) as f32);
        let dst_aspect = rect.width() / rect.height().max(1.0);
        let uv = if tex_aspect > dst_aspect {
            let crop = (dst_aspect / tex_aspect) * 0.5;
            Rect::from_min_max(pos2(0.5 - crop, 0.0), pos2(0.5 + crop, 1.0))
        } else {
            let crop = (tex_aspect / dst_aspect) * 0.5;
            Rect::from_min_max(pos2(0.0, 0.5 - crop), pos2(1.0, 0.5 + crop))
        };
        egui::Image::from_texture(egui::load::SizedTexture::from_handle(tex))
            .uv(uv)
            .corner_radius(cr)
            .paint_at(ui, rect);
    } else {
        ui.painter().rect_filled(rect, cr, theme::BG_CARD_HOVER);
        if !fallback_title.is_empty() {
            let short: String = fallback_title.chars().take(24).collect();
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                short,
                theme::font_medium(12.0),
                theme::TEXT_SECONDARY,
            );
        }
    }
}
