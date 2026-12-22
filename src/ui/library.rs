use crate::app::OxideSteamApp;
use crate::backend::{BackendCommand, local_steam};
use crate::models::{
    GameEntry, LibraryFilter, LibrarySort, LibraryViewMode, format_bytes, format_playtime,
    format_unix_date,
};
use crate::theme;
use crate::ui::{icons, paint_cover_image};
use egui::{
    Align, Color32, CornerRadius, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2, pos2,
};

pub fn draw(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    // 1:1 Official Steam Library Sidebar (#171d25)
    let sidebar_frame = egui::Frame::new()
        .fill(theme::BG_DARK)
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x11, 0x16, 0x1d)))
        .inner_margin(Margin::symmetric(0, 0));

    egui::Panel::left("steam_library_sidebar")
        .resizable(true)
        .default_size(260.0)
        .size_range(210.0..=360.0)
        .frame(sidebar_frame)
        .show(ui, |ui| {
            draw_sidebar(app, ui);
        });

    // Main Steam Library canvas (#1b2838)
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme::BG_DEEP)
                .inner_margin(Margin::same(0)),
        )
        .show(ui, |ui| match app.library_view_mode {
            LibraryViewMode::Grid => draw_home_shelves(app, ui),
            LibraryViewMode::Detail => {
                if let Some(appid) = app.selected_game_appid {
                    draw_game_detail(app, ui, appid);
                } else {
                    draw_home_shelves(app, ui);
                }
            }
        });
}

fn draw_sidebar(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    egui::Frame::new()
        .inner_margin(Margin::symmetric(8, 8))
        .show(ui, |ui| {
            // Row 1: Wide HOME button + square grid/refresh button
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let home_active = app.library_view_mode == LibraryViewMode::Grid;
                let home_w = ui.available_width() - 32.0;
                let (hr, hresp) = ui.allocate_exact_size(Vec2::new(home_w, 28.0), Sense::click());
                ui.painter().rect_filled(
                    hr,
                    CornerRadius::same(2),
                    if home_active {
                        Color32::from_rgb(0x2f, 0x37, 0x44)
                    } else if hresp.hovered() {
                        Color32::from_rgb(0x2a, 0x31, 0x3c)
                    } else {
                        Color32::from_rgb(0x22, 0x27, 0x30)
                    },
                );
                ui.painter().text(
                    pos2(hr.left() + 12.0, hr.center().y),
                    egui::Align2::LEFT_CENTER,
                    "HOME",
                    egui::FontId::proportional(11.5),
                    if home_active {
                        Color32::WHITE
                    } else {
                        theme::TEXT_PRIMARY
                    },
                );
                if hresp.clicked() {
                    app.go_library_home();
                }

                let (gr, gresp) = ui.allocate_exact_size(Vec2::new(27.0, 28.0), Sense::click());
                ui.painter().rect_filled(
                    gr,
                    CornerRadius::same(2),
                    if gresp.hovered() {
                        Color32::from_rgb(0x31, 0x39, 0x46)
                    } else {
                        Color32::from_rgb(0x22, 0x27, 0x30)
                    },
                );
                icons::draw_home_grid(ui.painter(), gr.center(), 10.0, theme::TEXT_PRIMARY);
                if gresp.on_hover_text("View All Collections / Home").clicked() {
                    app.go_library_home();
                }
            });

            ui.add_space(6.0);

            // Row 2: GAMES dropdown + Clock sort + Blue Play-Circle "Ready to Play" filter
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let filter_w = (ui.available_width() - 56.0).max(100.0);
                egui::ComboBox::from_id_salt("steam_sidebar_filter")
                    .width(filter_w)
                    .selected_text(match app.library_filter {
                        LibraryFilter::All => "GAMES",
                        LibraryFilter::Installed => "INSTALLED GAMES",
                        LibraryFilter::OwnedNotInstalled => "CLOUD GAMES",
                        LibraryFilter::Updates => "UPDATES",
                        LibraryFilter::Tools => "TOOLS",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut app.library_filter, LibraryFilter::All, "Games");
                        ui.selectable_value(
                            &mut app.library_filter,
                            LibraryFilter::Installed,
                            "Installed Games",
                        );
                        ui.selectable_value(
                            &mut app.library_filter,
                            LibraryFilter::OwnedNotInstalled,
                            "Cloud Games",
                        );
                        ui.selectable_value(
                            &mut app.library_filter,
                            LibraryFilter::Updates,
                            "Updates Required",
                        );
                        ui.selectable_value(
                            &mut app.library_filter,
                            LibraryFilter::Tools,
                            "Tools & Runtimes",
                        );
                    });

                let (cr, cresp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                let sort_recent = app.library_sort == LibrarySort::RecentlyPlayed;
                ui.painter().rect_filled(
                    cr,
                    CornerRadius::same(2),
                    if sort_recent {
                        Color32::from_rgb(0x27, 0x41, 0x5c)
                    } else if cresp.hovered() {
                        theme::BG_ROW_HOVER
                    } else {
                        Color32::TRANSPARENT
                    },
                );
                icons::draw_clock(
                    ui.painter(),
                    cr.center(),
                    5.5,
                    if sort_recent {
                        theme::ACCENT_BLUE_SOFT
                    } else {
                        theme::TEXT_MUTED
                    },
                );
                if cresp.on_hover_text("Toggle sort by Recent").clicked() {
                    app.library_sort = if sort_recent {
                        LibrarySort::Name
                    } else {
                        LibrarySort::RecentlyPlayed
                    };
                }

                let (pr, presp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                ui.painter().rect_filled(
                    pr,
                    CornerRadius::same(2),
                    if app.ready_only_filter {
                        Color32::from_rgb(0x1f, 0x56, 0x80)
                    } else if presp.hovered() {
                        theme::BG_ROW_HOVER
                    } else {
                        Color32::TRANSPARENT
                    },
                );
                ui.painter().circle_stroke(
                    pr.center(),
                    6.2,
                    Stroke::new(
                        1.2,
                        if app.ready_only_filter {
                            theme::ACCENT_BLUE_SOFT
                        } else {
                            theme::TEXT_MUTED
                        },
                    ),
                );
                icons::draw_play_triangle(
                    ui.painter(),
                    pr.center() + egui::vec2(0.5, 0.0),
                    3.6,
                    if app.ready_only_filter {
                        theme::ACCENT_BLUE_SOFT
                    } else {
                        theme::TEXT_MUTED
                    },
                );
                if presp
                    .on_hover_text("Show Ready to Play (Installed) only")
                    .clicked()
                {
                    app.ready_only_filter = !app.ready_only_filter;
                }
            });

            ui.add_space(6.0);

            // Row 3: Recessed dark search bar with vector glass + refresh icon
            egui::Frame::new()
                .fill(theme::BG_INPUT)
                .stroke(Stroke::new(1.0, Color32::from_rgb(0x23, 0x2c, 0x38)))
                .corner_radius(CornerRadius::same(2))
                .inner_margin(Margin::symmetric(6, 3))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (sr, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                        icons::draw_search(ui.painter(), sr.center(), 5.0, theme::TEXT_MUTED);
                        ui.add_sized(
                            [ui.available_width() - 24.0, 20.0],
                            egui::TextEdit::singleline(&mut app.library_search)
                                .frame(egui::Frame::NONE)
                                .hint_text("Search by Name"),
                        );
                        let (rr, rresp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
                        icons::draw_refresh(
                            ui.painter(),
                            rr.center(),
                            4.8,
                            if rresp.hovered() {
                                Color32::WHITE
                            } else {
                                theme::TEXT_MUTED
                            },
                        );
                        if rresp
                            .on_hover_text("Rescan local Steam libraries")
                            .clicked()
                        {
                            app.rescan_local();
                            if app.cm_state.is_signed_in() {
                                app.backend.send(BackendCommand::SyncOwnedGames);
                            }
                        }
                    });
                });
        });

    ui.separator();

    // Accordion Tree Groups (tight 22px Steam rows with real 16x16 icons!)
    let (favs, installed, cloud, tools) = app.sidebar_groups();
    let mut clicked_id = None;
    let mut ctx_action: Option<(u32, &'static str)> = None;

    egui::ScrollArea::vertical()
        .id_salt("steam_sidebar_tree")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;

            if !favs.is_empty() {
                draw_group_header(ui, "FAVORITES", favs.len(), &mut app.group_favorites_open);
                if app.group_favorites_open {
                    for appid in favs {
                        draw_sidebar_game_row(app, ui, appid, &mut clicked_id, &mut ctx_action);
                    }
                }
            }

            if app.library_filter != LibraryFilter::Tools {
                draw_group_header(ui, "INSTALLED", installed.len(), &mut app.group_games_open);
                if app.group_games_open {
                    for appid in installed {
                        draw_sidebar_game_row(app, ui, appid, &mut clicked_id, &mut ctx_action);
                    }
                }
            }

            if !cloud.is_empty() && app.library_filter != LibraryFilter::Tools {
                draw_group_header(ui, "UNCATEGORIZED", cloud.len(), &mut app.group_cloud_open);
                if app.group_cloud_open {
                    for appid in cloud {
                        draw_sidebar_game_row(app, ui, appid, &mut clicked_id, &mut ctx_action);
                    }
                }
            }

            if !tools.is_empty() {
                draw_group_header(
                    ui,
                    "TOOLS & RUNTIMES",
                    tools.len(),
                    &mut app.group_tools_open,
                );
                if app.group_tools_open || app.library_filter == LibraryFilter::Tools {
                    for appid in tools {
                        draw_sidebar_game_row(app, ui, appid, &mut clicked_id, &mut ctx_action);
                    }
                }
            }
        });

    if let Some(id) = clicked_id {
        app.select_library_game(id);
    }
    if let Some((id, action)) = ctx_action {
        match action {
            "play" => app.launch_game_by_id(id),
            "details" => app.select_library_game(id),
            "store" => app.open_store_details(id),
            "depots" => app.open_depot_inspector(id),
            "fav" => app.toggle_favorite(id),
            "browse" => {
                if let Some(p) = app
                    .games
                    .iter()
                    .find(|g| g.appid == id)
                    .and_then(|g| g.full_install_path())
                {
                    let _ = open::that(p);
                }
            }
            "verify" => {
                let uri = format!("steam://validate/{id}");
                let _ = local_steam::spawn_steam_uri(&uri, app.local_info.steam_binary.as_deref());
                app.push_toast(
                    format!("Requested Steam file verification for app {id}"),
                    false,
                );
            }
            "uninstall" => {
                let uri = format!("steam://uninstall/{id}");
                let _ = local_steam::spawn_steam_uri(&uri, app.local_info.steam_binary.as_deref());
            }
            _ => {}
        }
    }
}

fn draw_group_header(ui: &mut egui::Ui, label: &str, count: usize, open: &mut bool) {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, 0.0, Color32::from_rgb(0x21, 0x29, 0x35));
    } else {
        theme::paint_h_gradient(
            ui.painter(),
            rect,
            Color32::from_rgb(0x1f, 0x27, 0x33),
            Color32::from_rgb(0x17, 0x1d, 0x25),
        );
    }
    let ch_c = pos2(rect.left() + 12.0, rect.center().y);
    if *open {
        icons::draw_chevron_down(ui.painter(), ch_c, 3.0, theme::TEXT_SECONDARY);
    } else {
        icons::draw_chevron_right(ui.painter(), ch_c, 3.0, theme::TEXT_SECONDARY);
    }
    ui.painter().text(
        pos2(rect.left() + 22.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        format!("{label} ({count})"),
        egui::FontId::proportional(10.5),
        theme::TEXT_SECONDARY,
    );
    if resp.clicked() {
        *open = !*open;
    }
}

fn draw_sidebar_game_row(
    app: &mut OxideSteamApp,
    ui: &mut egui::Ui,
    appid: u32,
    clicked_id: &mut Option<u32>,
    ctx_action: &mut Option<(u32, &'static str)>,
) {
    let Some(game) = app.games.iter().find(|g| g.appid == appid).cloned() else {
        return;
    };
    let is_sel =
        app.selected_game_appid == Some(appid) && app.library_view_mode == LibraryViewMode::Detail;
    let is_fav = app.is_favorite(appid);

    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click());
    if is_sel {
        theme::paint_h_gradient(
            ui.painter(),
            rect,
            Color32::from_rgb(0x3a, 0x4d, 0x62),
            Color32::from_rgb(0x28, 0x35, 0x44),
        );
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, theme::BG_ROW_HOVER);
    }

    // Miniature 16x16 official Steam game icon
    let icon_rect =
        Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), Vec2::splat(15.0));
    let icon_src = game.icon_source();
    let tex = icon_src.as_deref().and_then(|s| app.images.get_or_load(s));
    if let Some(t) = tex {
        ui.painter().image(
            t.id(),
            icon_rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            if game.installed {
                Color32::WHITE
            } else {
                Color32::from_white_alpha(115)
            },
        );
    } else {
        ui.painter()
            .rect_filled(icon_rect, 2.0, Color32::from_rgb(0x2b, 0x36, 0x45));
    }

    let text_col = if is_sel {
        Color32::WHITE
    } else if game.needs_update() {
        theme::ACCENT_BLUE_SOFT
    } else if game.installed {
        Color32::from_rgb(0xc6, 0xd4, 0xdf)
    } else {
        Color32::from_rgb(0x70, 0x7b, 0x87)
    };
    ui.painter().text(
        pos2(rect.left() + 33.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        truncate(&game.name, 29),
        egui::FontId::proportional(11.8),
        text_col,
    );

    if resp.clicked() {
        *clicked_id = Some(appid);
    }
    resp.context_menu(|ui| {
        if game.installed && ui.button("Play").clicked() {
            *ctx_action = Some((appid, "play"));
            ui.close();
        }
        if ui.button("View Details").clicked() {
            *ctx_action = Some((appid, "details"));
            ui.close();
        }
        if ui
            .button(if is_fav {
                "Remove from Favorites"
            } else {
                "Add to Favorites"
            })
            .clicked()
        {
            *ctx_action = Some((appid, "fav"));
            ui.close();
        }
        ui.separator();
        if ui.button("Store Page").clicked() {
            *ctx_action = Some((appid, "store"));
            ui.close();
        }
        if ui.button("Inspect Depots").clicked() {
            *ctx_action = Some((appid, "depots"));
            ui.close();
        }
        if game.installed {
            ui.separator();
            if ui.button("Browse Local Files").clicked() {
                *ctx_action = Some((appid, "browse"));
                ui.close();
            }
            if ui.button("Verify Integrity of Files").clicked() {
                *ctx_action = Some((appid, "verify"));
                ui.close();
            }
            if ui.button("Uninstall…").clicked() {
                *ctx_action = Some((appid, "uninstall"));
                ui.close();
            }
        }
    });
}

/// 1:1 Official Steam Library HOME View:
/// 1) WHAT'S NEW horizontal news strip
/// 2) RECENT GAMES shelf (wide landscape first hero card + vertical 2:3 capsules)
/// 3) ALL GAMES capsule shelf
fn draw_home_shelves(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    let appids = app.filtered_library_appids();

    egui::ScrollArea::vertical()
        .id_salt("steam_home_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Subtle top-down gradient matching Steam Library Home (#233345 -> #19212c)
            let full = ui.available_rect_before_wrap();
            theme::paint_v_gradient(
                ui.painter(),
                Rect::from_min_size(full.min, Vec2::new(full.width(), 320.0)),
                Color32::from_rgb(0x23, 0x33, 0x45),
                theme::BG_DEEP,
            );

            egui::Frame::new().inner_margin(Margin::symmetric(24, 18)).show(ui, |ui| {
                // SECTION 1: WHAT'S NEW
                ui.label(
                    RichText::new("WHAT'S NEW")
                        .size(12.0)
                        .strong()
                        .color(theme::TEXT_SECONDARY),
                );
                ui.add_space(6.0);
                if app.news_feed.is_empty() {
                    ui.label(RichText::new("Loading latest game updates…").size(11.5).color(theme::TEXT_MUTED));
                } else {
                    // Pick 1 latest news item per distinct game so What's New showcases variety like real Steam
                    let mut seen_apps = std::collections::HashSet::new();
                    let mut items = Vec::new();
                    for n in &app.news_feed {
                        if seen_apps.insert(n.appid) {
                            items.push(n.clone());
                            if items.len() >= 4 {
                                break;
                            }
                        }
                    }
                    let avail = ui.available_width().max(400.0);
                    let gap = 12.0;
                    let card_w = ((avail - gap * 3.0) / 4.0).clamp(190.0, 290.0);
                    egui::ScrollArea::horizontal()
                        .id_salt("whats_new_strip")
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                for item in &items {
                                    let hdr = format!(
                                        "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{}/header.jpg",
                                        item.appid
                                    );
                                    let local_hdr = app
                                        .games
                                        .iter()
                                        .find(|g| g.appid == item.appid)
                                        .and_then(|g| g.local_header.as_ref())
                                        .map(|p| format!("file://{}", p.display()));
                                    let src = local_hdr.unwrap_or(hdr);
                                    let tex = app.images.get_or_load(&src);

                                    let resp = egui::Frame::new()
                                        .fill(Color32::from_rgb(0x1f, 0x26, 0x31))
                                        .stroke(Stroke::new(1.0, Color32::from_rgb(0x2f, 0x39, 0x47)))
                                        .corner_radius(CornerRadius::same(2))
                                        .inner_margin(Margin::same(0))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.set_width(card_w);
                                                ui.spacing_mut().item_spacing.y = 0.0;
                                                let (img_r, _) = ui.allocate_exact_size(
                                                    Vec2::new(card_w, card_w * 0.44),
                                                    Sense::hover(),
                                                );
                                                paint_cover_image(ui, img_r, tex, &item.app_name, 0);
                                                egui::Frame::new()
                                                    .inner_margin(Margin::symmetric(9, 7))
                                                    .show(ui, |ui| {
                                                        ui.set_width(card_w - 18.0);
                                                        ui.spacing_mut().item_spacing.y = 2.0;
                                                        ui.label(
                                                            RichText::new(item.app_name.to_uppercase())
                                                                .size(9.5)
                                                                .strong()
                                                                .color(theme::ACCENT_BLUE_SOFT),
                                                        );
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new(&item.title)
                                                                    .size(11.5)
                                                                    .strong()
                                                                    .color(theme::TEXT_PRIMARY),
                                                            )
                                                            .truncate(),
                                                        );
                                                        ui.label(
                                                            RichText::new(format_unix_date(Some(item.date)))
                                                                .size(10.0)
                                                                .color(theme::TEXT_MUTED),
                                                        );
                                                    });
                                            });
                                        })
                                        .response
                                        .interact(Sense::click());
                                    if resp.hovered() {
                                        ui.painter().rect_stroke(
                                            resp.rect,
                                            CornerRadius::same(2),
                                            Stroke::new(1.5, theme::ACCENT_BLUE),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    if resp.clicked() && !item.url.is_empty() {
                                        let _ = open::that(&item.url);
                                    }
                                }
                            });
                        });
                }

                ui.add_space(20.0);

                // SECTION 2: RECENT GAMES (Steam's iconic wide landscape first tile + vertical capsules!)
                if !appids.is_empty() {
                    let mut recent_ids = appids.clone();
                    recent_ids.sort_by(|a, b| {
                        let ga = app.games.iter().find(|g| g.appid == *a);
                        let gb = app.games.iter().find(|g| g.appid == *b);
                        let la = ga.and_then(|g| g.last_played).unwrap_or(0);
                        let lb = gb.and_then(|g| g.last_played).unwrap_or(0);
                        lb.cmp(&la)
                    });

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("RECENT GAMES")
                                .size(12.0)
                                .strong()
                                .color(theme::TEXT_SECONDARY),
                        );
                        ui.label(RichText::new("  ·").color(theme::TEXT_MUTED));
                        ui.label(
                            RichText::new("Latest Activity")
                                .size(11.5)
                                .color(theme::TEXT_MUTED),
                        );
                    });
                    ui.add_space(8.0);

                    let shelf_h = 222.0;
                    let mut clicked_id = None;
                    let mut quick_play = None;

                    egui::ScrollArea::horizontal()
                        .id_salt("recent_games_shelf")
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                for (idx, &appid) in recent_ids.iter().take(6).enumerate() {
                                    let Some(game) = app.games.iter().find(|g| g.appid == appid).cloned()
                                    else {
                                        continue;
                                    };
                                    let (w, src) = if idx == 0 {
                                        (shelf_h * 1.92, game.header_source())
                                    } else {
                                        (shelf_h * (2.0 / 3.0), game.capsule_source())
                                    };
                                    let tex = app.images.get_or_load(&src);
                                    draw_steam_capsule(
                                        ui,
                                        Vec2::new(w, shelf_h),
                                        tex,
                                        &game,
                                        &mut clicked_id,
                                        &mut quick_play,
                                    );
                                }
                            });
                        });

                    if let Some(id) = quick_play {
                        app.launch_game_by_id(id);
                    } else if let Some(id) = clicked_id {
                        app.select_library_game(id);
                    }
                    ui.add_space(22.0);
                }

                // SECTION 3: ALL GAMES shelf with SORT BY dropdown
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("ALL GAMES  ({})", appids.len()))
                            .size(12.0)
                            .strong()
                            .color(theme::TEXT_SECONDARY),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("home_shelf_sort")
                            .width(126.0)
                            .selected_text(match app.library_sort {
                                LibrarySort::RecentlyPlayed => "Recent",
                                LibrarySort::Name => "Alphabetical",
                                LibrarySort::SizeOnDisk => "Size on Disk",
                                LibrarySort::LastUpdated => "Last Updated",
                                LibrarySort::Playtime => "Play Time",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut app.library_sort, LibrarySort::RecentlyPlayed, "Recent");
                                ui.selectable_value(&mut app.library_sort, LibrarySort::Name, "Alphabetical");
                                ui.selectable_value(&mut app.library_sort, LibrarySort::SizeOnDisk, "Size on Disk");
                                ui.selectable_value(&mut app.library_sort, LibrarySort::LastUpdated, "Last Updated");
                                ui.selectable_value(&mut app.library_sort, LibrarySort::Playtime, "Play Time");
                            });
                        ui.label(RichText::new("SORT BY").size(10.5).color(theme::TEXT_MUTED));
                    });
                });
                ui.add_space(8.0);

                if appids.is_empty() {
                    theme::card_frame().show(ui, |ui| {
                        ui.label(RichText::new("No games match this filter.").color(theme::TEXT_SECONDARY));
                    });
                    return;
                }

                let avail_w = ui.available_width().max(260.0);
                let gap = 14.0;
                let cols = ((avail_w + gap) / (156.0 + gap)).floor().max(1.0) as usize;
                let card_w = ((avail_w - gap * (cols.saturating_sub(1) as f32)) / cols as f32)
                    .clamp(132.0, 196.0);
                let card_h = card_w * 1.5;

                let mut clicked_id = None;
                let mut quick_play = None;

                for row in appids.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for &appid in row {
                            let Some(game) = app.games.iter().find(|g| g.appid == appid).cloned()
                            else {
                                continue;
                            };
                            let tex = app.images.get_or_load(&game.capsule_source());
                            draw_steam_capsule(
                                ui,
                                Vec2::new(card_w, card_h),
                                tex,
                                &game,
                                &mut clicked_id,
                                &mut quick_play,
                            );
                        }
                    });
                    ui.add_space(gap);
                }

                if let Some(id) = quick_play {
                    app.launch_game_by_id(id);
                } else if let Some(id) = clicked_id {
                    app.select_library_game(id);
                }
            });
        });
}

/// Pure, unobstructed Steam capsule artwork with hover sheen + subtle hover PLAY/title overlay.
fn draw_steam_capsule(
    ui: &mut egui::Ui,
    size: Vec2,
    tex: Option<&egui::TextureHandle>,
    game: &GameEntry,
    clicked_id: &mut Option<u32>,
    quick_play: &mut Option<u32>,
) {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    // Soft drop shadow like Steam shelves
    ui.painter().rect_filled(
        rect.translate(egui::vec2(0.0, 3.0)),
        CornerRadius::same(2),
        Color32::from_black_alpha(95),
    );
    paint_cover_image(ui, rect, tex, &game.name, 0);

    // Subtle top-edge specular border
    ui.painter().rect_stroke(
        rect,
        CornerRadius::ZERO,
        Stroke::new(
            if resp.hovered() { 1.5 } else { 0.8 },
            if resp.hovered() {
                Color32::from_white_alpha(130)
            } else {
                Color32::from_white_alpha(28)
            },
        ),
        egui::StrokeKind::Inside,
    );

    // Update badge only when an update is actually required
    if game.needs_update() {
        let b = Rect::from_min_size(rect.min + egui::vec2(6.0, 6.0), Vec2::new(56.0, 16.0));
        ui.painter().rect_filled(b, 2.0, theme::ACCENT_BLUE);
        ui.painter().text(
            b.center(),
            egui::Align2::CENTER_CENTER,
            "UPDATE",
            egui::FontId::proportional(9.5),
            Color32::WHITE,
        );
    }

    if resp.hovered() {
        ui.painter().rect_filled(
            rect,
            0.0,
            Color32::from_rgba_unmultiplied(0x10, 0x18, 0x22, 130),
        );
        if game.installed {
            let play_btn = Rect::from_center_size(rect.center(), Vec2::new(48.0, 48.0));
            let play_resp = ui.interact(
                play_btn,
                ui.scope_id().with(("cap_play", game.appid)),
                Sense::click(),
            );
            ui.painter().circle_filled(
                play_btn.center(),
                22.0,
                if play_resp.hovered() {
                    theme::PLAY_GREEN_HOVER_TOP
                } else {
                    Color32::from_black_alpha(175)
                },
            );
            ui.painter().circle_stroke(
                play_btn.center(),
                22.0,
                Stroke::new(1.5, Color32::from_white_alpha(180)),
            );
            icons::draw_play_triangle(
                ui.painter(),
                play_btn.center() + egui::vec2(2.0, 0.0),
                8.5,
                Color32::WHITE,
            );
            if play_resp.clicked() {
                *quick_play = Some(game.appid);
            }
        }
        ui.painter().text(
            pos2(rect.center().x, rect.bottom() - 24.0),
            egui::Align2::CENTER_CENTER,
            truncate(&game.name, 20),
            egui::FontId::proportional(11.5),
            Color32::WHITE,
        );
        ui.painter().text(
            pos2(rect.center().x, rect.bottom() - 10.0),
            egui::Align2::CENTER_CENTER,
            if game.installed {
                format_bytes(game.size_on_disk)
            } else {
                "Not Installed".to_string()
            },
            egui::FontId::proportional(10.0),
            theme::TEXT_SECONDARY,
        );
    }

    if resp.clicked() && quick_play.is_none() {
        *clicked_id = Some(game.appid);
    }
    resp.on_hover_text(format!(
        "{} ({})",
        game.name,
        format_bytes(game.size_on_disk)
    ));
}

/// 1:1 Official Steam Game Detail View:
/// Hero banner + logo -> semi-transparent Play Bar -> Sub-nav links -> 2-column Activity & Info Rail
fn draw_game_detail(app: &mut OxideSteamApp, ui: &mut egui::Ui, appid: u32) {
    let Some(game) = app.games.iter().find(|g| g.appid == appid).cloned() else {
        if app.games.is_empty() {
            egui::Frame::new()
                .inner_margin(Margin::same(32))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("Loading library…")
                            .size(14.0)
                            .color(theme::TEXT_MUTED),
                    );
                });
        } else {
            app.library_view_mode = LibraryViewMode::Grid;
        }
        return;
    };
    let hero_src = game.hero_source();
    let header_src = game.header_source();
    let logo_src = game.logo_source();
    let is_fav = app.is_favorite(appid);

    egui::ScrollArea::vertical()
        .id_salt(("game_detail_scroll", appid))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // 1. Full-bleed Hero Banner
            let banner_w = ui.available_width();
            let banner_h = 300.0;
            let (hero_rect, _) =
                ui.allocate_exact_size(Vec2::new(banner_w, banner_h), Sense::hover());
            let hero_tex = app.images.get_or_load_fallback(&hero_src, &header_src);
            paint_cover_image(ui, hero_rect, hero_tex, "", 0);
            theme::paint_hero_vignette(ui.painter(), hero_rect, theme::BG_DEEP);

            // Floating official logo.png bottom-left
            let logo_tex = logo_src.as_deref().and_then(|s| app.images.get_or_load(s));
            if let Some(lt) = logo_tex {
                let [lw, lh] = lt.resolution();
                let aspect = lw as f32 / (lh.max(1) as f32);
                let mut draw_h = 104.0_f32;
                let mut draw_w = draw_h * aspect;
                if draw_w > 390.0 {
                    draw_w = 390.0;
                    draw_h = draw_w / aspect;
                }
                let logo_rect = Rect::from_min_size(
                    pos2(hero_rect.left() + 30.0, hero_rect.bottom() - draw_h - 24.0),
                    Vec2::new(draw_w, draw_h),
                );
                ui.painter().image(
                    lt.id(),
                    logo_rect,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                ui.painter().text(
                    pos2(hero_rect.left() + 30.0, hero_rect.bottom() - 42.0),
                    egui::Align2::LEFT_CENTER,
                    &game.name,
                    egui::FontId::proportional(36.0),
                    Color32::WHITE,
                );
            }

            // 2. Signature Steam Play Bar
            egui::Frame::new()
                .fill(theme::BG_PLAYBAR)
                .stroke(Stroke::new(1.0, Color32::from_white_alpha(16)))
                .inner_margin(Margin::symmetric(28, 12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 20.0;

                        if game.installed {
                            let is_upd = game.needs_update();
                            let label = if is_upd { "UPDATE" } else { "PLAY" };
                            if theme::steam_play_button(ui, label, is_upd, Vec2::new(166.0, 44.0))
                                .clicked()
                            {
                                app.launch_game_by_id(game.appid);
                            }
                        } else if theme::steam_play_button(
                            ui,
                            "INSTALL",
                            true,
                            Vec2::new(166.0, 44.0),
                        )
                        .clicked()
                        {
                            app.open_depot_inspector(game.appid);
                        }

                        // Cloud status with icon
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let (cr, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                            icons::draw_cloud_check(
                                ui.painter(),
                                cr.center(),
                                10.0,
                                if game.installed {
                                    theme::TEXT_SECONDARY
                                } else {
                                    theme::TEXT_MUTED
                                },
                            );
                            stat_col(
                                ui,
                                "CLOUD STATUS",
                                if game.installed {
                                    "Up to date"
                                } else {
                                    "Not installed"
                                },
                            );
                        });

                        stat_col(ui, "LAST PLAYED", &format_unix_date(game.last_played));
                        stat_col(
                            ui,
                            "PLAY TIME",
                            &if game.playtime_forever_mins > 0 {
                                format_playtime(game.playtime_forever_mins)
                            } else {
                                "—".to_string()
                            },
                        );
                        if game.installed {
                            stat_col(ui, "DISK USAGE", &format_bytes(game.size_on_disk));
                        }

                        // Far-right 3 Steam icon buttons: Gear (Manage), Info (i), Star (Favorite)
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;

                            // Star (Favorite)
                            let (sr, sresp) =
                                ui.allocate_exact_size(Vec2::new(34.0, 32.0), Sense::click());
                            ui.painter().rect_filled(
                                sr,
                                CornerRadius::same(2),
                                if sresp.hovered() {
                                    Color32::from_rgb(0x3b, 0x45, 0x54)
                                } else {
                                    Color32::from_rgb(0x2a, 0x32, 0x3e)
                                },
                            );
                            icons::draw_star(
                                ui.painter(),
                                sr.center(),
                                7.2,
                                is_fav,
                                if is_fav {
                                    Color32::from_rgb(0xf5, 0xc5, 0x42)
                                } else {
                                    theme::TEXT_SECONDARY
                                },
                            );
                            if sresp
                                .on_hover_text(if is_fav {
                                    "Unfavorite"
                                } else {
                                    "Add to Favorites"
                                })
                                .clicked()
                            {
                                app.toggle_favorite(game.appid);
                            }

                            // Info (i)
                            let (ir, iresp) =
                                ui.allocate_exact_size(Vec2::new(34.0, 32.0), Sense::click());
                            ui.painter().rect_filled(
                                ir,
                                CornerRadius::same(2),
                                if app.show_game_specs_popup || iresp.hovered() {
                                    Color32::from_rgb(0x3b, 0x45, 0x54)
                                } else {
                                    Color32::from_rgb(0x2a, 0x32, 0x3e)
                                },
                            );
                            icons::draw_info_circle(
                                ui.painter(),
                                ir.center(),
                                7.0,
                                theme::TEXT_SECONDARY,
                            );
                            if iresp.on_hover_text("Toggle Build & Depot Specs").clicked() {
                                app.show_game_specs_popup = !app.show_game_specs_popup;
                            }

                            // Gear (Manage dropdown)
                            let gear_resp = ui.menu_button(
                                RichText::new("Manage")
                                    .size(11.5)
                                    .color(theme::TEXT_SECONDARY),
                                |ui| {
                                    if ui.button("Inspect Steam CM Depots").clicked() {
                                        app.inspect_depots_for_game(game.appid);
                                        ui.close();
                                    }
                                    if let Some(p) = game.full_install_path()
                                        && ui.button("Browse Local Files").clicked()
                                    {
                                        let _ = open::that(p);
                                        ui.close();
                                    }
                                    if let Some(cp) = &game.compat_path
                                        && ui.button("Open Proton Prefix").clicked()
                                    {
                                        let _ = open::that(cp);
                                        ui.close();
                                    }
                                    if game.installed {
                                        ui.separator();
                                        if ui.button("Verify Integrity of Game Files").clicked() {
                                            let uri = format!("steam://validate/{}", game.appid);
                                            let _ = local_steam::spawn_steam_uri(
                                                &uri,
                                                app.local_info.steam_binary.as_deref(),
                                            );
                                            app.push_toast(
                                                format!("Requested verify for {}", game.name),
                                                false,
                                            );
                                            ui.close();
                                        }
                                        if ui.button("Uninstall…").clicked() {
                                            let uri = format!("steam://uninstall/{}", game.appid);
                                            let _ = local_steam::spawn_steam_uri(
                                                &uri,
                                                app.local_info.steam_binary.as_deref(),
                                            );
                                            ui.close();
                                        }
                                    }
                                },
                            );
                            let _ = gear_resp;
                        });
                    });
                });

            // 3. Steam Sub-Nav Text Links Strip
            egui::Frame::new()
                .fill(Color32::from_rgb(0x18, 0x20, 0x2a))
                .stroke(Stroke::new(1.0, Color32::from_rgb(0x23, 0x2d, 0x3b)))
                .inner_margin(Margin::symmetric(28, 7))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 20.0;
                        for (label, action) in [
                            ("Store Page", 0u8),
                            ("Community Hub", 1),
                            ("Depots & Manifests", 2),
                            ("Open in Browser", 3),
                        ] {
                            let r = ui.add(
                                egui::Label::new(
                                    RichText::new(label).size(12.0).color(theme::TEXT_SECONDARY),
                                )
                                .sense(Sense::click()),
                            );
                            if r.hovered() {
                                ui.painter().rect_filled(
                                    Rect::from_min_max(
                                        pos2(r.rect.left(), r.rect.bottom() + 1.0),
                                        pos2(r.rect.right(), r.rect.bottom() + 2.0),
                                    ),
                                    0.0,
                                    Color32::WHITE,
                                );
                            }
                            if r.clicked() {
                                match action {
                                    0 => app.open_store_details(game.appid),
                                    1 => {
                                        app.news_filter_appid = Some(game.appid);
                                        app.switch_tab(crate::models::NavTab::News);
                                    }
                                    2 => app.open_depot_inspector(game.appid),
                                    _ => {
                                        let _ = open::that(format!(
                                            "https://store.steampowered.com/app/{}/",
                                            game.appid
                                        ));
                                    }
                                }
                            }
                        }
                    });
                });

            // 4. Authentic 2-Column Steam Game Body (Left 64% Activity Feed, Right 36% Info Rail)
            egui::Frame::new()
                .inner_margin(Margin::symmetric(28, 18))
                .show(ui, |ui| {
                    let avail = ui.available_width().max(520.0);
                    let gap = 22.0;
                    let left_w = ((avail - gap) * 0.64).max(320.0);
                    let right_w = (avail - gap - left_w).max(200.0);

                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;

                        // LEFT COLUMN: Activity Feed
                        ui.vertical(|ui| {
                            ui.set_width(left_w);

                            // Recessed note/status box (just like Steam's "Say something about this game...")
                            egui::Frame::new()
                                .fill(Color32::from_rgb(0x16, 0x1e, 0x28))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(0x2a, 0x34, 0x42)))
                                .corner_radius(CornerRadius::same(2))
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let resp = ui.add_sized(
                                            [ui.available_width() - 62.0, 26.0],
                                            egui::TextEdit::singleline(&mut app.activity_draft)
                                                .hint_text(
                                                    "Say something about this game to your notes…",
                                                ),
                                        );
                                        let enter = resp.lost_focus()
                                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                        if (enter || theme::secondary_button(ui, "Post").clicked())
                                            && !app.activity_draft.trim().is_empty()
                                        {
                                            let note = std::mem::take(&mut app.activity_draft);
                                            app.local_activity_notes
                                                .entry(game.appid)
                                                .or_default()
                                                .insert(0, (chrono::Utc::now().timestamp(), note));
                                        }
                                    });
                                });

                            ui.add_space(12.0);
                            ui.label(
                                RichText::new("ACTIVITY")
                                    .size(11.5)
                                    .strong()
                                    .color(theme::TEXT_MUTED),
                            );
                            ui.add_space(6.0);

                            // Local user notes
                            if let Some(notes) = app.local_activity_notes.get(&game.appid) {
                                for (ts, note) in notes {
                                    egui::Frame::new()
                                        .fill(theme::BG_CARD)
                                        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                        .corner_radius(CornerRadius::same(2))
                                        .inner_margin(Margin::same(12))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "YOUR NOTE · {}",
                                                    format_unix_date(Some(*ts))
                                                ))
                                                .size(10.0)
                                                .color(theme::ACCENT_BLUE_SOFT),
                                            );
                                            ui.add_space(3.0);
                                            ui.label(
                                                RichText::new(note)
                                                    .size(12.5)
                                                    .color(theme::TEXT_PRIMARY),
                                            );
                                        });
                                    ui.add_space(8.0);
                                }
                            }

                            // News & Events cards
                            match app.app_news.get(&game.appid) {
                                Some(items) if !items.is_empty() => {
                                    for item in items.iter().take(6) {
                                        egui::Frame::new()
                                            .fill(theme::BG_CARD)
                                            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                            .corner_radius(CornerRadius::same(2))
                                            .inner_margin(Margin::same(14))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}  ·  {}",
                                                        if item.feedlabel.is_empty() {
                                                            "NEWS"
                                                        } else {
                                                            &item.feedlabel
                                                        },
                                                        format_unix_date(Some(item.date))
                                                    ))
                                                    .size(10.5)
                                                    .strong()
                                                    .color(theme::ACCENT_BLUE_SOFT),
                                                );
                                                ui.add_space(4.0);
                                                ui.label(
                                                    RichText::new(&item.title)
                                                        .size(15.0)
                                                        .strong()
                                                        .color(Color32::WHITE),
                                                );
                                                if !item.contents.is_empty() {
                                                    ui.add_space(5.0);
                                                    ui.label(
                                                        RichText::new(&item.contents)
                                                            .size(12.0)
                                                            .color(theme::TEXT_SECONDARY),
                                                    );
                                                }
                                                if !item.url.is_empty() {
                                                    ui.add_space(6.0);
                                                    if ui.link("View full announcement").clicked() {
                                                        let _ = open::that(&item.url);
                                                    }
                                                }
                                            });
                                        ui.add_space(10.0);
                                    }
                                }
                                Some(_) => {
                                    ui.label(
                                        RichText::new("No recent activity found for this title.")
                                            .color(theme::TEXT_MUTED),
                                    );
                                }
                                None => {
                                    ui.label(
                                        RichText::new("Loading activity feed from Steam…")
                                            .color(theme::TEXT_MUTED),
                                    );
                                }
                            }
                        });

                        // RIGHT COLUMN: Steam Side Info Rail
                        ui.vertical(|ui| {
                            ui.set_width(right_w);

                            // Live Stats & Reviews Card (from StoreWebApi)
                            if let Some(details) = app.store_details.get(&game.appid).cloned() {
                                rail_card(ui, "COMMUNITY & REVIEWS", |ui| {
                                    if let Some(players) = details.current_players {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} in-game right now",
                                                format_commas(players)
                                            ))
                                            .size(12.5)
                                            .strong()
                                            .color(theme::INGAME_GREEN),
                                        );
                                    }
                                    if let Some(rev) = &details.review_summary {
                                        let total = details.total_positive + details.total_negative;
                                        let pct = (details.total_positive * 100)
                                            .checked_div(total)
                                            .unwrap_or(0);
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(format!("{rev} ({pct}%)"))
                                                .size(12.0)
                                                .color(theme::ACCENT_BLUE_SOFT),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{} user reviews",
                                                format_commas(total)
                                            ))
                                            .size(10.5)
                                            .color(theme::TEXT_MUTED),
                                        );
                                    }
                                    if let Some(mc) = details.metacritic_score {
                                        ui.add_space(4.0);
                                        theme::status_badge(
                                            ui,
                                            &format!("Metacritic {mc}"),
                                            theme::WARN_AMBER,
                                        );
                                    }
                                    if !details.genres.is_empty() {
                                        ui.add_space(6.0);
                                        ui.horizontal_wrapped(|ui| {
                                            for g in details.genres.iter().take(4) {
                                                theme::status_badge(ui, g, theme::TEXT_SECONDARY);
                                            }
                                        });
                                    }
                                });
                                ui.add_space(12.0);

                                if !details.screenshots.is_empty() {
                                    rail_card(ui, "SCREENSHOTS", |ui| {
                                        let cols = 2;
                                        let gap = 6.0;
                                        let sw = (ui.available_width() - gap) / cols as f32;
                                        for chunk in details
                                            .screenshots
                                            .iter()
                                            .take(4)
                                            .collect::<Vec<_>>()
                                            .chunks(cols)
                                        {
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = gap;
                                                for shot in chunk {
                                                    let tex =
                                                        app.images.get_or_load(&shot.thumbnail_url);
                                                    let (r, resp) = ui.allocate_exact_size(
                                                        Vec2::new(sw, sw * 0.56),
                                                        Sense::click(),
                                                    );
                                                    paint_cover_image(ui, r, tex, "", 0);
                                                    if resp.clicked() {
                                                        let _ = open::that(&shot.full_url);
                                                    }
                                                }
                                            });
                                        }
                                    });
                                    ui.add_space(12.0);
                                }
                            }

                            // Friends playing this game
                            let playing: Vec<_> = app
                                .friends
                                .iter()
                                .filter(|f| f.game_id == game.appid)
                                .cloned()
                                .collect();
                            rail_card(ui, "FRIENDS WHO PLAY", |ui| {
                                if !playing.is_empty() {
                                    for f in &playing {
                                        ui.label(
                                            RichText::new(&f.persona_name)
                                                .size(12.0)
                                                .color(theme::INGAME_GREEN),
                                        );
                                    }
                                } else if app.cm_state.is_signed_in() {
                                    ui.label(
                                        RichText::new("No friends currently in-game.")
                                            .size(11.5)
                                            .color(theme::TEXT_MUTED),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new("Sign in to see which friends are playing.")
                                            .size(11.5)
                                            .color(theme::TEXT_MUTED),
                                    );
                                    ui.add_space(4.0);
                                    if theme::secondary_button(ui, "Sign In").clicked() {
                                        app.show_login_modal = true;
                                    }
                                }
                            });
                            ui.add_space(12.0);

                            // Installed Depots & Build Info
                            rail_card(ui, "BUILD & DEPOTS", |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "App ID: {}  ·  Build: {}",
                                        game.appid,
                                        game.build_id
                                            .map(|b| b.to_string())
                                            .unwrap_or_else(|| "—".to_string())
                                    ))
                                    .monospace()
                                    .size(11.0)
                                    .color(theme::TEXT_SECONDARY),
                                );
                                if let Some(compat) = &game.compat_tool_hint {
                                    ui.label(
                                        RichText::new(compat)
                                            .size(11.5)
                                            .color(theme::ACCENT_BLUE_SOFT),
                                    );
                                } else if game.installed {
                                    ui.label(
                                        RichText::new("Native Linux Build")
                                            .size(11.5)
                                            .color(theme::INGAME_GREEN),
                                    );
                                }
                                if !game.installed_depots.is_empty() {
                                    ui.add_space(4.0);
                                    for d in &game.installed_depots {
                                        let label = if app.show_game_specs_popup {
                                            format!(
                                                "Depot {}  ·  Manifest {}  ({})",
                                                d.depot_id,
                                                d.manifest_id,
                                                format_bytes(d.size)
                                            )
                                        } else {
                                            format!(
                                                "Depot {}  ({})",
                                                d.depot_id,
                                                format_bytes(d.size)
                                            )
                                        };
                                        ui.label(
                                            RichText::new(label)
                                                .monospace()
                                                .size(10.5)
                                                .color(theme::TEXT_MUTED),
                                        );
                                    }
                                }
                                ui.add_space(6.0);
                                if theme::secondary_button(ui, "Check Live CM Depots").clicked() {
                                    app.inspect_depots_for_game(game.appid);
                                }
                                if let Some(insp) = app.inspected_depots.get(&game.appid) {
                                    ui.add_space(4.0);
                                    if let Some(latest) = insp.latest_public_build_id {
                                        let ok = game.build_id == Some(latest);
                                        theme::status_badge(
                                            ui,
                                            if ok {
                                                "Build Up To Date"
                                            } else {
                                                "Newer Build Available"
                                            },
                                            if ok {
                                                theme::INGAME_GREEN
                                            } else {
                                                theme::WARN_AMBER
                                            },
                                        );
                                    }
                                }
                            });
                        });
                    });
                });
        });
}

fn rail_card(ui: &mut egui::Ui, heading: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(theme::BG_DARK)
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x27, 0x31, 0x3f)))
        .corner_radius(CornerRadius::same(2))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(heading)
                    .size(10.5)
                    .strong()
                    .color(theme::TEXT_MUTED),
            );
            ui.add_space(6.0);
            body(ui);
        });
}

fn stat_col(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.label(
            RichText::new(label)
                .size(9.5)
                .strong()
                .color(theme::TEXT_MUTED),
        );
        ui.label(RichText::new(value).size(12.0).color(theme::TEXT_PRIMARY));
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

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
