use crate::app::OxideSteamApp;
use crate::models::format_unix_date;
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
                .id_salt("steam_community_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let outer = ui.available_width();
                    let col_w = outer.min(980.0);
                    let pad = ((outer - col_w) * 0.5).max(20.0);

                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(pad as i8, 22))
                        .show(ui, |ui| {
                            ui.set_width(col_w);
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Community Activity")
                                            .font(theme::font_bold(24.0))
                                            .color(Color32::WHITE),
                                    );
                                    ui.label(
                                        RichText::new(
                                            "Updates, patch notes, and official announcements from your games.",
                                        )
                                        .size(12.5)
                                        .color(theme::TEXT_SECONDARY),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if theme::secondary_button(ui, "Refresh").clicked() {
                                        app.load_news_feed();
                                    }
                                    let sel_text = app
                                        .news_filter_appid
                                        .and_then(|id| {
                                            app.games
                                                .iter()
                                                .find(|g| g.appid == id)
                                                .map(|g| g.name.as_str())
                                        })
                                        .unwrap_or("All Games");
                                    egui::ComboBox::from_id_salt("comm_game_filter")
                                        .width(156.0)
                                        .selected_text(sel_text)
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(
                                                &mut app.news_filter_appid,
                                                None,
                                                "All Games",
                                            );
                                            for g in app
                                                .games
                                                .iter()
                                                .filter(|g| g.installed && !g.is_tool_or_runtime)
                                            {
                                                ui.selectable_value(
                                                    &mut app.news_filter_appid,
                                                    Some(g.appid),
                                                    &g.name,
                                                );
                                            }
                                        });
                                });
                            });
                            ui.add_space(18.0);

                            if let Some(err) = &app.news_error {
                                theme::card_frame().show(ui, |ui| {
                                    ui.label(RichText::new(err).color(theme::DANGER_RED));
                                });
                                return;
                            }

                            let items: Vec<_> = app
                                .news_feed
                                .iter()
                                .filter(|n| {
                                    app.news_filter_appid.is_none_or(|id| n.appid == id)
                                        && !app.settings.hidden_news_apps.contains(&n.appid)
                                        && !app
                                            .settings
                                            .game_overrides
                                            .get(&n.appid)
                                            .is_some_and(|c| c.mute_notifications)
                                })
                                .cloned()
                                .collect();

                            if items.is_empty() {
                                ui.label(
                                    RichText::new("Loading community posts…")
                                        .color(theme::TEXT_MUTED),
                                );
                                return;
                            }

                            for item in &items {
                                let hdr = app
                                    .games
                                    .iter()
                                    .find(|g| g.appid == item.appid)
                                    .and_then(|g| g.local_header.as_ref())
                                    .map(|p| format!("file://{}", p.display()))
                                    .unwrap_or_else(|| {
                                        format!(
                                            "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{}/header.jpg",
                                            item.appid
                                        )
                                    });
                                let tex = app.images.get_or_load(&hdr);

                                let f = egui::Frame::new()
                                    .fill(theme::BG_CARD)
                                    .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::same(14))
                                    .show(ui, |ui| {
                                        ui.horizontal_top(|ui| {
                                            let (ir, _) = ui.allocate_exact_size(
                                                Vec2::new(186.0, 87.0),
                                                Sense::hover(),
                                            );
                                            paint_cover_image(ui, ir, tex, &item.app_name, 5);
                                            ui.add_space(14.0);
                                            ui.vertical(|ui| {
                                                ui.horizontal(|ui| {
                                                    theme::status_badge(
                                                        ui,
                                                        &item.app_name,
                                                        theme::ACCENT_CYAN,
                                                    );
                                                    ui.label(
                                                        RichText::new(format_unix_date(Some(
                                                            item.date,
                                                        )))
                                                        .font(theme::font_medium(10.5))
                                                        .color(theme::TEXT_MUTED),
                                                    );
                                                });
                                                ui.add_space(5.0);
                                                ui.label(
                                                    RichText::new(&item.title)
                                                        .font(theme::font_bold(15.5))
                                                        .color(Color32::WHITE),
                                                );
                                                if !item.contents.is_empty() {
                                                    ui.add_space(4.0);
                                                    ui.label(
                                                        RichText::new(&item.contents)
                                                            .size(12.2)
                                                            .color(theme::TEXT_SECONDARY),
                                                    );
                                                }
                                                if !item.url.is_empty()
                                                    && ui
                                                        .link(
                                                            RichText::new("Read full post →")
                                                                .font(theme::font_medium(11.5)),
                                                        )
                                                        .clicked()
                                                {
                                                    let _ = open::that(&item.url);
                                                }
                                            });
                                        });
                                    });
                                theme::paint_specular_top(ui.painter(), f.response.rect, 6.0, 14);
                                ui.add_space(10.0);
                            }
                        });
                });
        });
}
