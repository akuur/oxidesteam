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
                .fill(theme::BG_ABYSS)
                .inner_margin(Margin::same(0)),
        )
        .show(ui, |ui| {
            let full = ui.available_rect_before_wrap();
            theme::paint_store_backdrop(ui.painter(), full);

            egui::ScrollArea::vertical()
                .id_salt("steam_store_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let outer_w = ui.available_width();
                    let col_w = outer_w.min(1090.0);
                    let pad_x = ((outer_w - col_w) * 0.5).max(20.0);

                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(pad_x as i8, 18))
                        .show(ui, |ui| {
                            ui.set_width(col_w);

                            // Authentic Valve Steam Store blue sub-navigation ribbon (`0px` corners)
                            let (nav_r, _) =
                                ui.allocate_exact_size(Vec2::new(col_w, 36.0), Sense::hover());
                            let nr_cr = CornerRadius::same(0);
                            theme::paint_h_gradient(
                                ui.painter(),
                                nav_r,
                                Color32::from_rgb(0x28, 0x5d, 0x8d),
                                Color32::from_rgb(0x18, 0x3b, 0x5e),
                            );
                            ui.painter().rect_stroke(
                                nav_r,
                                nr_cr,
                                Stroke::new(1.0, Color32::from_black_alpha(70)),
                                egui::StrokeKind::Inside,
                            );

                            let mut nav_ui = ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(nav_r.shrink2(egui::vec2(14.0, 4.0)))
                                    .layout(Layout::left_to_right(Align::Center)),
                            );
                            nav_ui.spacing_mut().item_spacing.x = 20.0;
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
                                        RichText::new(label)
                                            .font(if active {
                                                theme::font_bold(12.2)
                                            } else {
                                                theme::font_medium(12.2)
                                            })
                                            .color(if active {
                                                Color32::WHITE
                                            } else {
                                                Color32::from_rgb(0xc6, 0xd8, 0xe8)
                                            }),
                                    )
                                    .sense(Sense::click()),
                                );
                                if active {
                                    nav_ui.painter().rect_filled(
                                        Rect::from_min_max(
                                            pos2(r.rect.left(), r.rect.bottom() + 2.0),
                                            pos2(r.rect.right(), r.rect.bottom() + 4.0),
                                        ),
                                        1.0,
                                        theme::ACCENT_CYAN,
                                    );
                                }
                                if r.clicked() {
                                    app.store_category = cat;
                                    app.selected_store_appid = None;
                                    app.store_search_results.clear();
                                }
                            }

                            // Right-aligned search box & Wishlist button (authentic Steam Store `#316282`)
                            nav_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                // Flush classic Steam Store search box + icon button (`24px` tall, icon on right)
                                ui.allocate_ui_with_layout(
                                    Vec2::new(239.0, 24.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.spacing_mut().item_spacing.x = 0.0;
                                        let s_resp = egui::Frame::new()
                                            .fill(Color32::from_rgb(0x22, 0x43, 0x5e))
                                            .stroke(Stroke::new(
                                                1.0,
                                                Color32::from_rgb(0x10, 0x22, 0x33),
                                            ))
                                            .corner_radius(CornerRadius {
                                                nw: 2,
                                                sw: 2,
                                                ne: 0,
                                                se: 0,
                                            })
                                            .inner_margin(Margin::symmetric(8, 2))
                                            .show(ui, |ui| {
                                                let te = ui.add_sized(
                                                    [195.0, 18.0],
                                                    egui::TextEdit::singleline(
                                                        &mut app.store_search,
                                                    )
                                                    .frame(egui::Frame::NONE)
                                                    .hint_text("search"),
                                                );
                                                if app.focus_store_search {
                                                    te.request_focus();
                                                    app.focus_store_search = false;
                                                }
                                                te
                                            })
                                            .inner;
                                        let (btn_r, btn_resp) = ui.allocate_exact_size(
                                            Vec2::new(26.0, 24.0),
                                            Sense::click(),
                                        );
                                        ui.painter().rect_filled(
                                            btn_r,
                                            CornerRadius {
                                                nw: 0,
                                                sw: 0,
                                                ne: 2,
                                                se: 2,
                                            },
                                            if btn_resp.hovered() {
                                                Color32::from_rgb(0x66, 0xc0, 0xf4)
                                            } else {
                                                Color32::from_rgb(0x4f, 0x95, 0xc2)
                                            },
                                        );
                                        icons::draw_search(
                                            ui.painter(),
                                            btn_r.center(),
                                            4.6,
                                            Color32::from_rgb(0x0d, 0x16, 0x22),
                                        );
                                        let enter = s_resp.lost_focus()
                                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                        if (enter || btn_resp.clicked())
                                            && !app.store_search.trim().is_empty()
                                        {
                                            app.store_show_wishlist = false;
                                            app.search_store();
                                        }
                                    },
                                );
                                let wl_label = format!("Wishlist ({})", app.settings.wishlist.len());
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(wl_label).size(11.0).color(Color32::WHITE),
                                        )
                                        .min_size(Vec2::new(0.0, 24.0))
                                        .fill(if app.store_show_wishlist {
                                            theme::preset_accent(app.settings.theme_preset)
                                        } else {
                                            Color32::from_rgb(0x31, 0x62, 0x82)
                                        })
                                        .stroke(Stroke::NONE)
                                        .corner_radius(CornerRadius::same(2)),
                                    )
                                    .clicked()
                                {
                                    app.selected_store_appid = None;
                                    app.store_show_wishlist = !app.store_show_wishlist;
                                    if app.store_show_wishlist {
                                        for w in &app.settings.wishlist {
                                            if !app.store_details.contains_key(&w.appid) {
                                                app.backend.send(
                                                    crate::backend::BackendCommand::LoadAppDetails {
                                                        appid: w.appid,
                                                        country: app.settings.store_country.clone(),
                                                        language: app.settings.store_language.clone(),
                                                    },
                                                );
                                            }
                                        }
                                    }
                                }
                            });

                            ui.add_space(20.0);

                            if let Some(appid) = app.selected_store_appid {
                                draw_store_app_page(app, ui, appid);
                            } else if app.store_show_wishlist {
                                draw_wishlist_view(app, ui);
                            } else if !app.store_search_results.is_empty() {
                                ui.horizontal(|ui| {
                                    let shown_count = if app.settings.hide_store_clutter {
                                        app.store_search_results
                                            .iter()
                                            .filter(|r| !is_store_clutter(&r.name))
                                            .count()
                                    } else {
                                        app.store_search_results.len()
                                    };
                                    ui.label(
                                        RichText::new(format!(
                                            "SEARCH RESULTS ({shown_count})"
                                        ))
                                        .font(theme::font_bold(12.5))
                                        .color(Color32::WHITE),
                                    );
                                    if ui
                                        .checkbox(
                                            &mut app.settings.hide_store_clutter,
                                            "Hide DLC / Soundtrack / Demo",
                                        )
                                        .changed()
                                    {
                                        app.save_settings();
                                    }
                                    if theme::secondary_button(ui, "Clear Search").clicked() {
                                        app.store_search.clear();
                                        app.store_search_results.clear();
                                    }
                                });
                                ui.add_space(10.0);
                                let items: Vec<_> = app
                                    .store_search_results
                                    .iter()
                                    .filter(|r| {
                                        !app.settings.hide_store_clutter
                                            || !is_store_clutter(&r.name)
                                    })
                                    .cloned()
                                    .collect();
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

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("FEATURED & RECOMMENDED")
                    .font(theme::font_bold(12.0))
                    .color(theme::TEXT_PRIMARY),
            );
        });
        ui.add_space(8.0);

        let hero_h = 294.0;
        let left_w = (col_w * 0.62).floor();
        let right_w = col_w - left_w;
        let (box_r, _) = ui.allocate_exact_size(Vec2::new(col_w, hero_h), Sense::hover());
        let cr = CornerRadius::same(0);

        theme::paint_soft_shadow(ui.painter(), box_r, cr, 16, 130, 4);
        ui.painter().rect_filled(box_r, cr, theme::BG_STORE_SPOT);

        let img_r = Rect::from_min_size(box_r.min, Vec2::new(left_w, hero_h));
        let info_r =
            Rect::from_min_size(pos2(img_r.right(), box_r.top()), Vec2::new(right_w, hero_h));

        // Interactive screenshot hover preview inside right 2x2 grid
        let mut hovered_shot_url: Option<String> = None;
        let details_opt = app.store_details.get(&spot.appid).cloned();
        let mini_y = info_r.top() + 58.0;
        let mini_gap = 8.0;
        let mini_w = (right_w - 40.0 - mini_gap) * 0.5;
        let mini_h = 66.0;
        let mut mini_rects = Vec::with_capacity(4);
        for i in 0..4 {
            let cx = (i % 2) as f32;
            let cy = (i / 2) as f32;
            let mr = Rect::from_min_size(
                pos2(
                    info_r.left() + 20.0 + cx * (mini_w + mini_gap),
                    mini_y + cy * (mini_h + mini_gap),
                ),
                Vec2::new(mini_w, mini_h),
            );
            let mresp = ui.interact(
                mr,
                ui.scope_id().with(("spot_mini", spot.appid, i)),
                Sense::hover(),
            );
            if mresp.hovered()
                && let Some(ref d) = details_opt
                && let Some(shot) = d.screenshots.get(i)
            {
                hovered_shot_url = Some(shot.full_url.clone());
            }
            mini_rects.push((i, mr, mresp.hovered()));
        }

        let main_url = hovered_shot_url.as_deref().unwrap_or(&spot.header_image);
        let tex = app.images.get_or_load(main_url);
        if let Some(t) = tex {
            let [tw, th] = t.resolution();
            let tex_aspect = tw as f32 / (th.max(1) as f32);
            let dst_aspect = img_r.width() / img_r.height().max(1.0);
            // Fit tightly without slicing logos near bottom edge
            let uv = if tex_aspect > dst_aspect {
                let crop = (dst_aspect / tex_aspect) * 0.5;
                Rect::from_min_max(pos2(0.5 - crop, 0.0), pos2(0.5 + crop, 1.0))
            } else {
                let crop = (tex_aspect / dst_aspect).clamp(0.0, 1.0);
                let top = ((1.0 - crop) * 0.72).clamp(0.0, 1.0 - crop);
                Rect::from_min_max(pos2(0.0, top), pos2(1.0, top + crop))
            };
            egui::Image::from_texture(egui::load::SizedTexture::from_handle(t))
                .uv(uv)
                .corner_radius(CornerRadius::same(0))
                .paint_at(ui, img_r);
        } else {
            paint_cover_image(ui, img_r, None, &spot.name, 0);
        }
        // Classic Steam Store dark right panel (sharp corners)
        ui.painter().rect_filled(
            info_r,
            CornerRadius::same(0),
            Color32::from_rgb(0x0b, 0x13, 0x1b),
        );

        ui.painter().text(
            pos2(info_r.left() + 20.0, info_r.top() + 34.0),
            egui::Align2::LEFT_CENTER,
            truncate_chars(&spot.name, 26),
            theme::font_bold(21.0),
            Color32::WHITE,
        );

        for (i, mr, m_hov) in mini_rects {
            if let Some(ref d) = details_opt
                && let Some(shot) = d.screenshots.get(i)
            {
                let st = app.images.get_or_load(&shot.thumbnail_url);
                paint_cover_image(ui, mr, st, "", 0);
            } else {
                ui.painter()
                    .rect_filled(mr, 0.0, Color32::from_rgb(0x18, 0x25, 0x35));
            }
            if m_hov {
                ui.painter().rect_stroke(
                    mr,
                    CornerRadius::same(0),
                    Stroke::new(1.5, theme::ACCENT_BLUE),
                    egui::StrokeKind::Inside,
                );
            }
        }

        ui.painter().text(
            pos2(info_r.left() + 20.0, info_r.bottom() - 78.0),
            egui::Align2::LEFT_CENTER,
            "Now Available",
            theme::font_medium(14.5),
            Color32::WHITE,
        );
        let badge_r = Rect::from_min_size(
            pos2(info_r.left() + 20.0, info_r.bottom() - 60.0),
            Vec2::new(76.0, 18.0),
        );
        ui.painter().rect_filled(
            badge_r,
            CornerRadius::same(2),
            Color32::from_rgb(0x34, 0x42, 0x52),
        );
        ui.painter().text(
            badge_r.center(),
            egui::Align2::CENTER_CENTER,
            "TOP SELLER",
            theme::font_regular(9.5),
            Color32::from_rgb(0xc6, 0xd4, 0xdf),
        );

        // Authentic Steam Store flush discount + price pair (`0px` gap, `0px` corners)
        let price_y = info_r.bottom() - 24.0;
        let mut px = info_r.left() + 20.0;
        if spot.discounted && spot.discount_percent > 0 {
            let dr = Rect::from_min_size(pos2(px, price_y - 11.0), Vec2::new(48.0, 22.0));
            ui.painter()
                .rect_filled(dr, CornerRadius::same(0), theme::DISCOUNT_BG);
            ui.painter().text(
                dr.center(),
                egui::Align2::CENTER_CENTER,
                format!("-{}%", spot.discount_percent),
                theme::font_bold(12.0),
                theme::DISCOUNT_GREEN,
            );
            px = dr.right();
        }
        let p_galley = ui.painter().layout_no_wrap(
            spot.price_label(),
            theme::font_medium(12.5),
            Color32::from_rgb(0xc6, 0xd4, 0xdf),
        );
        let pr_box = Rect::from_min_size(
            pos2(px, price_y - 11.0),
            Vec2::new(p_galley.size().x + 12.0, 22.0),
        );
        if spot.discounted && spot.discount_percent > 0 {
            ui.painter().rect_filled(
                pr_box,
                CornerRadius::same(0),
                Color32::from_rgb(0x34, 0x46, 0x54),
            );
        }
        ui.painter().galley(
            pos2(
                if spot.discounted && spot.discount_percent > 0 {
                    pr_box.left() + 6.0
                } else {
                    pr_box.left()
                },
                price_y - p_galley.size().y * 0.5,
            ),
            p_galley,
            Color32::from_rgb(0xc6, 0xd4, 0xdf),
        );

        let click_resp = ui.interact(img_r, ui.scope_id().with("store_hero_spot"), Sense::click());
        if click_resp.hovered() {
            ui.painter().rect_stroke(
                box_r,
                cr,
                Stroke::new(1.0, Color32::from_rgb(0x66, 0xc0, 0xf4)),
                egui::StrokeKind::Inside,
            );
        }
        if click_resp.clicked() {
            app.open_store_details(spot.appid);
        }

        // Sleek pill carousel dots
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let pad = (col_w - (spotlight_pool.len() as f32 * 22.0 + 70.0)) * 0.5;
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
                let is_cur = i == idx;
                let (dr, dresp) = ui.allocate_exact_size(Vec2::new(18.0, 12.0), Sense::click());
                ui.painter().rect_filled(
                    Rect::from_center_size(dr.center(), Vec2::new(14.0, 7.0)),
                    CornerRadius::same(1),
                    if is_cur {
                        Color32::from_rgb(0xb8, 0xc9, 0xd8)
                    } else {
                        Color32::from_white_alpha(52)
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
        ui.add_space(22.0);
    }

    // Active Category Grid
    let (title, list) = match app.store_category {
        StoreCategory::Specials => ("SPECIAL OFFERS", &featured.specials),
        StoreCategory::TopSellers => ("TOP SELLERS", &featured.top_sellers),
        StoreCategory::NewReleases => ("NEW & TRENDING", &featured.new_releases),
        StoreCategory::ComingSoon => ("COMING SOON", &featured.coming_soon),
    };
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .font(theme::font_bold(12.0))
                .color(theme::TEXT_PRIMARY),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::secondary_button(ui, "Refresh").clicked() {
                app.load_store_featured(true);
            }
        });
    });
    ui.add_space(10.0);
    draw_offer_grid(app, ui, list);

    // Compact Ranked Top Sellers Strip right below Specials
    if app.store_category == StoreCategory::Specials && !featured.top_sellers.is_empty() {
        ui.add_space(24.0);
        ui.label(
            RichText::new("TOP SELLERS RANKING")
                .font(theme::font_bold(12.0))
                .color(theme::TEXT_PRIMARY),
        );
        ui.add_space(8.0);
        let mut clicked_rank = None;
        for (i, item) in featured.top_sellers.iter().take(6).enumerate() {
            let tex = app.images.get_or_load(&item.header_image);
            let f = egui::Frame::new()
                .fill(Color32::from_rgb(0x16, 0x20, 0x2d))
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(0))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [28.0, 20.0],
                            egui::Label::new(
                                RichText::new(format!("#{}", i + 1))
                                    .font(theme::font_bold(13.5))
                                    .color(if i == 0 {
                                        theme::ACCENT_CYAN
                                    } else {
                                        theme::TEXT_MUTED
                                    }),
                            ),
                        );
                        let (ir, _) =
                            ui.allocate_exact_size(Vec2::new(124.0, 56.0), Sense::hover());
                        paint_cover_image(ui, ir, tex, &item.name, 0);
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(&item.name)
                                    .font(theme::font_bold(13.5))
                                    .color(Color32::WHITE),
                            );
                            let mut plats = Vec::new();
                            if item.windows {
                                plats.push("Windows");
                            }
                            if item.linux {
                                plats.push("Linux");
                            }
                            if item.mac {
                                plats.push("macOS");
                            }
                            ui.label(
                                RichText::new(plats.join(" · "))
                                    .size(10.5)
                                    .color(theme::TEXT_MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(item.price_label())
                                    .font(theme::font_bold(13.0))
                                    .color(theme::TEXT_PRIMARY),
                            );
                            if item.discounted && item.discount_percent > 0 {
                                theme::status_badge(
                                    ui,
                                    &format!("-{}%", item.discount_percent),
                                    theme::DISCOUNT_GREEN,
                                );
                            }
                        });
                    });
                })
                .response
                .interact(Sense::click());
            if f.hovered() {
                ui.painter().rect_stroke(
                    f.rect,
                    CornerRadius::same(0),
                    Stroke::new(1.0, Color32::from_rgb(0x66, 0xc0, 0xf4)),
                    egui::StrokeKind::Inside,
                );
            }
            if f.clicked() {
                clicked_rank = Some(item.appid);
            }
            ui.add_space(6.0);
        }
        if let Some(id) = clicked_rank {
            app.open_store_details(id);
        }
    }
}

fn draw_offer_grid(app: &mut OxideSteamApp, ui: &mut egui::Ui, items: &[StoreAppSummary]) {
    let avail_w = ui.available_width().max(260.0);
    let gap = 14.0;
    let cols = if avail_w >= 860.0 {
        3
    } else if avail_w >= 560.0 {
        2
    } else {
        1
    };
    let card_w = (avail_w - gap * (cols - 1) as f32) / cols as f32;
    let img_h = card_w * 0.46;
    let card_h = img_h + 62.0;
    let mut clicked = None;

    for row in items.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for item in row {
                let tex = app.images.get_or_load(&item.header_image);
                let (base_r, resp) =
                    ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
                let ht = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());
                let draw_r = base_r;
                let cr = CornerRadius::same(0);

                theme::paint_soft_shadow(ui.painter(), draw_r, cr, 10, 100, 2);
                ui.painter()
                    .rect_filled(draw_r, cr, Color32::from_rgb(0x16, 0x20, 0x2d));

                let img_r = Rect::from_min_size(draw_r.min, Vec2::new(card_w, img_h));
                paint_cover_image(ui, img_r, tex, &item.name, 0);

                // Subtle classic Steam Store blue gradient strip under capsule image
                theme::paint_h_gradient(
                    ui.painter(),
                    Rect::from_min_max(pos2(draw_r.left(), img_r.bottom()), draw_r.max),
                    Color32::from_rgb(0x1c, 0x39, 0x52),
                    Color32::from_rgb(0x13, 0x27, 0x38),
                );

                ui.painter().text(
                    pos2(draw_r.left() + 10.0, img_r.bottom() + 17.0),
                    egui::Align2::LEFT_CENTER,
                    truncate_chars(&item.name, 26),
                    theme::font_bold(12.5),
                    Color32::WHITE,
                );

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
                ui.painter().text(
                    pos2(draw_r.left() + 10.0, img_r.bottom() + 42.0),
                    egui::Align2::LEFT_CENTER,
                    plats.join(" · "),
                    theme::font_regular(10.5),
                    Color32::from_rgb(0x8f, 0xa8, 0xbc),
                );

                // Authentic Valve Steam Store flush discount block: #4c6b22 / #beee11 + #344654 / #c6d4df (0px gap, 0px corners)
                let py = img_r.bottom() + 42.0;
                let price_galley = ui.painter().layout_no_wrap(
                    item.price_label(),
                    theme::font_medium(12.0),
                    Color32::from_rgb(0xd4, 0xe4, 0xf2),
                );
                let price_box = Rect::from_min_size(
                    pos2(
                        draw_r.right() - 10.0 - price_galley.size().x - 12.0,
                        py - 11.0,
                    ),
                    Vec2::new(price_galley.size().x + 12.0, 22.0),
                );
                ui.painter().rect_filled(
                    price_box,
                    CornerRadius::same(0),
                    Color32::from_rgb(0x34, 0x46, 0x54),
                );
                ui.painter().galley(
                    pos2(price_box.left() + 6.0, py - price_galley.size().y * 0.5),
                    price_galley,
                    Color32::from_rgb(0xd4, 0xe4, 0xf2),
                );

                if item.discounted && item.discount_percent > 0 {
                    let disc_galley = ui.painter().layout_no_wrap(
                        format!("-{}%", item.discount_percent),
                        theme::font_bold(12.0),
                        theme::DISCOUNT_GREEN,
                    );
                    let disc_box = Rect::from_min_size(
                        pos2(price_box.left() - disc_galley.size().x - 10.0, py - 11.0),
                        Vec2::new(disc_galley.size().x + 10.0, 22.0),
                    );
                    ui.painter()
                        .rect_filled(disc_box, CornerRadius::same(0), theme::DISCOUNT_BG);
                    ui.painter().galley(
                        pos2(disc_box.left() + 5.0, py - disc_galley.size().y * 0.5),
                        disc_galley,
                        theme::DISCOUNT_GREEN,
                    );
                }

                if ht > 0.05 {
                    ui.painter().rect_stroke(
                        draw_r,
                        cr,
                        Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(0x66, 0xc0, 0xf4, (ht * 190.0) as u8),
                        ),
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
        if theme::secondary_button(ui, "← Back to Store").clicked() {
            app.selected_store_appid = None;
        }
        ui.add_space(10.0);
        ui.label(
            RichText::new(&details.name)
                .font(theme::font_bold(24.0))
                .color(Color32::WHITE),
        );
    });
    ui.add_space(12.0);

    let avail = ui.available_width();
    let gap = 18.0;
    let left_w = (avail * 0.61).floor();
    let right_w = avail - gap - left_w;

    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(0x0d, 0x15, 0x1f, 230))
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(0))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;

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
                        ui.add_space(8.0);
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
                                            CornerRadius::same(0),
                                            Stroke::new(2.0, theme::ACCENT_BLUE),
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

                ui.vertical(|ui| {
                    ui.set_width(right_w);
                    let h_tex = app.images.get_or_load(&details.header_image);
                    let (hr, _) =
                        ui.allocate_exact_size(Vec2::new(right_w, right_w * 0.46), Sense::hover());
                    paint_cover_image(ui, hr, h_tex, &details.name, 0);
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(&details.short_description)
                            .size(12.2)
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.add_space(10.0);

                    if let Some(rev) = &details.review_summary {
                        meta_row(ui, "REVIEWS", rev, theme::ACCENT_CYAN);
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
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                            for g in &details.genres {
                                theme::store_tag_chip(ui, g);
                            }
                        });
                    }
                    // Hardware / platform feature badges (VR, Controller, HDR, Ultrawide, Co-op, Linux)
                    let mut hw_badges: Vec<(&str, Color32)> = Vec::new();
                    let cats_lc = details.categories.join(" ").to_lowercase();
                    let body_lc = format!("{} {}", details.short_description, details.about_text)
                        .to_lowercase();
                    if details.linux {
                        hw_badges.push(("Linux Native", theme::INGAME_GREEN));
                    }
                    if cats_lc.contains("vr") || body_lc.contains("virtual reality") {
                        hw_badges.push(("VR", Color32::from_rgb(0xb8, 0x7a, 0xff)));
                    }
                    if cats_lc.contains("controller") {
                        hw_badges.push(("Controller", theme::ACCENT_CYAN));
                    }
                    if cats_lc.contains("co-op") || cats_lc.contains("coop") {
                        hw_badges.push(("Co-op", theme::PLAY_GREEN));
                    }
                    if body_lc.contains("hdr") {
                        hw_badges.push(("HDR", theme::WARN_AMBER));
                    }
                    if body_lc.contains("ultrawide") || body_lc.contains("21:9") {
                        hw_badges.push(("Ultrawide", theme::ACCENT_BLUE_SOFT));
                    }
                    if !hw_badges.is_empty() {
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            for (label, col) in hw_badges {
                                theme::status_badge(ui, label, col);
                            }
                        });
                    }
                });
            });
        });

    ui.add_space(14.0);

    egui::Frame::new()
        .fill(Color32::from_rgb(0x22, 0x2f, 0x3e))
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(2))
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
                        .font(theme::font_bold(16.0))
                        .color(Color32::WHITE),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let is_installed = app.games.iter().any(|g| g.appid == appid && g.installed);
                    if is_installed {
                        if theme::steam_play_button(ui, "PLAY", false, Vec2::new(138.0, 38.0))
                            .clicked()
                        {
                            app.launch_game_by_id(appid);
                        }
                    } else if theme::primary_button(
                        ui,
                        "Open in Steam",
                        theme::PLAY_GREEN,
                        Vec2::new(136.0, 36.0),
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
                    let wished = app.is_wishlisted(appid);
                    if theme::secondary_button(ui, if wished { "Wishlisted" } else { "+ Wishlist" })
                        .clicked()
                    {
                        app.toggle_wishlist(appid, &details.name);
                    }
                    if app.is_builtin_plugin_enabled("quick-links") {
                        if theme::secondary_button(ui, "ProtonDB").clicked() {
                            let _ = open::that(format!("https://www.protondb.com/app/{appid}"));
                        }
                        if theme::secondary_button(ui, "SteamDB").clicked() {
                            let _ = open::that(format!("https://steamdb.info/app/{appid}/"));
                        }
                    }
                });
            });
            // External plugin store links
            let ext_links: Vec<(String, String)> = app
                .external_plugins
                .iter()
                .filter(|p| app.is_external_plugin_enabled(&p.manifest.id))
                .flat_map(|p| p.manifest.store_links.iter())
                .map(|l| {
                    let url = crate::plugins::expand_template(
                        &l.url,
                        appid,
                        &details.name,
                        None,
                        None,
                        app.local_info.steam_root.as_deref(),
                        true,
                    );
                    (l.label.clone(), url)
                })
                .filter(|(_, u)| crate::plugins::is_safe_http_url(u))
                .collect();
            if !ext_links.is_empty() {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for (label, url) in ext_links {
                        if theme::secondary_button(ui, &label).clicked() {
                            let _ = open::that(&url);
                        }
                    }
                });
            }
        });

    ui.add_space(14.0);
    theme::card_frame().show(ui, |ui| {
        ui.label(
            RichText::new("ABOUT THIS GAME")
                .font(theme::font_bold(12.5))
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
                .font(theme::font_bold(12.5))
                .color(Color32::WHITE),
            );
            ui.add_space(8.0);
            for rv in &details.reviews {
                let col = if rv.voted_up {
                    theme::ACCENT_CYAN
                } else {
                    theme::DANGER_RED
                };
                egui::Frame::new()
                    .fill(Color32::from_rgb(0x16, 0x20, 0x2d))
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(2))
                    .inner_margin(Margin::same(12))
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
                        ui.add_space(5.0);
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

fn is_store_clutter(name: &str) -> bool {
    let l = name.to_lowercase();
    l.contains("soundtrack")
        || l.contains("artbook")
        || l.contains("art book")
        || l.contains(" demo")
        || l.ends_with("demo")
        || l.contains("skin pack")
        || l.contains("expansion")
}

fn draw_wishlist_view(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("WISHLIST ({})", app.settings.wishlist.len()))
                .font(theme::font_bold(14.0))
                .color(Color32::WHITE),
        );
        if theme::secondary_button(ui, "Back to Store").clicked() {
            app.store_show_wishlist = false;
        }
    });
    ui.add_space(10.0);
    if app.settings.wishlist.is_empty() {
        theme::card_frame().show(ui, |ui| {
            ui.label(
                RichText::new("Your local OxideSteam wishlist is empty. Open any game in the Store and click '+ Wishlist' to track categories and sale targets.")
                    .size(12.0)
                    .color(theme::TEXT_SECONDARY),
            );
        });
        return;
    }
    let mut dirty = false;
    let mut remove_id: Option<u32> = None;
    let mut open_id: Option<u32> = None;
    for w in &mut app.settings.wishlist {
        let details = app.store_details.get(&w.appid);
        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(&w.name)
                            .font(theme::font_bold(14.0))
                            .color(Color32::WHITE),
                    );
                    if let Some(d) = details {
                        let price = if d.is_free {
                            "Free".to_string()
                        } else {
                            d.price_formatted
                                .clone()
                                .unwrap_or_else(|| "N/A".to_string())
                        };
                        let alert = d.discount_percent >= w.target_discount_pct
                            && w.target_discount_pct > 0;
                        let col = if alert {
                            theme::DISCOUNT_GREEN
                        } else {
                            theme::TEXT_SECONDARY
                        };
                        ui.label(
                            RichText::new(format!(
                                "{price}{} · alert >= {}% off",
                                if d.discount_percent > 0 {
                                    format!(" (-{}%)", d.discount_percent)
                                } else {
                                    String::new()
                                },
                                w.target_discount_pct
                            ))
                            .size(11.5)
                            .color(col),
                        );
                    }
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Category:")
                                .size(11.0)
                                .color(theme::TEXT_MUTED),
                        );
                        if ui
                            .add_sized([120.0, 20.0], egui::TextEdit::singleline(&mut w.category))
                            .changed()
                        {
                            dirty = true;
                        }
                        ui.label(
                            RichText::new("Target %:")
                                .size(11.0)
                                .color(theme::TEXT_MUTED),
                        );
                        if ui
                            .add(egui::DragValue::new(&mut w.target_discount_pct).range(0..=95))
                            .changed()
                        {
                            dirty = true;
                        }
                    });
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::secondary_button(ui, "Remove").clicked() {
                        remove_id = Some(w.appid);
                    }
                    if theme::secondary_button(ui, "View").clicked() {
                        open_id = Some(w.appid);
                    }
                });
            });
        });
        ui.add_space(6.0);
    }
    if let Some(id) = remove_id {
        app.settings.wishlist.retain(|w| w.appid != id);
        dirty = true;
    }
    if dirty {
        app.save_settings();
    }
    if let Some(id) = open_id {
        app.store_show_wishlist = false;
        app.open_store_details(id);
    }
}

fn meta_row(ui: &mut egui::Ui, label: &str, value: &str, val_color: Color32) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [92.0, 16.0],
            egui::Label::new(
                RichText::new(label)
                    .font(theme::font_bold(9.5))
                    .color(theme::TEXT_MUTED),
            ),
        );
        ui.add(
            egui::Label::new(
                RichText::new(value)
                    .font(theme::font_medium(11.5))
                    .color(val_color),
            )
            .truncate(),
        );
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
