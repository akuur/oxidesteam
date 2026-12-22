use crate::app::OxideSteamApp;
use crate::models::{CmConnectionState, NavTab, format_bytes, format_playtime, format_unix_date};
use crate::theme;
use crate::ui::paint_cover_image;
use egui::{Align, Color32, CornerRadius, Layout, Margin, RichText, Sense, Stroke, Vec2};

pub fn draw(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme::BG_ABYSS)
                .inner_margin(Margin::same(0)),
        )
        .show(ui, |ui| {
            let full = ui.available_rect_before_wrap();
            theme::paint_ambient_backdrop(ui.painter(), full);

            egui::ScrollArea::vertical()
                .id_salt("steam_profile_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let outer = ui.available_width();
                    let col_w = outer.min(980.0);
                    let pad = ((outer - col_w) * 0.5).max(20.0);

                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(pad as i8, 28))
                        .show(ui, |ui| {
                            ui.set_width(col_w);

                            let (display_name, sub_text, accent) = match &app.cm_state {
                                CmConnectionState::SignedIn {
                                    persona_name,
                                    steam_id,
                                    ..
                                } => (
                                    persona_name.clone(),
                                    format!("SteamID64: {steam_id}  ·  Connected to Steam CM"),
                                    theme::ONLINE_CYAN,
                                ),
                                CmConnectionState::Anonymous { server_count, .. } => (
                                    "Anonymous Session".to_string(),
                                    format!("Connected anonymously across {server_count} CM servers"),
                                    theme::WARN_AMBER,
                                ),
                                _ => (
                                    "Local Steam Profile".to_string(),
                                    "Sign in with QR or password to sync your account & cloud games.".to_string(),
                                    theme::TEXT_SECONDARY,
                                ),
                            };

                            ui.horizontal(|ui| {
                                let (av_r, _) =
                                    ui.allocate_exact_size(Vec2::splat(134.0), Sense::hover());
                                let self_avatar_url = match &app.cm_state {
                                    CmConnectionState::SignedIn {
                                        avatar_hash: Some(h),
                                        ..
                                    } => Some(format!(
                                        "https://avatars.steamstatic.com/{h}_full.jpg"
                                    )),
                                    _ => None,
                                };
                                if let Some(logo) =
                                    app.brand_logo_lg.as_ref().or(app.brand_logo.as_ref())
                                    && !app.cm_state.is_signed_in()
                                {
                                    theme::paint_colored_glow(
                                        ui.painter(),
                                        av_r.shrink(4.0),
                                        CornerRadius::same(63),
                                        Color32::from_rgb(0xf2, 0x4b, 0x29),
                                        22,
                                        52,
                                        2,
                                    );
                                    egui::Image::from_texture(egui::load::SizedTexture::from_handle(
                                        logo,
                                    ))
                                    .paint_at(ui, av_r);
                                } else if let Some(url) = self_avatar_url {
                                    let cr = CornerRadius::same(18);
                                    theme::paint_colored_glow(
                                        ui.painter(),
                                        av_r,
                                        cr,
                                        accent,
                                        18,
                                        60,
                                        2,
                                    );
                                    let tex = app.images.get_or_load(&url);
                                    paint_cover_image(ui, av_r, tex, "", 18);
                                    ui.painter().rect_stroke(
                                        av_r,
                                        cr,
                                        Stroke::new(2.0, accent),
                                        egui::StrokeKind::Inside,
                                    );
                                } else {
                                    let cr = CornerRadius::same(18);
                                    theme::paint_colored_glow(
                                        ui.painter(),
                                        av_r,
                                        cr,
                                        accent,
                                        18,
                                        60,
                                        2,
                                    );
                                    ui.painter()
                                        .rect_filled(av_r, cr, Color32::from_rgb(0x1b, 0x26, 0x35));
                                    ui.painter().rect_stroke(
                                        av_r,
                                        cr,
                                        Stroke::new(2.5, accent),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.painter().text(
                                        av_r.center(),
                                        egui::Align2::CENTER_CENTER,
                                        display_name
                                            .chars()
                                            .next()
                                            .unwrap_or('O')
                                            .to_uppercase()
                                            .to_string(),
                                        theme::font_display(54.0),
                                        Color32::WHITE,
                                    );
                                }

                                ui.add_space(20.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(&display_name)
                                            .font(theme::font_bold(28.0))
                                            .color(Color32::WHITE),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(sub_text)
                                            .font(theme::font_medium(12.5))
                                            .color(accent),
                                    );
                                    ui.add_space(16.0);
                                    ui.horizontal(|ui| {
                                        if theme::primary_button(
                                            ui,
                                            "Manage Sign-In",
                                            theme::ACCENT_BLUE,
                                            Vec2::new(136.0, 32.0),
                                        )
                                        .clicked()
                                        {
                                            app.show_login_modal = true;
                                        }
                                        if theme::secondary_button(ui, "Settings & Diagnostics")
                                            .clicked()
                                        {
                                            app.switch_tab(NavTab::Settings);
                                        }
                                        if theme::secondary_button(ui, "Manage Downloads").clicked()
                                        {
                                            app.switch_tab(NavTab::Downloads);
                                        }
                                    });
                                });
                            });

                            ui.add_space(26.0);

                            let installed: Vec<_> = app
                                .games
                                .iter()
                                .filter(|g| g.installed && !g.is_tool_or_runtime)
                                .cloned()
                                .collect();
                            let total_disk: u64 = installed.iter().map(|g| g.size_on_disk).sum();
                            let total_mins: u32 =
                                app.games.iter().map(|g| g.playtime_forever_mins).sum();

                            let gap = 20.0;
                            let left_w = (col_w * 0.65).floor();
                            let right_w = col_w - gap - left_w;

                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;

                                ui.vertical(|ui| {
                                    ui.set_width(left_w);
                                    let f = theme::card_frame().show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new("RECENT ACTIVITY")
                                                .font(theme::font_bold(11.5))
                                                .color(theme::TEXT_MUTED),
                                        );
                                        ui.separator();
                                        let mut recent = installed.clone();
                                        recent.sort_by_key(|a| {
                                            std::cmp::Reverse(a.last_played.unwrap_or(0))
                                        });
                                        for g in recent.iter().take(5) {
                                            let tex = app.images.get_or_load(&g.header_source());
                                            let resp = egui::Frame::new()
                                                .fill(theme::BG_DARK)
                                                .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                                .corner_radius(CornerRadius::same(6))
                                                .inner_margin(Margin::same(8))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        let (ir, _) = ui.allocate_exact_size(
                                                            Vec2::new(146.0, 68.0),
                                                            Sense::hover(),
                                                        );
                                                        paint_cover_image(ui, ir, tex, &g.name, 4);
                                                        ui.add_space(12.0);
                                                        ui.vertical(|ui| {
                                                            ui.label(
                                                                RichText::new(&g.name)
                                                                    .font(theme::font_bold(14.0))
                                                                    .color(Color32::WHITE),
                                                            );
                                                            ui.label(
                                                                RichText::new(format!(
                                                                    "{}  ·  {}",
                                                                    format_bytes(g.size_on_disk),
                                                                    if g.has_compatdata {
                                                                        "Proton"
                                                                    } else {
                                                                        "Native Linux"
                                                                    }
                                                                ))
                                                                .size(11.0)
                                                                .color(theme::TEXT_MUTED),
                                                            );
                                                        });
                                                        ui.with_layout(
                                                            Layout::right_to_left(Align::Center),
                                                            |ui| {
                                                                ui.vertical(|ui| {
                                                                    ui.label(
                                                                        RichText::new(
                                                                            format_playtime(
                                                                                g.playtime_forever_mins,
                                                                            ),
                                                                        )
                                                                        .font(theme::font_medium(
                                                                            11.5,
                                                                        ))
                                                                        .color(
                                                                            theme::TEXT_SECONDARY,
                                                                        ),
                                                                    );
                                                                    ui.label(
                                                                        RichText::new(format!(
                                                                            "last played {}",
                                                                            format_unix_date(
                                                                                g.last_played
                                                                            )
                                                                        ))
                                                                        .size(10.5)
                                                                        .color(theme::TEXT_MUTED),
                                                                    );
                                                                });
                                                            },
                                                        );
                                                    });
                                                })
                                                .response
                                                .interact(Sense::click());
                                            if resp.clicked() {
                                                app.select_library_game(g.appid);
                                            }
                                            ui.add_space(6.0);
                                        }
                                    });
                                    theme::paint_specular_top(ui.painter(), f.response.rect, 6.0, 14);
                                });

                                ui.vertical(|ui| {
                                    ui.set_width(right_w);
                                    let f = theme::card_frame().show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new("LIBRARY SUMMARY")
                                                .font(theme::font_bold(11.5))
                                                .color(theme::TEXT_MUTED),
                                        );
                                        ui.separator();
                                        profile_stat(
                                            ui,
                                            "Installed Games",
                                            &installed.len().to_string(),
                                        );
                                        profile_stat(
                                            ui,
                                            "Total Library",
                                            &app.games
                                                .iter()
                                                .filter(|g| !g.is_tool_or_runtime)
                                                .count()
                                                .to_string(),
                                        );
                                        profile_stat(ui, "Disk Used", &format_bytes(total_disk));
                                        profile_stat(
                                            ui,
                                            "Runtimes / Proton",
                                            &app.local_info.proton_versions.len().to_string(),
                                        );
                                        if total_mins > 0 {
                                            profile_stat(
                                                ui,
                                                "Total Play Time",
                                                &format_playtime(total_mins),
                                            );
                                        }
                                        profile_stat(
                                            ui,
                                            "Friends Online",
                                            &app.friends
                                                .iter()
                                                .filter(|f| {
                                                    f.status != crate::models::PersonaStatus::Offline
                                                })
                                                .count()
                                                .to_string(),
                                        );
                                    });
                                    theme::paint_specular_top(ui.painter(), f.response.rect, 6.0, 14);
                                });
                            });
                        });
                });
        });
}

fn profile_stat(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .font(theme::font_medium(12.0))
                .color(theme::TEXT_SECONDARY),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(value)
                    .font(theme::font_bold(13.5))
                    .color(theme::ACCENT_CYAN),
            );
        });
    });
    ui.add_space(6.0);
}
