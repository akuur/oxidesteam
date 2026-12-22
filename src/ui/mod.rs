pub mod downloads;
pub mod friends;
pub mod icons;
pub mod library;
pub mod login;
pub mod news;
pub mod profile;
pub mod settings;
pub mod store;

use crate::app::OxideSteamApp;
use crate::backend::BackendCommand;
use crate::models::{CmConnectionState, NavTab, PersonaStatus, format_unix_time};
use crate::theme;
use egui::{
    Align, Color32, CornerRadius, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2, pos2,
};

/// Exact 2-row official Steam Desktop Client top chrome:
/// Row 1: Steam icon + Steam | View | Friends | Games | Help + Megaphone | Bell | Account pill
/// Row 2: <- -> history arrows + STORE | LIBRARY | COMMUNITY | <PROFILE>
pub fn draw_top_bar(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    let top_frame = egui::Frame::new()
        .fill(theme::CHROME_BG)
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x0f, 0x12, 0x17)))
        .inner_margin(Margin::symmetric(12, 0));

    egui::Panel::top("steam_top_chrome")
        .exact_size(70.0)
        .frame(top_frame)
        .show(ui, |ui| {
            // Subtle glossy top-to-bottom sheen just like official Steam client chrome
            let full = ui.max_rect();
            theme::paint_v_gradient(
                ui.painter(),
                full,
                Color32::from_rgb(0x1f, 0x24, 0x2d),
                theme::CHROME_BG,
            );

            ui.spacing_mut().item_spacing.y = 0.0;

            // ROW 1: Micro Menu Bar (26px) — split into non-overlapping left & right rects
            let (row1_rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
            let split_x = (row1_rect.right() - 250.0).max(row1_rect.left() + 260.0);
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

                // Crisp Steam crank logo
                let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                icons::draw_steam_logo(
                    ui.painter(),
                    logo_rect.center(),
                    7.5,
                    theme::TEXT_NAV_MICRO,
                );

                // Flat borderless Steam micro-menu styling (no box borders!)
                {
                    let v = ui.visuals_mut();
                    v.widgets.inactive.bg_fill = Color32::TRANSPARENT;
                    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                    v.widgets.inactive.bg_stroke = Stroke::NONE;
                    v.widgets.hovered.bg_stroke = Stroke::NONE;
                    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x2a, 0x31, 0x3d);
                    v.widgets.open.bg_stroke = Stroke::NONE;
                }

                ui.menu_button(
                    RichText::new("Steam")
                        .size(11.5)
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
                        .size(11.5)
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
                        if ui.button("Friends List").clicked() {
                            app.settings.show_friends_drawer = !app.settings.show_friends_drawer;
                            app.save_settings();
                            ui.close();
                        }
                    },
                );

                ui.menu_button(
                    RichText::new("Friends")
                        .size(11.5)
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
                        .size(11.5)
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
                        .size(11.5)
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
                        Color32::from_rgb(0x6d, 0x78, 0x85),
                    ),
                };

                let pill_resp = egui::Frame::new()
                    .fill(theme::CHROME_BTN)
                    .corner_radius(CornerRadius::same(2))
                    .inner_margin(Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            let (av, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                            ui.painter()
                                .rect_filled(av, CornerRadius::same(1), status_dot);
                            ui.label(RichText::new(acct_text).size(11.0).color(acct_color));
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
                if pill_resp.clicked() {
                    app.show_login_modal = true;
                }

                // Bell notifications button
                let (bell_r, bell_resp) =
                    ui.allocate_exact_size(Vec2::new(28.0, 20.0), Sense::click());
                ui.painter().rect_filled(
                    bell_r,
                    CornerRadius::same(2),
                    if bell_resp.hovered() || app.show_notifications_popup {
                        theme::CHROME_BTN_HOVER
                    } else {
                        theme::CHROME_BTN
                    },
                );
                icons::draw_bell(
                    ui.painter(),
                    bell_r.center(),
                    5.2,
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
                    ui.allocate_exact_size(Vec2::new(28.0, 20.0), Sense::click());
                ui.painter().rect_filled(
                    meg_r,
                    CornerRadius::same(2),
                    if meg_resp.hovered() {
                        theme::CHROME_BTN_HOVER
                    } else {
                        theme::CHROME_BTN
                    },
                );
                icons::draw_megaphone(ui.painter(), meg_r.center(), 5.5, theme::TEXT_SECONDARY);
                if meg_resp
                    .on_hover_text("What's New & Announcements")
                    .clicked()
                {
                    app.switch_tab(NavTab::News);
                }
            }

            // ROW 2: Primary Steam Navigation Bar (44px)
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), 44.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;

                    // Back / Forward history arrows
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let (back_r, back_resp) =
                            ui.allocate_exact_size(Vec2::new(24.0, 26.0), Sense::click());
                        let can_b = app.can_go_back();
                        let b_col = if can_b {
                            if back_resp.hovered() {
                                Color32::WHITE
                            } else {
                                theme::TEXT_PRIMARY
                            }
                        } else {
                            Color32::from_rgb(0x46, 0x4c, 0x56)
                        };
                        icons::draw_arrow_left(ui.painter(), back_r.center(), 5.5, b_col);
                        if back_resp.clicked() && can_b {
                            app.go_back();
                        }

                        let (fwd_r, fwd_resp) =
                            ui.allocate_exact_size(Vec2::new(24.0, 26.0), Sense::click());
                        let can_f = app.can_go_forward();
                        let f_col = if can_f {
                            if fwd_resp.hovered() {
                                Color32::WHITE
                            } else {
                                theme::TEXT_PRIMARY
                            }
                        } else {
                            Color32::from_rgb(0x46, 0x4c, 0x56)
                        };
                        icons::draw_arrow_right(ui.painter(), fwd_r.center(), 5.5, f_col);
                        if fwd_resp.clicked() && can_f {
                            app.go_forward();
                        }
                    });

                    // Exact Steam tab labels: STORE | LIBRARY | COMMUNITY | <USERNAME>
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
                            egui::Label::new(RichText::new(label).size(16.5).strong().color(
                                if active {
                                    theme::ACCENT_BLUE
                                } else {
                                    theme::TEXT_PRIMARY
                                },
                            ))
                            .sense(Sense::click()),
                        );
                        if resp.hovered() && !active {
                            ui.painter().text(
                                resp.rect.center(),
                                egui::Align2::CENTER_CENTER,
                                label,
                                egui::FontId::proportional(16.5),
                                Color32::WHITE,
                            );
                        }
                        if active {
                            let r = resp.rect;
                            ui.painter().rect_filled(
                                Rect::from_min_max(
                                    pos2(r.left(), r.bottom() + 2.0),
                                    pos2(r.right(), r.bottom() + 5.0),
                                ),
                                CornerRadius::same(1),
                                theme::ACCENT_BLUE,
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

                    // Far right subtle connection pill (clickable to open Sign-In or Downloads)
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (cm_label, cm_col) = match &app.cm_state {
                            CmConnectionState::SignedIn { server_count, .. } => {
                                (format!("CM {server_count}"), theme::INGAME_GREEN)
                            }
                            CmConnectionState::Anonymous { server_count, .. } => {
                                (format!("CM Anon ({server_count})"), theme::WARN_AMBER)
                            }
                            CmConnectionState::Connecting => {
                                ("CM…".to_string(), theme::ACCENT_BLUE_SOFT)
                            }
                            CmConnectionState::Error(_) => {
                                ("CM Err".to_string(), theme::DANGER_RED)
                            }
                            CmConnectionState::Disconnected => {
                                ("Offline".to_string(), theme::TEXT_MUTED)
                            }
                        };
                        let resp = ui.add(
                            egui::Label::new(
                                RichText::new(cm_label).size(11.0).color(theme::TEXT_MUTED),
                            )
                            .sense(Sense::click()),
                        );
                        let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                        ui.painter().circle_filled(dot_r.center(), 3.2, cm_col);
                        if resp.on_hover_text("Steam CM Connection Status").clicked() {
                            app.show_login_modal = true;
                        }
                    });
                },
            );
        });
}

/// Exact official Steam Desktop Client bottom bar:
/// Left: `+ ADD A GAME`   |   Center: `MANAGE DOWNLOADS`   |   Right: `FRIENDS & CHAT`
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
            ui.horizontal_centered(|ui| {
                // LEFT: + Add a Game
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
                                .size(12.0)
                                .color(theme::TEXT_SECONDARY),
                        );
                    })
                    .response
                    .interact(Sense::click());
                if add_resp.clicked() {
                    app.show_add_game_modal = true;
                }

                // RIGHT: Friends & Chat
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
                            ui.label(RichText::new(label).size(12.0).color(fg));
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

            // CENTERED: Manage Downloads (with live progress bar if downloading!)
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
                    egui::FontId::proportional(11.0),
                    theme::ACCENT_BLUE_SOFT,
                );
                let bar = Rect::from_min_max(
                    pos2(center_rect.left() + 30.0, center_rect.bottom() - 7.0),
                    pos2(center_rect.right() - 30.0, center_rect.bottom() - 3.0),
                );
                ui.painter().rect_filled(
                    bar,
                    CornerRadius::same(2),
                    Color32::from_rgb(0x28, 0x33, 0x42),
                );
                let fill_w = bar.width() * dl.progress();
                ui.painter().rect_filled(
                    Rect::from_min_size(bar.min, Vec2::new(fill_w, bar.height())),
                    CornerRadius::same(2),
                    theme::ACCENT_BLUE,
                );
            } else {
                let tx = center_rect.center();
                icons::draw_download_arrow(ui.painter(), pos2(tx.x - 62.0, tx.y), 5.0, dl_col);
                ui.painter().text(
                    pos2(tx.x + 8.0, tx.y),
                    egui::Align2::CENTER_CENTER,
                    "Manage Downloads",
                    egui::FontId::proportional(12.0),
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
                .fill(Color32::from_rgb(0x20, 0x25, 0x2e))
                .stroke(Stroke::new(1.0, theme::BORDER_ACCENT))
                .corner_radius(CornerRadius::same(3))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(300.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("NOTIFICATIONS")
                                .size(11.5)
                                .strong()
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
            .fill(Color32::from_rgb(0x23, 0x28, 0x32))
            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::same(18)),
    );
    let resp = modal.show(ctx, |ui| {
        ui.set_width(360.0);
        ui.heading(RichText::new("Add / Inspect a Steam App").size(16.0).strong());
        ui.add_space(6.0);
        ui.label(
            RichText::new("Enter any Steam App ID to inspect its PICS branches, manifests, and depots via Steam CM:")
                .size(12.0)
                .color(theme::TEXT_SECONDARY),
        );
        ui.add_space(8.0);
        ui.add_sized(
            [ui.available_width(), 28.0],
            egui::TextEdit::singleline(&mut app.add_game_appid_buf).hint_text("e.g. 480, 440, 105600"),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::primary_button(ui, "Inspect Depots", theme::ACCENT_BLUE, Vec2::new(124.0, 30.0)).clicked() {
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
                        .fill(Color32::from_rgb(0x21, 0x26, 0x2e))
                        .stroke(Stroke::new(1.0, accent))
                        .corner_radius(CornerRadius::same(2))
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(&toast.message)
                                    .size(12.0)
                                    .color(theme::TEXT_PRIMARY),
                            );
                        });
                }
            });
        });
}

/// Draw a cover-cropped image filling `rect` cleanly with optional rounding.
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
        ui.painter().image(tex.id(), rect, uv, Color32::WHITE);
    } else {
        ui.painter().rect_filled(rect, cr, theme::BG_CARD_HOVER);
        if !fallback_title.is_empty() {
            let short: String = fallback_title.chars().take(24).collect();
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                short,
                egui::FontId::proportional(12.0),
                theme::TEXT_SECONDARY,
            );
        }
    }
}
