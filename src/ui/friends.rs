use crate::app::OxideSteamApp;
use crate::models::{CmConnectionState, PersonaStatus, format_unix_time};
use crate::theme;
use crate::ui::icons;
use egui::{
    Align, Color32, CornerRadius, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2, pos2,
};

pub fn draw_drawer(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    let frame = egui::Frame::new()
        .fill(Color32::from_rgb(0x14, 0x19, 0x22))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x0c, 0x10, 0x16)))
        .inner_margin(Margin::same(0));

    egui::Panel::right("steam_friends_drawer")
        .resizable(true)
        .default_size(288.0)
        .size_range(240.0..=400.0)
        .frame(frame)
        .show(ui, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgb(0x19, 0x20, 0x2b))
                .inner_margin(Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let status_col = match &app.cm_state {
                            CmConnectionState::SignedIn { .. } => {
                                theme::persona_color(app.self_status, false)
                            }
                            _ => theme::TEXT_MUTED,
                        };
                        let (av_r, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                        if let CmConnectionState::SignedIn {
                            avatar_hash: Some(h),
                            ..
                        } = &app.cm_state
                        {
                            let url = format!("https://avatars.steamstatic.com/{h}_medium.jpg");
                            let tex = app.images.get_or_load(&url);
                            crate::ui::paint_cover_image(ui, av_r, tex, "", 4);
                        } else {
                            ui.painter().rect_filled(
                                av_r,
                                CornerRadius::same(4),
                                Color32::from_rgb(0x25, 0x30, 0x40),
                            );
                        }
                        ui.painter().rect_stroke(
                            av_r,
                            CornerRadius::same(4),
                            Stroke::new(2.0, status_col),
                            egui::StrokeKind::Inside,
                        );

                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            let name = match &app.cm_state {
                                CmConnectionState::SignedIn { persona_name, .. } => {
                                    persona_name.clone()
                                }
                                _ => "Not Signed In".to_string(),
                            };
                            ui.label(
                                RichText::new(name)
                                    .font(theme::font_bold(12.5))
                                    .color(if app.cm_state.is_signed_in() {
                                        theme::ONLINE_CYAN
                                    } else {
                                        theme::TEXT_SECONDARY
                                    }),
                            );
                            if app.cm_state.is_signed_in() {
                                let prev = app.self_status;
                                egui::ComboBox::from_id_salt("friends_self_status")
                                    .width(88.0)
                                    .selected_text(app.self_status.label())
                                    .show_ui(ui, |ui| {
                                        for st in [
                                            PersonaStatus::Online,
                                            PersonaStatus::Away,
                                            PersonaStatus::Busy,
                                            PersonaStatus::Invisible,
                                        ] {
                                            ui.selectable_value(&mut app.self_status, st, st.label());
                                        }
                                    });
                                if app.self_status != prev {
                                    app.set_self_status(app.self_status);
                                }
                            } else {
                                ui.label(
                                    RichText::new("Offline")
                                        .size(10.5)
                                        .color(theme::TEXT_MUTED),
                                );
                            }
                        });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let (xr, xresp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                            icons::draw_close_x(
                                ui.painter(),
                                xr.center(),
                                4.5,
                                if xresp.hovered() {
                                    Color32::WHITE
                                } else {
                                    theme::TEXT_MUTED
                                },
                            );
                            if xresp.clicked() {
                                app.settings.show_friends_drawer = false;
                                app.save_settings();
                            }
                        });
                    });
                });

            if !app.cm_state.is_signed_in() {
                egui::Frame::new().inner_margin(Margin::same(20)).show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(32.0);
                        ui.label(
                            RichText::new("FRIENDS & CHAT")
                                .font(theme::font_bold(13.0))
                                .color(theme::TEXT_PRIMARY),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "Sign in with QR code or password to see online friends, rich presence, and chat directly over Steam CM.",
                            )
                            .size(11.8)
                            .color(theme::TEXT_MUTED),
                        );
                        ui.add_space(16.0);
                        if theme::primary_button(
                            ui,
                            "Sign In to Steam",
                            theme::ACCENT_BLUE,
                            Vec2::new(164.0, 34.0),
                        )
                        .clicked()
                        {
                            app.show_login_modal = true;
                        }
                    });
                });
                return;
            }

            egui::Frame::new()
                .fill(theme::BG_INPUT)
                .inner_margin(Margin::symmetric(10, 6))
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
                        .filter(|f| {
                            !f.is_in_game()
                                && f.status != PersonaStatus::Offline
                                && f.status != PersonaStatus::Invisible
                        })
                        .collect();
                    let offline: Vec<_> = friends
                        .iter()
                        .filter(|f| {
                            !f.is_in_game()
                                && (f.status == PersonaStatus::Offline
                                    || f.status == PersonaStatus::Invisible)
                        })
                        .collect();

                    for (title, col, group, open_flag) in [
                        ("IN-GAME", theme::INGAME_GREEN, in_game, &mut app.friends_ingame_open),
                        ("ONLINE", theme::ONLINE_CYAN, online, &mut app.friends_online_open),
                        ("OFFLINE", theme::TEXT_MUTED, offline, &mut app.friends_offline_open),
                    ] {
                        if group.is_empty() {
                            continue;
                        }
                        let (hr, hresp) = ui
                            .allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
                        ui.painter()
                            .rect_filled(hr, 0.0, Color32::from_rgb(0x18, 0x1f, 0x29));
                        if *open_flag {
                            icons::draw_chevron_down(
                                ui.painter(),
                                pos2(hr.left() + 10.0, hr.center().y),
                                2.8,
                                col,
                            );
                        } else {
                            icons::draw_chevron_right(
                                ui.painter(),
                                pos2(hr.left() + 10.0, hr.center().y),
                                2.8,
                                col,
                            );
                        }
                        ui.painter().text(
                            pos2(hr.left() + 20.0, hr.center().y),
                            egui::Align2::LEFT_CENTER,
                            format!("{title} ({})", group.len()),
                            theme::font_bold(9.8),
                            col,
                        );
                        if hresp.clicked() {
                            *open_flag = !*open_flag;
                        }

                        if *open_flag {
                            for f in group {
                                let selected = app.active_chat_friend == Some(f.steam_id);
                                let (rr, rresp) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 42.0),
                                    Sense::click(),
                                );
                                if selected {
                                    ui.painter()
                                        .rect_filled(rr, 0.0, Color32::from_rgb(0x23, 0x31, 0x42));
                                } else if rresp.hovered() {
                                    ui.painter()
                                        .rect_filled(rr, 0.0, Color32::from_rgb(0x1d, 0x26, 0x33));
                                }

                                let av = Rect::from_min_size(
                                    pos2(rr.left() + 10.0, rr.top() + 6.0),
                                    Vec2::splat(30.0),
                                );
                                let av_url = f.avatar_url();
                                let tex = av_url.as_deref().and_then(|u| app.images.get_or_load(u));
                                if let Some(t) = tex {
                                    egui::Image::from_texture(egui::load::SizedTexture::from_handle(
                                        t,
                                    ))
                                    .corner_radius(CornerRadius::same(4))
                                    .paint_at(ui, av);
                                } else {
                                    ui.painter().rect_filled(
                                        av,
                                        CornerRadius::same(4),
                                        Color32::from_rgb(0x27, 0x31, 0x3f),
                                    );
                                }
                                let scol = theme::persona_color(f.status, f.is_in_game());
                                ui.painter().rect_stroke(
                                    av,
                                    CornerRadius::same(4),
                                    Stroke::new(1.5, scol),
                                    egui::StrokeKind::Inside,
                                );

                                ui.painter().text(
                                    pos2(av.right() + 10.0, av.top() + 9.0),
                                    egui::Align2::LEFT_CENTER,
                                    &f.persona_name,
                                    theme::font_medium(12.0),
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
                                    theme::font_regular(10.5),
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

            if let Some(friend_id) = app.active_chat_friend {
                let fname = app
                    .friends
                    .iter()
                    .find(|f| f.steam_id == friend_id)
                    .map(|f| f.persona_name.clone())
                    .unwrap_or_else(|| format!("{friend_id}"));
                egui::Frame::new()
                    .fill(Color32::from_rgb(0x10, 0x15, 0x1c))
                    .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(fname)
                                    .font(theme::font_bold(12.0))
                                    .color(theme::ONLINE_CYAN),
                            );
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
                                        let col = if m.is_outgoing {
                                            theme::ACCENT_CYAN
                                        } else {
                                            theme::ONLINE_CYAN
                                        };
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "[{}] {}:",
                                                    format_unix_time(m.timestamp),
                                                    m.sender_name
                                                ))
                                                .font(theme::font_bold(10.5))
                                                .color(col),
                                            );
                                            ui.label(
                                                RichText::new(&m.text)
                                                    .size(11.5)
                                                    .color(theme::TEXT_PRIMARY),
                                            );
                                        });
                                    }
                                } else {
                                    ui.label(
                                        RichText::new("No messages yet.")
                                            .size(11.0)
                                            .color(theme::TEXT_MUTED),
                                    );
                                }
                            });
                        ui.horizontal(|ui| {
                            let resp = ui.add_sized(
                                [ui.available_width() - 54.0, 26.0],
                                egui::TextEdit::singleline(&mut app.chat_draft)
                                    .hint_text("Message…"),
                            );
                            let enter =
                                resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if (enter || ui.button("Send").clicked())
                                && !app.chat_draft.trim().is_empty()
                            {
                                let text = std::mem::take(&mut app.chat_draft);
                                app.send_chat_message(friend_id, text);
                                resp.request_focus();
                            }
                        });
                    });
            }
        });
}
