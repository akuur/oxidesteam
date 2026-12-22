use crate::app::OxideSteamApp;
use crate::models::{CmConnectionState, PersonaStatus, format_unix_time};
use crate::theme;
use crate::ui::icons;
use egui::{Align, Color32, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2, pos2};

/// Exact official Steam Friends & Chat dark slate drawer (#1c2026) with cyan/lime persona stripes.
pub fn draw_drawer(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    let frame = egui::Frame::new()
        .fill(Color32::from_rgb(0x1b, 0x1f, 0x26))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x10, 0x13, 0x18)))
        .inner_margin(Margin::same(0));

    egui::Panel::right("steam_friends_drawer")
        .resizable(true)
        .default_size(285.0)
        .size_range(240.0..=400.0)
        .frame(frame)
        .show(ui, |ui| {
            // Friends header bar
            let header_col = Color32::from_rgb(0x21, 0x26, 0x30);
            egui::Frame::new()
                .fill(header_col)
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let status_col = match &app.cm_state {
                            CmConnectionState::SignedIn { .. } => theme::persona_color(app.self_status, false),
                            _ => theme::TEXT_MUTED,
                        };
                        let (av_r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                        ui.painter().rect_filled(av_r, 0.0, Color32::from_rgb(0x2b, 0x34, 0x42));
                        ui.painter().rect_filled(
                            Rect::from_min_size(av_r.right_top() - egui::vec2(3.0, 0.0), Vec2::new(3.0, 30.0)),
                            0.0,
                            status_col,
                        );

                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            let name = match &app.cm_state {
                                CmConnectionState::SignedIn { persona_name, .. } => persona_name.clone(),
                                _ => "Not Signed In".to_string(),
                            };
                            ui.label(RichText::new(name).size(12.5).strong().color(if app.cm_state.is_signed_in() { theme::ONLINE_CYAN } else { theme::TEXT_SECONDARY }));
                            if app.cm_state.is_signed_in() {
                                let prev = app.self_status;
                                egui::ComboBox::from_id_salt("friends_self_status")
                                    .width(86.0)
                                    .selected_text(app.self_status.label())
                                    .show_ui(ui, |ui| {
                                        for st in [PersonaStatus::Online, PersonaStatus::Away, PersonaStatus::Busy, PersonaStatus::Invisible] {
                                            ui.selectable_value(&mut app.self_status, st, st.label());
                                        }
                                    });
                                if app.self_status != prev {
                                    app.set_self_status(app.self_status);
                                }
                            } else {
                                ui.label(RichText::new("Offline").size(10.5).color(theme::TEXT_MUTED));
                            }
                        });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (xr, xresp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                            icons::draw_close_x(ui.painter(), xr.center(), 4.5, if xresp.hovered() { Color32::WHITE } else { theme::TEXT_MUTED });
                            if xresp.clicked() {
                                app.settings.show_friends_drawer = false;
                                app.save_settings();
                            }
                        });
                    });
                });

            if !app.cm_state.is_signed_in() {
                egui::Frame::new().inner_margin(Margin::same(18)).show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(28.0);
                        ui.label(RichText::new("FRIENDS & CHAT").size(13.0).strong().color(theme::TEXT_PRIMARY));
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new("Sign in with QR code or password to see online friends, rich presence, and chat directly over Steam CM.")
                                .size(11.5)
                                .color(theme::TEXT_MUTED),
                        );
                        ui.add_space(14.0);
                        if theme::primary_button(ui, "Sign In to Steam", theme::ACCENT_BLUE, Vec2::new(160.0, 32.0)).clicked() {
                            app.show_login_modal = true;
                        }
                    });
                });
                return;
            }

            // Filter bar
            egui::Frame::new()
                .fill(Color32::from_rgb(0x16, 0x1a, 0x20))
                .inner_margin(Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (sr, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                        icons::draw_search(ui.painter(), sr.center(), 4.5, theme::TEXT_MUTED);
                        ui.add_sized(
                            [ui.available_width(), 18.0],
                            egui::TextEdit::singleline(&mut app.friends_search)
                                .frame(egui::Frame::NONE)
                                .hint_text("Filter friends by name…"),
                        );
                    });
                });

            let chat_open = app.active_chat_friend.is_some();
            let list_max_h = if chat_open {
                (ui.available_height() * 0.44).max(120.0)
            } else {
                ui.available_height()
            };

            let search = app.friends_search.trim().to_lowercase();
            let friends: Vec<_> = app
                .friends
                .iter()
                .filter(|f| search.is_empty() || f.persona_name.to_lowercase().contains(&search))
                .cloned()
                .collect();
            let mut select_friend = None;

            egui::ScrollArea::vertical()
                .id_salt("steam_friends_list")
                .max_height(list_max_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let in_game: Vec<_> = friends.iter().filter(|f| f.is_in_game()).collect();
                    let online: Vec<_> = friends
                        .iter()
                        .filter(|f| !f.is_in_game() && f.status != PersonaStatus::Offline && f.status != PersonaStatus::Invisible)
                        .collect();
                    let offline: Vec<_> = friends
                        .iter()
                        .filter(|f| !f.is_in_game() && (f.status == PersonaStatus::Offline || f.status == PersonaStatus::Invisible))
                        .collect();

                    for (title, col, group, open_flag) in [
                        ("IN-GAME", theme::INGAME_GREEN, in_game, &mut app.friends_ingame_open),
                        ("ONLINE", theme::ONLINE_CYAN, online, &mut app.friends_online_open),
                        ("OFFLINE", theme::TEXT_MUTED, offline, &mut app.friends_offline_open),
                    ] {
                        if group.is_empty() {
                            continue;
                        }
                        let (hr, hresp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
                        ui.painter().rect_filled(hr, 0.0, Color32::from_rgb(0x1f, 0x24, 0x2d));
                        if *open_flag {
                            icons::draw_chevron_down(ui.painter(), pos2(hr.left() + 10.0, hr.center().y), 2.8, col);
                        } else {
                            icons::draw_chevron_right(ui.painter(), pos2(hr.left() + 10.0, hr.center().y), 2.8, col);
                        }
                        ui.painter().text(
                            pos2(hr.left() + 20.0, hr.center().y),
                            egui::Align2::LEFT_CENTER,
                            format!("{title} ({})", group.len()),
                            egui::FontId::proportional(10.0),
                            col,
                        );
                        if hresp.clicked() {
                            *open_flag = !*open_flag;
                        }

                        if *open_flag {
                            for f in group {
                                let selected = app.active_chat_friend == Some(f.steam_id);
                                let (rr, rresp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
                                if selected {
                                    ui.painter().rect_filled(rr, 0.0, Color32::from_rgb(0x2d, 0x38, 0x47));
                                } else if rresp.hovered() {
                                    ui.painter().rect_filled(rr, 0.0, Color32::from_rgb(0x26, 0x2d, 0x37));
                                }

                                let av = Rect::from_min_size(pos2(rr.left() + 10.0, rr.top() + 5.0), Vec2::splat(30.0));
                                let av_url = f.avatar_url();
                                let tex = av_url.as_deref().and_then(|u| app.images.get_or_load(u));
                                if let Some(t) = tex {
                                    ui.painter().image(t.id(), av, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                                } else {
                                    ui.painter().rect_filled(av, 0.0, Color32::from_rgb(0x2c, 0x34, 0x40));
                                }
                                let scol = theme::persona_color(f.status, f.is_in_game());
                                ui.painter().rect_filled(
                                    Rect::from_min_size(pos2(av.right(), av.top()), Vec2::new(2.5, av.height())),
                                    0.0,
                                    scol,
                                );

                                ui.painter().text(
                                    pos2(av.right() + 10.0, av.top() + 9.0),
                                    egui::Align2::LEFT_CENTER,
                                    &f.persona_name,
                                    egui::FontId::proportional(12.0),
                                    scol,
                                );
                                let sub = f
                                    .game_name
                                    .clone()
                                    .or_else(|| f.rich_presence.clone())
                                    .unwrap_or_else(|| f.status.label().to_string());
                                ui.painter().text(
                                    pos2(av.right() + 10.0, av.top() + 23.0),
                                    egui::Align2::LEFT_CENTER,
                                    sub,
                                    egui::FontId::proportional(10.5),
                                    theme::TEXT_MUTED,
                                );
                                if rresp.clicked() {
                                    select_friend = Some(f.steam_id);
                                }
                            }
                        }
                    }
                });

            if let Some(sid) = select_friend {
                app.open_chat_with(sid);
            }

            // Active chat pane docked inside bottom half
            if let Some(friend_id) = app.active_chat_friend {
                let fname = app.friends.iter().find(|f| f.steam_id == friend_id).map(|f| f.persona_name.clone()).unwrap_or_else(|| format!("{friend_id}"));
                egui::Frame::new()
                    .fill(Color32::from_rgb(0x16, 0x1a, 0x20))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x2a, 0x33, 0x40)))
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(fname).size(12.0).strong().color(theme::ONLINE_CYAN));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("Close").clicked() {
                                    app.active_chat_friend = None;
                                }
                            });
                        });
                        let h = (ui.available_height() - 36.0).max(70.0);
                        egui::ScrollArea::vertical()
                            .id_salt(("steam_chat_scroll", friend_id))
                            .max_height(h)
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                if let Some(list) = app.chat_messages.get(&friend_id) {
                                    for m in list {
                                        let col = if m.is_outgoing { theme::ACCENT_BLUE_SOFT } else { theme::ONLINE_CYAN };
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(RichText::new(format!("[{}] {}:", format_unix_time(m.timestamp), m.sender_name)).size(10.5).strong().color(col));
                                            ui.label(RichText::new(&m.text).size(11.5).color(theme::TEXT_PRIMARY));
                                        });
                                    }
                                } else {
                                    ui.label(RichText::new("No messages yet.").size(11.0).color(theme::TEXT_MUTED));
                                }
                            });
                        ui.horizontal(|ui| {
                            let resp = ui.add_sized([ui.available_width() - 52.0, 26.0], egui::TextEdit::singleline(&mut app.chat_draft).hint_text("Message…"));
                            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if (enter || ui.button("Send").clicked()) && !app.chat_draft.trim().is_empty() {
                                let text = std::mem::take(&mut app.chat_draft);
                                app.send_chat_message(friend_id, text);
                                resp.request_focus();
                            }
                        });
                    });
            }
        });
}
