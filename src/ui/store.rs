use crate::app::OxideSteamApp;
use crate::backend::local_steam;
use crate::models::{StoreAppSummary, format_price, format_unix_date};
use crate::theme;
use crate::ui::{icons, paint_cover_image};
use egui::{
    Align, Color32, CornerRadius, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2, pos2,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StoreCategory {
    #[default]
    Specials,
    TopSellers,
    NewReleases,
    ComingSoon,
}

pub fn draw(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme::BG_DEEP)
                .inner_margin(Margin::same(0)),
        )
        .show(ui, |ui| {
            let full = ui.available_rect_before_wrap();
            theme::paint_v_gradient(
                ui.painter(),
                Rect::from_min_size(full.min, Vec2::new(full.width(), 420.0)),
                Color32::from_rgb(0x1b, 0x28, 0x38),
                Color32::from_rgb(0x16, 0x20, 0x2d),
            );

            egui::ScrollArea::vertical()
                .id_salt("steam_store_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Centered max-width authentic Steam Store column (960–1120px)
                    let outer_w = ui.available_width();
                    let col_w = outer_w.min(1080.0);
                    let pad_x = ((outer_w - col_w) * 0.5).max(18.0);

                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(pad_x as i8, 16))
                        .show(ui, |ui| {
                            ui.set_width(col_w);

                            // Authentic Steam Store blue gradient sub-navigation ribbon
                            let (nav_r, _) =
                                ui.allocate_exact_size(Vec2::new(col_w, 36.0), Sense::hover());
                            theme::paint_h_gradient(
                                ui.painter(),
                                nav_r,
                                Color32::from_rgba_unmultiplied(0x3e, 0x67, 0x96, 235),
                                Color32::from_rgba_unmultiplied(0x11, 0x28, 0x4b, 235),
                            );
                            ui.painter().rect_stroke(
                                nav_r,
                                2.0,
                                Stroke::new(1.0, Color32::from_white_alpha(20)),
                                egui::StrokeKind::Inside,
                            );
                            let mut nav_ui = ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(nav_r.shrink2(egui::vec2(10.0, 4.0)))
                                    .layout(Layout::left_to_right(Align::Center)),
                            );
                            nav_ui.spacing_mut().item_spacing.x = 18.0;
                            for (cat, label) in [
                                (StoreCategory::Specials, "Specials"),
                                (StoreCategory::TopSellers, "Top Sellers"),
                                (StoreCategory::NewReleases, "New & Trending"),
                                (StoreCategory::ComingSoon, "Upcoming"),
                            ] {
                                let active = app.store_category == cat
                                    && app.selected_store_appid.is_none()
                                    && app.store_search_results.is_empty();
                                let r = nav_ui.add(
                                    egui::Label::new(
                                        RichText::new(label).size(12.0).strong().color(if active {
                                            Color32::WHITE
                                        } else {
                                            Color32::from_rgb(0xd4, 0xe1, 0xee)
                                        }),
                                    )
                                    .sense(Sense::click()),
                                );
                                if r.clicked() {
                                    app.store_category = cat;
                                    app.selected_store_appid = None;
                                    app.store_search_results.clear();
                                }
                            }

                            // Right-aligned classic teal Steam Store search box
                            nav_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let (btn_r, btn_resp) =
                                    ui.allocate_exact_size(Vec2::new(26.0, 24.0), Sense::click());
                                ui.painter().rect_filled(
                                    btn_r,
                                    CornerRadius::same(2),
                                    if btn_resp.hovered() {
                                        Color32::from_rgb(0x66, 0xc0, 0xf4)
                                    } else {
                                        Color32::from_rgb(0x54, 0x9b, 0xc4)
                                    },
                                );
                                icons::draw_search(
                                    ui.painter(),
                                    btn_r.center(),
                                    4.8,
                                    Color32::from_rgb(0x16, 0x20, 0x2d),
                                );

                                let s_resp = egui::Frame::new()
                                    .fill(Color32::from_rgb(0x31, 0x62, 0x82))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x1b, 0x2d, 0x3b)))
                                    .corner_radius(CornerRadius::same(2))
                                    .inner_margin(Margin::symmetric(6, 2))
                                    .show(ui, |ui| {
                                        ui.add_sized(
                                            [190.0, 18.0],
                                            egui::TextEdit::singleline(&mut app.store_search)
                                                .frame(egui::Frame::NONE)
                                                .hint_text("search"),
                                        )
                                    })
                                    .inner;
                                let enter = s_resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                if (enter || btn_resp.clicked())
                                    && !app.store_search.trim().is_empty()
                                {
                                    app.search_store();
                                }
                            });

                            ui.add_space(18.0);

                            if let Some(appid) = app.selected_store_appid {
                                draw_store_app_page(app, ui, appid);
                            } else if !app.store_search_results.is_empty() {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "SEARCH RESULTS ({})",
                                            app.store_search_results.len()
                                        ))
                                        .size(13.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                    );
                                    if theme::secondary_button(ui, "Clear Search").clicked() {
                                        app.store_search.clear();
                                        app.store_search_results.clear();
                                    }
                                });
                                ui.add_space(10.0);
                                let items = app.store_search_results.clone();
                                draw_offer_grid(app, ui, &items);
                            } else {
                                draw_storefront(app, ui, col_w);
                            }
                        });
                });
        });
}

fn draw_storefront(app: &mut OxideSteamApp, ui: &mut egui::Ui, col_w: f32) {
    let Some(featured) = app.store_featured.clone() else {
        if let Some(err) = app.store_error.clone() {
            theme::card_frame().show(ui, |ui| {
                ui.label(RichText::new(&err).color(theme::DANGER_RED));
                if theme::secondary_button(ui, "Retry").clicked() {
                    app.load_store_featured(true);
                }
            });
        } else {
            ui.label(RichText::new("Loading Steam Store…").color(theme::TEXT_MUTED));
        }
        return;
    };

    // Build carousel pool from top sellers + specials
    let mut spotlight_pool = featured.top_sellers.clone();
    for s in &featured.specials {
        if !spotlight_pool.iter().any(|x| x.appid == s.appid) {
            spotlight_pool.push(s.clone());
        }
    }
    spotlight_pool.truncate(6);

    if !spotlight_pool.is_empty() {
        let idx = app.store_carousel_idx % spotlight_pool.len();
        let spot = spotlight_pool[idx].clone();
        if !app.store_details.contains_key(&spot.appid)
            && app.store_requested_spotlights.insert(spot.appid)
        {
            app.backend
                .send(crate::backend::BackendCommand::LoadAppDetails {
                    appid: spot.appid,
                    country: app.settings.store_country.clone(),
                    language: app.settings.store_language.clone(),
                });
        }

        ui.label(
            RichText::new("FEATURED & RECOMMENDED")
                .size(13.0)
                .strong()
                .color(Color32::WHITE),
        );
        ui.add_space(8.0);

        let hero_h = 310.0;
        let left_w = (col_w * 0.62).floor();
        let right_w = col_w - left_w;
        let (box_r, _) = ui.allocate_exact_size(Vec2::new(col_w, hero_h), Sense::hover());

        // Drop shadow
        ui.painter().rect_filled(
            box_r.translate(egui::vec2(0.0, 4.0)),
            2.0,
            Color32::from_black_alpha(120),
        );

        let img_r = Rect::from_min_size(box_r.min, Vec2::new(left_w, hero_h));
        let info_r =
            Rect::from_min_size(pos2(img_r.right(), box_r.top()), Vec2::new(right_w, hero_h));

        let tex = app.images.get_or_load(&spot.header_image);
        paint_cover_image(ui, img_r, tex, &spot.name, 0);
        ui.painter().rect_filled(info_r, 0.0, theme::BG_STORE_SPOT);

        // Info panel title
        ui.painter().text(
            pos2(info_r.left() + 18.0, info_r.top() + 30.0),
            egui::Align2::LEFT_CENTER,
            truncate_chars(&spot.name, 26),
            egui::FontId::proportional(20.0),
            Color32::WHITE,
        );

        // 2x2 platform/tags/mini-preview grid inside spotlight right column
        let mini_y = info_r.top() + 58.0;
        let mini_gap = 8.0;
        let mini_w = (right_w - 36.0 - mini_gap) * 0.5;
        let mini_h = 68.0;
        for i in 0..4 {
            let cx = (i % 2) as f32;
            let cy = (i / 2) as f32;
            let mr = Rect::from_min_size(
                pos2(
                    info_r.left() + 18.0 + cx * (mini_w + mini_gap),
                    mini_y + cy * (mini_h + mini_gap),
                ),
                Vec2::new(mini_w, mini_h),
            );
            if let Some(details) = app.store_details.get(&spot.appid)
                && let Some(shot) = details.screenshots.get(i)
            {
                let st = app.images.get_or_load(&shot.thumbnail_url);
                paint_cover_image(ui, mr, st, "", 0);
            } else {
                ui.painter()
                    .rect_filled(mr, 0.0, Color32::from_rgb(0x16, 0x22, 0x30));
                let tint_tex = app.images.get_or_load(&spot.header_image);
                if let Some(t) = tint_tex {
                    let uv_x = 0.08 + (cx * 0.35);
                    let uv_y = 0.08 + (cy * 0.32);
                    ui.painter().image(
                        t.id(),
                        mr,
                        Rect::from_min_max(pos2(uv_x, uv_y), pos2(uv_x + 0.5, uv_y + 0.5)),
                        Color32::from_white_alpha(120),
                    );
                }
            }
        }

        ui.painter().text(
            pos2(info_r.left() + 18.0, info_r.bottom() - 78.0),
            egui::Align2::LEFT_CENTER,
            "Now Available",
            egui::FontId::proportional(14.5),
            Color32::WHITE,
        );
        let badge_r = Rect::from_min_size(
            pos2(info_r.left() + 18.0, info_r.bottom() - 62.0),
            Vec2::new(82.0, 18.0),
        );
        ui.painter()
            .rect_filled(badge_r, 2.0, Color32::from_rgb(0x3a, 0x45, 0x52));
        ui.painter().text(
            badge_r.center(),
            egui::Align2::CENTER_CENTER,
            "Top Seller",
            egui::FontId::proportional(10.0),
            Color32::from_rgb(0xdc, 0xde, 0xdf),
        );

        // Authentic Steam bottom price tag + discount block
        let price_y = info_r.bottom() - 26.0;
        let mut px = info_r.left() + 18.0;
        if spot.discounted && spot.discount_percent > 0 {
            let dr = Rect::from_min_size(pos2(px, price_y - 11.0), Vec2::new(48.0, 22.0));
            ui.painter().rect_filled(dr, 0.0, theme::DISCOUNT_BG);
            ui.painter().text(
                dr.center(),
                egui::Align2::CENTER_CENTER,
                format!("-{}%", spot.discount_percent),
                egui::FontId::proportional(12.5),
                theme::DISCOUNT_GREEN,
            );
            px = dr.right() + 6.0;
        }
        ui.painter().text(
            pos2(px, price_y),
            egui::Align2::LEFT_CENTER,
            spot.price_label(),
            egui::FontId::proportional(12.5),
            theme::TEXT_PRIMARY,
        );

        let click_resp = ui.interact(box_r, ui.scope_id().with("store_hero_spot"), Sense::click());
        if click_resp.hovered() {
            ui.painter().rect_stroke(
                box_r,
                0.0,
                Stroke::new(1.0, Color32::from_white_alpha(60)),
                egui::StrokeKind::Inside,
            );
        }
        if click_resp.clicked() {
            app.open_store_details(spot.appid);
        }

        // Carousel controls (< dots >)
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let pad = (col_w - (spotlight_pool.len() as f32 * 18.0 + 70.0)) * 0.5;
            ui.add_space(pad.max(0.0));
            let (lr, lresp) = ui.allocate_exact_size(Vec2::new(26.0, 20.0), Sense::click());
            icons::draw_arrow_left(
                ui.painter(),
                lr.center(),
                4.5,
                if lresp.hovered() {
                    Color32::WHITE
                } else {
                    theme::TEXT_SECONDARY
                },
            );
            if lresp.clicked() {
                app.store_carousel_idx = (idx + spotlight_pool.len() - 1) % spotlight_pool.len();
            }
            for i in 0..spotlight_pool.len() {
                let (dr, dresp) = ui.allocate_exact_size(Vec2::new(16.0, 12.0), Sense::click());
                ui.painter().rect_filled(
                    dr.shrink2(egui::vec2(2.0, 2.5)),
                    2.0,
                    if i == idx {
                        Color32::from_white_alpha(195)
                    } else {
                        Color32::from_white_alpha(55)
                    },
                );
                if dresp.clicked() {
                    app.store_carousel_idx = i;
                }
            }
            let (rr, rresp) = ui.allocate_exact_size(Vec2::new(26.0, 20.0), Sense::click());
            icons::draw_arrow_right(
                ui.painter(),
                rr.center(),
                4.5,
                if rresp.hovered() {
                    Color32::WHITE
                } else {
                    theme::TEXT_SECONDARY
                },
            );
            if rresp.clicked() {
                app.store_carousel_idx = (idx + 1) % spotlight_pool.len();
            }
        });
        ui.add_space(20.0);
    }

    // Category section header
    let (title, list) = match app.store_category {
        StoreCategory::Specials => ("SPECIAL OFFERS", &featured.specials),
        StoreCategory::TopSellers => ("TOP SELLERS", &featured.top_sellers),
        StoreCategory::NewReleases => ("NEW & TRENDING", &featured.new_releases),
        StoreCategory::ComingSoon => ("COMING SOON", &featured.coming_soon),
    };
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .size(13.0)
                .strong()
                .color(Color32::WHITE),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::secondary_button(ui, "Refresh").clicked() {
                app.load_store_featured(true);
            }
        });
    });
    ui.add_space(8.0);
    draw_offer_grid(app, ui, list);
}

fn draw_offer_grid(app: &mut OxideSteamApp, ui: &mut egui::Ui, items: &[StoreAppSummary]) {
    let avail_w = ui.available_width().max(260.0);
    let gap = 12.0;
    let cols = if avail_w >= 860.0 {
        3
    } else if avail_w >= 560.0 {
        2
    } else {
        1
    };
    let card_w = (avail_w - gap * (cols - 1) as f32) / cols as f32;
    let img_h = card_w * 0.46;
    let mut clicked = None;

    for row in items.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for item in row {
                let tex = app.images.get_or_load(&item.header_image);
                let resp = egui::Frame::new()
                    .fill(theme::BG_STORE_PANEL)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x21, 0x33, 0x46)))
                    .corner_radius(CornerRadius::ZERO)
                    .inner_margin(Margin::same(0))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(card_w);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let (img_r, _) =
                                ui.allocate_exact_size(Vec2::new(card_w, img_h), Sense::hover());
                            paint_cover_image(ui, img_r, tex, &item.name, 0);
                            egui::Frame::new()
                                .inner_margin(Margin::symmetric(10, 8))
                                .show(ui, |ui| {
                                    ui.set_width(card_w - 20.0);
                                    ui.vertical(|ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&item.name)
                                                    .size(12.5)
                                                    .color(Color32::WHITE),
                                            )
                                            .truncate(),
                                        );
                                        ui.add_space(5.0);
                                        ui.horizontal(|ui| {
                                            let mut plats = Vec::new();
                                            if item.windows {
                                                plats.push("Win");
                                            }
                                            if item.linux {
                                                plats.push("Linux");
                                            }
                                            if item.mac {
                                                plats.push("Mac");
                                            }
                                            ui.label(
                                                RichText::new(plats.join(" · "))
                                                    .size(10.0)
                                                    .color(theme::TEXT_MUTED),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    egui::Frame::new()
                                                        .fill(Color32::from_rgb(0x11, 0x1a, 0x24))
                                                        .inner_margin(Margin::symmetric(6, 2))
                                                        .show(ui, |ui| {
                                                            ui.label(
                                                                RichText::new(item.price_label())
                                                                    .size(11.5)
                                                                    .color(Color32::from_rgb(
                                                                        0xc6, 0xd4, 0xdf,
                                                                    )),
                                                            );
                                                        });
                                                    if item.discounted && item.discount_percent > 0
                                                    {
                                                        egui::Frame::new()
                                                            .fill(theme::DISCOUNT_BG)
                                                            .inner_margin(Margin::symmetric(5, 2))
                                                            .show(ui, |ui| {
                                                                ui.label(
                                                                    RichText::new(format!(
                                                                        "-{}%",
                                                                        item.discount_percent
                                                                    ))
                                                                    .size(11.5)
                                                                    .strong()
                                                                    .color(theme::DISCOUNT_GREEN),
                                                                );
                                                            });
                                                    }
                                                },
                                            );
                                        });
                                    });
                                });
                        });
                    })
                    .response
                    .interact(Sense::click());
                if resp.hovered() {
                    ui.painter().rect_stroke(
                        resp.rect,
                        0.0,
                        Stroke::new(1.5, theme::ACCENT_BLUE_SOFT),
                        egui::StrokeKind::Inside,
                    );
                }
                if resp.clicked() {
                    clicked = Some(item.appid);
                }
            }
        });
        ui.add_space(gap);
    }

    if let Some(id) = clicked {
        app.open_store_details(id);
    }
}

fn draw_store_app_page(app: &mut OxideSteamApp, ui: &mut egui::Ui, appid: u32) {
    let Some(details) = app.store_details.get(&appid).cloned() else {
        ui.label(
            RichText::new(format!("Loading Steam Store page for app {appid}…"))
                .color(theme::TEXT_MUTED),
        );
        return;
    };

    ui.horizontal(|ui| {
        if theme::secondary_button(ui, "Back to Store").clicked() {
            app.selected_store_appid = None;
        }
        ui.add_space(10.0);
        ui.label(
            RichText::new(&details.name)
                .size(22.0)
                .strong()
                .color(Color32::WHITE),
        );
    });
    ui.add_space(10.0);

    // Classic 2-column Steam Store highlight box
    let avail = ui.available_width();
    let gap = 16.0;
    let left_w = (avail * 0.61).floor();
    let right_w = avail - gap - left_w;

    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(0x0b, 0x13, 0x1c, 220))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;

                // Left: Main screenshot + clickable thumbnail strip
                ui.vertical(|ui| {
                    ui.set_width(left_w);
                    let active_url = details
                        .screenshots
                        .get(app.store_active_screenshot)
                        .map(|s| s.full_url.clone())
                        .unwrap_or_else(|| details.header_image.clone());
                    let main_tex = app.images.get_or_load(&active_url);
                    let (mr, _) =
                        ui.allocate_exact_size(Vec2::new(left_w, left_w * 0.56), Sense::hover());
                    paint_cover_image(ui, mr, main_tex, &details.name, 0);

                    if !details.screenshots.is_empty() {
                        ui.add_space(6.0);
                        egui::ScrollArea::horizontal().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (i, s) in details.screenshots.iter().enumerate() {
                                    let st = app.images.get_or_load(&s.thumbnail_url);
                                    let (tr, tresp) = ui.allocate_exact_size(
                                        Vec2::new(112.0, 63.0),
                                        Sense::click(),
                                    );
                                    paint_cover_image(ui, tr, st, "", 0);
                                    if i == app.store_active_screenshot {
                                        ui.painter().rect_stroke(
                                            tr,
                                            0.0,
                                            Stroke::new(2.0, Color32::WHITE),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    if tresp.clicked() {
                                        app.store_active_screenshot = i;
                                    }
                                }
                            });
                        });
                    }
                });

                // Right: Header capsule + short description + metadata table
                ui.vertical(|ui| {
                    ui.set_width(right_w);
                    let h_tex = app.images.get_or_load(&details.header_image);
                    let (hr, _) =
                        ui.allocate_exact_size(Vec2::new(right_w, right_w * 0.46), Sense::hover());
                    paint_cover_image(ui, hr, h_tex, &details.name, 0);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(&details.short_description)
                            .size(12.0)
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.add_space(8.0);

                    if let Some(rev) = &details.review_summary {
                        meta_row(ui, "REVIEWS", rev, theme::ACCENT_BLUE_SOFT);
                    }
                    if let Some(players) = details.current_players {
                        meta_row(
                            ui,
                            "PLAYING NOW",
                            &format_commas(players),
                            theme::INGAME_GREEN,
                        );
                    }
                    meta_row(
                        ui,
                        "RELEASE DATE",
                        &details.release_date,
                        theme::TEXT_PRIMARY,
                    );
                    if !details.developers.is_empty() {
                        meta_row(
                            ui,
                            "DEVELOPER",
                            &details.developers.join(", "),
                            theme::TEXT_STORE_LINK,
                        );
                    }
                    if !details.publishers.is_empty() {
                        meta_row(
                            ui,
                            "PUBLISHER",
                            &details.publishers.join(", "),
                            theme::TEXT_STORE_LINK,
                        );
                    }
                    if !details.genres.is_empty() {
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            for g in &details.genres {
                                theme::status_badge(ui, g, theme::TEXT_STORE_LINK);
                            }
                        });
                    }
                });
            });
        });

    ui.add_space(14.0);

    // Purchase / Play / Inspect bar
    egui::Frame::new()
        .fill(Color32::from_rgb(0x28, 0x35, 0x45))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let price_txt = if details.is_free {
                    "Free to Play".to_string()
                } else {
                    details
                        .price_formatted
                        .clone()
                        .unwrap_or_else(|| "View on Steam".to_string())
                };
                ui.label(
                    RichText::new(format!("{} — {}", details.name, price_txt))
                        .size(16.0)
                        .strong()
                        .color(Color32::WHITE),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let is_installed = app.games.iter().any(|g| g.appid == appid && g.installed);
                    if is_installed {
                        if theme::steam_play_button(ui, "PLAY", false, Vec2::new(136.0, 36.0))
                            .clicked()
                        {
                            app.launch_game_by_id(appid);
                        }
                    } else if theme::primary_button(
                        ui,
                        "Open in Steam",
                        theme::PLAY_GREEN,
                        Vec2::new(132.0, 34.0),
                    )
                    .clicked()
                    {
                        let uri = format!("steam://store/{appid}");
                        let _ = local_steam::spawn_steam_uri(
                            &uri,
                            app.local_info.steam_binary.as_deref(),
                        );
                    }
                    if theme::secondary_button(ui, "Inspect Depots").clicked() {
                        app.open_depot_inspector(appid);
                    }
                    if theme::secondary_button(ui, "Open in Browser").clicked() {
                        let _ = open::that(format!("https://store.steampowered.com/app/{appid}/"));
                    }
                });
            });
        });

    ui.add_space(14.0);
    theme::card_frame().show(ui, |ui| {
        ui.label(
            RichText::new("ABOUT THIS GAME")
                .size(13.0)
                .strong()
                .color(Color32::WHITE),
        );
        ui.separator();
        let text = if !details.about_text.is_empty() {
            &details.about_text
        } else {
            &details.short_description
        };
        ui.label(RichText::new(text).size(12.5).color(theme::TEXT_SECONDARY));
    });

    if !details.reviews.is_empty() {
        ui.add_space(14.0);
        let total = details.total_positive + details.total_negative;
        let pct = (details.total_positive * 100)
            .checked_div(total)
            .unwrap_or(0);
        theme::card_frame().show(ui, |ui| {
            ui.label(
                RichText::new(format!(
                    "USER REVIEWS  ({}% positive of {})",
                    pct,
                    format_commas(total)
                ))
                .size(13.0)
                .strong()
                .color(Color32::WHITE),
            );
            ui.add_space(8.0);
            for rv in &details.reviews {
                let col = if rv.voted_up {
                    theme::ACCENT_BLUE_SOFT
                } else {
                    theme::DANGER_RED
                };
                egui::Frame::new()
                    .fill(theme::BG_DARK)
                    .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            theme::status_badge(
                                ui,
                                if rv.voted_up {
                                    "Recommended"
                                } else {
                                    "Not Recommended"
                                },
                                col,
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{:.1} hrs on record · {}",
                                    rv.author_playtime_hrs,
                                    format_unix_date(Some(rv.timestamp))
                                ))
                                .size(10.5)
                                .color(theme::TEXT_MUTED),
                            );
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(&rv.text)
                                .size(12.0)
                                .color(theme::TEXT_SECONDARY),
                        );
                    });
                ui.add_space(6.0);
            }
        });
    }

    let _ = format_price;
}

fn meta_row(ui: &mut egui::Ui, label: &str, value: &str, val_color: Color32) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [92.0, 16.0],
            egui::Label::new(RichText::new(label).size(9.5).color(theme::TEXT_MUTED)),
        );
        ui.add(egui::Label::new(RichText::new(value).size(11.5).color(val_color)).truncate());
    });
}

fn format_commas(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
