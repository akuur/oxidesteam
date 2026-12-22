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
    let sidebar_frame = egui::Frame::new()
        .fill(theme::BG_DARK)
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x0b, 0x0f, 0x15)))
        .inner_margin(Margin::same(0));

    egui::Panel::left("steam_library_sidebar")
        .resizable(true)
        .default_size(264.0)
        .size_range(216.0..=360.0)
        .frame(sidebar_frame)
        .show(ui, |ui| {
            draw_sidebar(app, ui);
        });

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme::BG_ABYSS)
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
        .inner_margin(Margin::symmetric(10, 10))
        .show(ui, |ui| {
            // Row 1: HOME button + Collections icon
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let home_active = app.library_view_mode == LibraryViewMode::Grid;
                let home_w = ui.available_width() - 34.0;
                let (hr, hresp) = ui.allocate_exact_size(Vec2::new(home_w, 30.0), Sense::click());
                let fill = if home_active {
                    Color32::from_rgb(0x26, 0x35, 0x48)
                } else if hresp.hovered() {
                    Color32::from_rgb(0x20, 0x2b, 0x3a)
                } else {
                    Color32::from_rgb(0x18, 0x21, 0x2d)
                };
                ui.painter().rect_filled(hr, CornerRadius::same(5), fill);
                if home_active {
                    ui.painter().rect_stroke(
                        hr,
                        CornerRadius::same(5),
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0x38, 0xbd, 0xf8, 95)),
                        egui::StrokeKind::Inside,
                    );
                }
                ui.painter().text(
                    pos2(hr.left() + 12.0, hr.center().y),
                    egui::Align2::LEFT_CENTER,
                    "HOME",
                    theme::font_bold(11.5),
                    if home_active {
                        Color32::WHITE
                    } else {
                        theme::TEXT_PRIMARY
                    },
                );
                if hresp.clicked() {
                    app.go_library_home();
                }

                let (gr, gresp) = ui.allocate_exact_size(Vec2::new(28.0, 30.0), Sense::click());
                ui.painter().rect_filled(
                    gr,
                    CornerRadius::same(5),
                    if gresp.hovered() {
                        Color32::from_rgb(0x26, 0x33, 0x44)
                    } else {
                        Color32::from_rgb(0x18, 0x21, 0x2d)
                    },
                );
                icons::draw_home_grid(ui.painter(), gr.center(), 10.0, theme::TEXT_PRIMARY);
                if gresp.on_hover_text("View Library Home").clicked() {
                    app.go_library_home();
                }
            });

            ui.add_space(7.0);

            // Row 2: GAMES dropdown + Clock sort + Play-circle Ready filter
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let filter_w = (ui.available_width() - 58.0).max(100.0);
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

                let (cr, cresp) = ui.allocate_exact_size(Vec2::splat(25.0), Sense::click());
                let sort_recent = app.library_sort == LibrarySort::RecentlyPlayed;
                ui.painter().rect_filled(
                    cr,
                    CornerRadius::same(4),
                    if sort_recent {
                        Color32::from_rgb(0x1f, 0x3b, 0x57)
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
                        theme::ACCENT_CYAN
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

                let (pr, presp) = ui.allocate_exact_size(Vec2::splat(25.0), Sense::click());
                ui.painter().rect_filled(
                    pr,
                    CornerRadius::same(4),
                    if app.ready_only_filter {
                        Color32::from_rgb(0x1a, 0x4f, 0x7a)
                    } else if presp.hovered() {
                        theme::BG_ROW_HOVER
                    } else {
                        Color32::TRANSPARENT
                    },
                );
                ui.painter().circle_stroke(
                    pr.center(),
                    6.0,
                    Stroke::new(
                        1.2,
                        if app.ready_only_filter {
                            theme::ACCENT_CYAN
                        } else {
                            theme::TEXT_MUTED
                        },
                    ),
                );
                icons::draw_play_triangle(
                    ui.painter(),
                    pr.center() + egui::vec2(0.5, 0.0),
                    3.5,
                    if app.ready_only_filter {
                        theme::ACCENT_CYAN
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

            ui.add_space(7.0);

            // Row 3: Recessed dark search input
            egui::Frame::new()
                .fill(theme::BG_INPUT)
                .stroke(Stroke::new(1.0, Color32::from_rgb(0x21, 0x2c, 0x3b)))
                .corner_radius(CornerRadius::same(5))
                .inner_margin(Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (sr, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                        icons::draw_search(ui.painter(), sr.center(), 4.8, theme::TEXT_MUTED);
                        let s_edit = ui.add_sized(
                            [ui.available_width() - 42.0, 19.0],
                            egui::TextEdit::singleline(&mut app.library_search)
                                .frame(egui::Frame::NONE)
                                .hint_text("Search (/ or Ctrl+F)"),
                        );
                        if app.focus_library_search {
                            s_edit.request_focus();
                            app.focus_library_search = false;
                        }
                        if !app.library_search.is_empty()
                            && ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("x").size(10.5).color(theme::TEXT_MUTED),
                                    )
                                    .frame(false),
                                )
                                .on_hover_text("Clear search")
                                .clicked()
                        {
                            app.library_search.clear();
                        }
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

    // Compact Filter dropdown (replaces cluttered chip wall below search)
    let filter_label = if let Some(col) = &app.selected_collection_filter {
        format!("Collection: {col}")
    } else if app.smart_collection != crate::models::SmartCollection::None {
        app.smart_collection.label().to_string()
    } else {
        "All".to_string()
    };
    let has_filter = !app.library_search.trim().is_empty()
        || app.ready_only_filter
        || app.smart_collection != crate::models::SmartCollection::None
        || app.selected_collection_filter.is_some();

    egui::Frame::new()
        .inner_margin(Margin::symmetric(10, 0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Filter").size(10.5).color(theme::TEXT_MUTED));
                egui::ComboBox::from_id_salt("sidebar_smart_filter_cb")
                    .selected_text(RichText::new(&filter_label).size(10.5))
                    .width(120.0)
                    .show_ui(ui, |ui| {
                        for &sc in crate::models::SmartCollection::ALL {
                            if ui
                                .selectable_label(
                                    app.selected_collection_filter.is_none()
                                        && app.smart_collection == sc,
                                    sc.label(),
                                )
                                .clicked()
                            {
                                app.smart_collection = sc;
                                app.selected_collection_filter = None;
                            }
                        }
                        if !app.settings.collections.is_empty() {
                            ui.separator();
                            let cols = app.settings.collections.clone();
                            for col_name in cols {
                                if ui
                                    .selectable_label(
                                        app.selected_collection_filter.as_deref()
                                            == Some(col_name.as_str()),
                                        format!("Tag: {col_name}"),
                                    )
                                    .clicked()
                                {
                                    app.smart_collection = crate::models::SmartCollection::None;
                                    app.selected_collection_filter = Some(col_name);
                                }
                            }
                        }
                    });
                if has_filter
                    && ui
                        .small_button("Reset")
                        .on_hover_text("Clear search and filters")
                        .clicked()
                {
                    app.library_search.clear();
                    app.ready_only_filter = false;
                    app.smart_collection = crate::models::SmartCollection::None;
                    app.selected_collection_filter = None;
                }
            });
        });
    ui.add_space(4.0);

    // Reserve bottom 52px for sleek mini storage widget
    let tree_h = (ui.available_height() - 52.0).max(120.0);
    let (favs, installed, cloud, tools) = app.sidebar_groups();
    let mut clicked_id = None;
    let mut ctx_action: Option<(u32, &'static str)> = None;

    egui::ScrollArea::vertical()
        .id_salt("steam_sidebar_tree")
        .max_height(tree_h)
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

    // Sleek pinned storage bar footer inside sidebar
    let installed_games: Vec<_> = app
        .games
        .iter()
        .filter(|g| g.installed && !g.is_tool_or_runtime)
        .collect();
    let total_disk: u64 = installed_games.iter().map(|g| g.size_on_disk).sum();
    egui::Frame::new()
        .fill(Color32::from_rgb(0x0d, 0x12, 0x1a))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x1e, 0x28, 0x35)))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("LOCAL STORAGE")
                        .font(theme::font_bold(9.5))
                        .color(theme::TEXT_MUTED),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format_bytes(total_disk))
                            .font(theme::font_bold(10.5))
                            .color(theme::TEXT_SECONDARY),
                    );
                });
            });
            ui.add_space(5.0);
            let (bar_r, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 5.0), Sense::hover());
            ui.painter().rect_filled(
                bar_r,
                CornerRadius::same(3),
                Color32::from_rgb(0x1d, 0x26, 0x33),
            );
            if total_disk > 0 {
                let mut sorted = installed_games.clone();
                sorted.sort_by_key(|g| std::cmp::Reverse(g.size_on_disk));
                let colors = [
                    theme::ACCENT_CYAN,
                    theme::ACCENT_BLUE,
                    theme::INGAME_GREEN,
                    Color32::from_rgb(0x8b, 0x5c, 0xf6),
                    theme::WARN_AMBER,
                ];
                let mut x = bar_r.left();
                for (i, g) in sorted.iter().take(5).enumerate() {
                    let frac = (g.size_on_disk as f32 / total_disk as f32).clamp(0.02, 1.0);
                    let w = (bar_r.width() * frac - 1.5).max(3.0);
                    let seg = Rect::from_min_size(
                        pos2(x, bar_r.top()),
                        Vec2::new(w.min(bar_r.right() - x), 5.0),
                    );
                    if seg.width() > 1.0 {
                        ui.painter().rect_filled(
                            seg,
                            CornerRadius::same(2),
                            colors[i % colors.len()],
                        );
                    }
                    x += w + 1.5;
                    if x >= bar_r.right() {
                        break;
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
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, 0.0, Color32::from_rgb(0x1a, 0x23, 0x30));
    }
    let ch_c = pos2(rect.left() + 14.0, rect.center().y);
    if *open {
        icons::draw_chevron_down(ui.painter(), ch_c, 2.8, theme::TEXT_SECONDARY);
    } else {
        icons::draw_chevron_right(ui.painter(), ch_c, 2.8, theme::TEXT_SECONDARY);
    }
    ui.painter().text(
        pos2(rect.left() + 24.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        theme::font_bold(10.0),
        theme::TEXT_MUTED,
    );
    ui.painter().text(
        pos2(rect.right() - 12.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        count.to_string(),
        theme::font_medium(10.0),
        theme::TEXT_MUTED,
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

    let row_h = if app.settings.compact_library_rows {
        19.0
    } else {
        24.0
    };
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::click());
    if is_sel {
        theme::paint_h_gradient(
            ui.painter(),
            rect,
            Color32::from_rgba_unmultiplied(0x1a, 0x9f, 0xff, 58),
            Color32::from_rgba_unmultiplied(0x1a, 0x9f, 0xff, 12),
        );
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
            0.0,
            theme::ACCENT_CYAN,
        );
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, theme::BG_ROW_HOVER);
    }

    // Crisp rounded 16x16 game icon
    let icon_rect =
        Rect::from_center_size(pos2(rect.left() + 21.0, rect.center().y), Vec2::splat(16.0));
    let icon_src = game.icon_source();
    let tex = icon_src.as_deref().and_then(|s| app.images.get_or_load(s));
    if let Some(t) = tex {
        egui::Image::from_texture(egui::load::SizedTexture::from_handle(t))
            .corner_radius(CornerRadius::same(3))
            .tint(if game.installed {
                Color32::WHITE
            } else {
                Color32::from_white_alpha(115)
            })
            .paint_at(ui, icon_rect);
    } else {
        ui.painter()
            .rect_filled(icon_rect, 3.0, Color32::from_rgb(0x23, 0x2e, 0x3d));
    }

    let text_col = if is_sel {
        Color32::WHITE
    } else if game.needs_update() {
        theme::ACCENT_CYAN
    } else if game.installed {
        Color32::from_rgb(0xd4, 0xdc, 0xe6)
    } else {
        Color32::from_rgb(0x6e, 0x7b, 0x8b)
    };
    ui.painter().text(
        pos2(rect.left() + 35.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        truncate(&game.name, 26),
        if is_sel {
            theme::font_medium(12.0)
        } else {
            theme::font_regular(12.0)
        },
        text_col,
    );

    // Subtle right status dot (Update amber / Proton cyan) or hover quick-play button
    let mut quick_play = false;
    if game.installed && !game.is_tool_or_runtime && resp.hovered() {
        let play_r = Rect::from_center_size(
            pos2(rect.right() - 14.0, rect.center().y),
            Vec2::splat(18.0),
        );
        let play_resp = ui.interact(play_r, resp.id.with("quick_play"), Sense::click());
        ui.painter().rect_filled(
            play_r,
            CornerRadius::same(3),
            if play_resp.hovered() {
                theme::PLAY_GREEN_HOVER_TOP
            } else {
                theme::PLAY_GREEN
            },
        );
        ui.painter().text(
            play_r.center(),
            egui::Align2::CENTER_CENTER,
            ">",
            theme::font_bold(10.5),
            Color32::WHITE,
        );
        if play_resp
            .on_hover_text(format!("Play {}", game.name))
            .clicked()
        {
            quick_play = true;
        }
    } else if game.needs_update() {
        ui.painter().circle_filled(
            pos2(rect.right() - 12.0, rect.center().y),
            2.8,
            theme::WARN_AMBER,
        );
    } else if game.has_compatdata {
        ui.painter().circle_filled(
            pos2(rect.right() - 12.0, rect.center().y),
            2.4,
            Color32::from_rgba_unmultiplied(0x38, 0xbd, 0xf8, 165),
        );
    }

    let pdb_hint = app
        .protondb_cache
        .get(&appid)
        .and_then(|x| x.as_ref())
        .map(|p| format!(" · ProtonDB: {}", p.tier.to_uppercase()))
        .unwrap_or_default();
    let tip = format!(
        "{}\nAppID {appid} · {} · {}{pdb_hint}",
        game.name,
        if game.size_on_disk > 0 {
            format_bytes(game.size_on_disk)
        } else {
            "Not on disk".to_string()
        },
        format_playtime(game.playtime_forever_mins),
    );
    let resp = resp.on_hover_text(tip);

    if quick_play {
        *ctx_action = Some((appid, "play"));
    } else if resp.clicked() {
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

fn draw_home_shelves(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    let appids = app.filtered_library_appids();

    let bg_rect = ui.available_rect_before_wrap();
    theme::paint_ambient_backdrop(ui.painter(), bg_rect);

    egui::ScrollArea::vertical()
        .id_salt("steam_home_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(Margin::symmetric(26, 18))
                .show(ui, |ui| {
                    // Quick Overview Strip for instant discoverability
                    let installed_cnt = app
                        .games
                        .iter()
                        .filter(|g| g.installed && !g.is_tool_or_runtime)
                        .count();
                    let total_disk: u64 = app
                        .games
                        .iter()
                        .filter(|g| g.installed && !g.is_tool_or_runtime)
                        .map(|g| g.size_on_disk)
                        .sum();
                    let running_cnt = app.process_snapshots.iter().filter(|p| p.alive).count();
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(0x14, 0x1d, 0x2a, 210))
                        .stroke(Stroke::new(1.0, Color32::from_white_alpha(14)))
                        .corner_radius(CornerRadius::same(7))
                        .inner_margin(Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{installed_cnt} Installed  ·  {}  ·  {running_cnt} Running",
                                        format_bytes(total_disk),
                                    ))
                                    .font(theme::font_medium(11.5))
                                    .color(theme::TEXT_SECONDARY),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if theme::secondary_button(ui, "Ctrl+K Jump").clicked() {
                                        app.show_command_palette = true;
                                        app.palette_query.clear();
                                        app.palette_selected = 0;
                                    }
                                    if theme::secondary_button(ui, "Servers").clicked() {
                                        app.switch_tab(crate::models::NavTab::Servers);
                                    }
                                    if theme::secondary_button(ui, "Plugins").clicked() {
                                        app.switch_tab(crate::models::NavTab::Plugins);
                                    }
                                    if theme::secondary_button(
                                        ui,
                                        &format!("Wishlist ({})", app.settings.wishlist.len()),
                                    )
                                    .clicked()
                                    {
                                        app.store_show_wishlist = true;
                                        app.selected_store_appid = None;
                                        app.switch_tab(crate::models::NavTab::Store);
                                    }
                                });
                            });
                        });
                    ui.add_space(16.0);

                    // SECTION 1: WHAT'S NEW (4 distinct games, rounded glass cards with hover lift)
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("WHAT'S NEW")
                                .font(theme::font_bold(11.5))
                                .color(theme::TEXT_SECONDARY),
                        );
                        ui.label(
                            RichText::new("· Latest patches & announcements")
                                .font(theme::font_regular(11.0))
                                .color(theme::TEXT_MUTED),
                        );
                    });
                    ui.add_space(8.0);

                    if app.news_feed.is_empty() {
                        ui.label(
                            RichText::new("Loading latest game updates…")
                                .size(11.5)
                                .color(theme::TEXT_MUTED),
                        );
                    } else {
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
                        let gap = 14.0;
                        let card_w = ((avail - gap * 3.0) / 4.0).clamp(190.0, 290.0);
                        let img_h = card_w * 0.40;
                        let card_h = img_h + 58.0;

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

                                let (base_r, resp) =
                                    ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
                                let ht = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());
                                let draw_r = base_r.translate(egui::vec2(0.0, -2.5 * ht));
                                let cr = CornerRadius::same(6);

                                theme::paint_soft_shadow(ui.painter(), draw_r, cr, 14, 105, 4);
                                if ht > 0.05 {
                                    theme::paint_colored_glow(
                                        ui.painter(),
                                        draw_r,
                                        cr,
                                        theme::ACCENT_BLUE,
                                        12,
                                        (ht * 70.0) as u8,
                                        0,
                                    );
                                }
                                ui.painter().rect_filled(draw_r, cr, Color32::from_rgb(0x18, 0x22, 0x2f));

                                let img_r = Rect::from_min_size(draw_r.min, Vec2::new(card_w, img_h));
                                paint_cover_image(ui, img_r, tex, &item.app_name, 6);
                                // Subtle bottom image fade into card body
                                theme::paint_v_gradient(
                                    ui.painter(),
                                    Rect::from_min_max(
                                        pos2(img_r.left(), img_r.bottom() - 28.0),
                                        img_r.max,
                                    ),
                                    Color32::TRANSPARENT,
                                    Color32::from_rgb(0x18, 0x22, 0x2f),
                                );

                                // Game badge pill bottom-left of image
                                let pill_txt = item.app_name.to_uppercase();
                                let pg = ui.painter().layout_no_wrap(
                                    truncate(&pill_txt, 18),
                                    theme::font_bold(9.0),
                                    theme::ACCENT_CYAN,
                                );
                                let pill_r = Rect::from_min_size(
                                    pos2(img_r.left() + 8.0, img_r.bottom() - 18.0),
                                    pg.size() + egui::vec2(10.0, 4.0),
                                );
                                ui.painter().rect_filled(
                                    pill_r,
                                    CornerRadius::same(3),
                                    Color32::from_rgba_unmultiplied(0x0b, 0x11, 0x19, 210),
                                );
                                ui.painter().galley(pill_r.min + egui::vec2(5.0, 2.0), pg, theme::ACCENT_CYAN);

                                // Headline & Date
                                ui.painter().text(
                                    pos2(draw_r.left() + 10.0, img_r.bottom() + 17.0),
                                    egui::Align2::LEFT_CENTER,
                                    truncate(&item.title, 30),
                                    theme::font_bold(11.8),
                                    if ht > 0.2 { Color32::WHITE } else { theme::TEXT_PRIMARY },
                                );
                                ui.painter().text(
                                    pos2(draw_r.left() + 10.0, img_r.bottom() + 39.0),
                                    egui::Align2::LEFT_CENTER,
                                    format_unix_date(Some(item.date)),
                                    theme::font_regular(10.0),
                                    theme::TEXT_MUTED,
                                );
                                if ht > 0.2 {
                                    ui.painter().text(
                                        pos2(draw_r.right() - 10.0, img_r.bottom() + 39.0),
                                        egui::Align2::RIGHT_CENTER,
                                        "Read »",
                                        theme::font_medium(10.0),
                                        theme::ACCENT_CYAN,
                                    );
                                }

                                ui.painter().rect_stroke(
                                    draw_r,
                                    cr,
                                    Stroke::new(
                                        1.0,
                                        theme::lerp_color(
                                            Color32::from_white_alpha(18),
                                            theme::ACCENT_CYAN,
                                            ht,
                                        ),
                                    ),
                                    egui::StrokeKind::Inside,
                                );

                                if resp.clicked() && !item.url.is_empty() {
                                    let _ = open::that(&item.url);
                                }
                            }
                        });
                    }

                    ui.add_space(20.0);

                    // SECTION 2: RECENT GAMES shelf with right-edge atmospheric fade mask
                    if !appids.is_empty() {
                        let mut recent_ids = appids.clone();
                        recent_ids.sort_by_key(|id| {
                            let lp = app
                                .games
                                .iter()
                                .find(|g| g.appid == *id)
                                .and_then(|g| g.last_played)
                                .unwrap_or(0);
                            std::cmp::Reverse(lp)
                        });

                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("RECENT GAMES")
                                    .font(theme::font_bold(11.5))
                                    .color(theme::TEXT_SECONDARY),
                            );
                            ui.label(
                                RichText::new("· Jump back in")
                                    .font(theme::font_regular(11.0))
                                    .color(theme::TEXT_MUTED),
                            );
                        });
                        ui.add_space(8.0);

                        let shelf_h = 198.0;
                        let mut clicked_id = None;
                        let mut quick_play = None;

                        let shelf_outer = ui.available_rect_before_wrap();
                        egui::ScrollArea::horizontal()
                            .id_salt("recent_games_shelf")
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 13.0;
                                    for (idx, &appid) in recent_ids.iter().take(6).enumerate() {
                                        let Some(game) =
                                            app.games.iter().find(|g| g.appid == appid).cloned()
                                        else {
                                            continue;
                                        };
                                        let (w, src) = if idx == 0 {
                                            (shelf_h * 1.92, app.effective_header_source(&game))
                                        } else {
                                            (shelf_h * (2.0 / 3.0), app.effective_capsule_source(&game))
                                        };
                                        let tex = app.images.get_or_load(&src);
                                        draw_steam_capsule(
                                            ui,
                                            Vec2::new(w, shelf_h),
                                            tex,
                                            &game,
                                            idx == 0,
                                            &mut clicked_id,
                                            &mut quick_play,
                                        );
                                    }
                                });
                            });

                        // Smooth right-edge fade mask so peeking cards never look harshly sliced
                        let fade_r = Rect::from_min_size(
                            pos2(shelf_outer.right() - 62.0, shelf_outer.top()),
                            Vec2::new(62.0, shelf_h + 6.0),
                        );
                        theme::paint_h_gradient(
                            ui.painter(),
                            fade_r,
                            Color32::TRANSPARENT,
                            Color32::from_rgba_unmultiplied(0x0f, 0x16, 0x22, 235),
                        );

                        if let Some(id) = quick_play {
                            app.launch_game_by_id(id);
                        } else if let Some(id) = clicked_id {
                            app.select_library_game(id);
                        }
                        ui.add_space(20.0);
                    }

                    // SECTION 3: ALL GAMES capsule grid
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("ALL GAMES  ({})", appids.len()))
                                .font(theme::font_bold(11.5))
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
                                    ui.selectable_value(
                                        &mut app.library_sort,
                                        LibrarySort::RecentlyPlayed,
                                        "Recent",
                                    );
                                    ui.selectable_value(
                                        &mut app.library_sort,
                                        LibrarySort::Name,
                                        "Alphabetical",
                                    );
                                    ui.selectable_value(
                                        &mut app.library_sort,
                                        LibrarySort::SizeOnDisk,
                                        "Size on Disk",
                                    );
                                    ui.selectable_value(
                                        &mut app.library_sort,
                                        LibrarySort::LastUpdated,
                                        "Last Updated",
                                    );
                                    ui.selectable_value(
                                        &mut app.library_sort,
                                        LibrarySort::Playtime,
                                        "Play Time",
                                    );
                                });
                            ui.label(
                                RichText::new("SORT BY")
                                    .font(theme::font_bold(10.0))
                                    .color(theme::TEXT_MUTED),
                            );
                        });
                    });
                    ui.add_space(8.0);

                    if appids.is_empty() {
                        theme::card_frame().show(ui, |ui| {
                            ui.label(
                                RichText::new("No games match this filter.")
                                    .color(theme::TEXT_SECONDARY),
                            );
                        });
                        return;
                    }

                    let avail_w = ui.available_width().max(260.0);
                    let gap = 14.0;
                    let cols = ((avail_w + gap) / (152.0 + gap)).floor().max(1.0) as usize;
                    let card_w = ((avail_w - gap * (cols.saturating_sub(1) as f32)) / cols as f32)
                        .clamp(128.0, 188.0);
                    let card_h = card_w * 1.48;

                    let mut clicked_id = None;
                    let mut quick_play = None;

                    for row in appids.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for &appid in row {
                                let Some(game) =
                                    app.games.iter().find(|g| g.appid == appid).cloned()
                                else {
                                    continue;
                                };
                                let tex = app.images.get_or_load(&app.effective_capsule_source(&game));
                                draw_steam_capsule(
                                    ui,
                                    Vec2::new(card_w, card_h),
                                    tex,
                                    &game,
                                    false,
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

fn draw_steam_capsule(
    ui: &mut egui::Ui,
    size: Vec2,
    tex: Option<&egui::TextureHandle>,
    game: &GameEntry,
    is_lead_wide: bool,
    clicked_id: &mut Option<u32>,
    quick_play: &mut Option<u32>,
) {
    let (base_rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let ht = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());
    let rect = base_rect.translate(egui::vec2(0.0, -3.0 * ht));
    let cr = CornerRadius::same(6);

    theme::paint_soft_shadow(ui.painter(), rect, cr, 14, (115.0 + ht * 45.0) as u8, 4);
    if ht > 0.05 {
        theme::paint_colored_glow(
            ui.painter(),
            rect,
            cr,
            theme::ACCENT_BLUE,
            16,
            (ht * 95.0) as u8,
            0,
        );
    }

    paint_cover_image(ui, rect, tex, &game.name, 6);

    // Subtle lead card "RECENTLY PLAYED" corner tag
    if is_lead_wide && ht < 0.5 {
        let tag_r = Rect::from_min_size(rect.min + egui::vec2(10.0, 10.0), Vec2::new(108.0, 18.0));
        ui.painter().rect_filled(
            tag_r,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(0x0b, 0x11, 0x19, 200),
        );
        ui.painter().text(
            tag_r.center(),
            egui::Align2::CENTER_CENTER,
            "LAST PLAYED",
            theme::font_bold(9.0),
            theme::ACCENT_CYAN,
        );
    }

    if game.needs_update() {
        let b = Rect::from_min_size(rect.min + egui::vec2(8.0, 8.0), Vec2::new(58.0, 18.0));
        ui.painter().rect_filled(b, 4.0, theme::ACCENT_BLUE);
        ui.painter().text(
            b.center(),
            egui::Align2::CENTER_CENTER,
            "UPDATE",
            theme::font_bold(9.2),
            Color32::WHITE,
        );
    }

    if ht > 0.02 {
        ui.painter().rect_filled(
            rect,
            cr,
            Color32::from_rgba_unmultiplied(0x09, 0x0f, 0x18, (ht * 145.0) as u8),
        );
        if game.installed && ht > 0.15 {
            let play_btn = Rect::from_center_size(rect.center(), Vec2::new(50.0, 50.0));
            let play_resp = ui.interact(
                play_btn,
                ui.scope_id().with(("cap_play", game.appid)),
                Sense::click(),
            );
            let pht = ui
                .ctx()
                .animate_bool_responsive(play_resp.id, play_resp.hovered());
            theme::paint_colored_glow(
                ui.painter(),
                play_btn,
                CornerRadius::same(25),
                theme::PLAY_GREEN_TOP,
                14,
                (110.0 + pht * 80.0) as u8,
                0,
            );
            ui.painter().circle_filled(
                play_btn.center(),
                23.0,
                theme::lerp_color(
                    Color32::from_rgba_unmultiplied(0x4b, 0x8c, 0x14, 235),
                    theme::PLAY_GREEN_HOVER_TOP,
                    pht,
                ),
            );
            ui.painter().circle_stroke(
                play_btn.center(),
                23.0,
                Stroke::new(1.5, Color32::from_white_alpha(190)),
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
        let text_a = (ht * 255.0) as u8;
        ui.painter().text(
            pos2(rect.center().x, rect.bottom() - 26.0),
            egui::Align2::CENTER_CENTER,
            truncate(&game.name, 20),
            theme::font_bold(11.8),
            Color32::from_white_alpha(text_a),
        );
        ui.painter().text(
            pos2(rect.center().x, rect.bottom() - 11.0),
            egui::Align2::CENTER_CENTER,
            if game.installed {
                format_bytes(game.size_on_disk)
            } else {
                "Not Installed".to_string()
            },
            theme::font_regular(10.0),
            Color32::from_rgba_unmultiplied(0xaa, 0xb6, 0xc4, text_a),
        );
    }

    ui.painter().rect_stroke(
        rect,
        cr,
        Stroke::new(
            1.0 + ht * 0.6,
            theme::lerp_color(Color32::from_white_alpha(26), theme::ACCENT_CYAN, ht),
        ),
        egui::StrokeKind::Inside,
    );

    if resp.clicked() && quick_play.is_none() {
        *clicked_id = Some(game.appid);
    }
    resp.on_hover_text(format!(
        "{} ({})",
        game.name,
        format_bytes(game.size_on_disk)
    ));
}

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
    let hero_src = app.effective_hero_source(&game);
    let header_src = app.effective_header_source(&game);
    let logo_src = game.logo_source();
    let is_fav = app.is_favorite(appid);

    let bg_rect = ui.available_rect_before_wrap();
    theme::paint_ambient_backdrop(ui.painter(), bg_rect);

    egui::ScrollArea::vertical()
        .id_salt(("game_detail_scroll", appid))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // 1. Cinematic Hero Banner with radial left + bottom vignette
            let banner_w = ui.available_width();
            let banner_h = 310.0;
            let (hero_rect, _) =
                ui.allocate_exact_size(Vec2::new(banner_w, banner_h), Sense::hover());
            let hero_tex = app.images.get_or_load_fallback(&hero_src, &header_src);
            paint_cover_image(ui, hero_rect, hero_tex, "", 0);
            theme::paint_hero_vignette(
                ui.painter(),
                hero_rect,
                Color32::from_rgb(0x10, 0x17, 0x22),
            );

            let logo_tex = logo_src.as_deref().and_then(|s| app.images.get_or_load(s));
            if let Some(lt) = logo_tex {
                let [lw, lh] = lt.resolution();
                let aspect = lw as f32 / (lh.max(1) as f32);
                let mut draw_h = 108.0_f32;
                let mut draw_w = draw_h * aspect;
                if draw_w > 410.0 {
                    draw_w = 410.0;
                    draw_h = draw_w / aspect;
                }
                let logo_rect = Rect::from_min_size(
                    pos2(hero_rect.left() + 32.0, hero_rect.bottom() - draw_h - 26.0),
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
                    pos2(hero_rect.left() + 32.0, hero_rect.bottom() - 44.0),
                    egui::Align2::LEFT_CENTER,
                    &game.name,
                    theme::font_display(38.0),
                    Color32::WHITE,
                );
            }

            // 2. Frosted Glass Play Bar
            let bar_frame = egui::Frame::new()
                .fill(theme::BG_PLAYBAR)
                .stroke(Stroke::new(1.0, Color32::from_white_alpha(16)))
                .inner_margin(Margin::symmetric(30, 14));
            let bar_resp = bar_frame.show(ui, |ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), 46.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 22.0;

                        if game.installed {
                            let is_upd = game.needs_update();
                            let label = if is_upd { "UPDATE" } else { "PLAY" };
                            if theme::steam_play_button(ui, label, is_upd, Vec2::new(172.0, 46.0))
                                .clicked()
                            {
                                app.launch_game_by_id(game.appid);
                            }
                            let mode_lbl = if game.appid >= 0xF000_0000
                                || (app.settings.launch_mode
                                    == crate::models::LaunchMode::DirectWhenPossible
                                    && game.executable_hint.as_ref().is_some_and(|e| {
                                        e.extension().is_some_and(|x| x == "sh" || x == "x86_64")
                                    }))
                            {
                                "DIRECT"
                            } else {
                                "STEAM"
                            };
                            let m_col = if mode_lbl == "DIRECT" {
                                theme::INGAME_GREEN
                            } else {
                                theme::TEXT_SECONDARY
                            };
                            let (mr, _) =
                                ui.allocate_exact_size(Vec2::new(52.0, 22.0), Sense::hover());
                            ui.painter().rect_filled(
                                mr,
                                CornerRadius::same(4),
                                Color32::from_rgba_unmultiplied(m_col.r(), m_col.g(), m_col.b(), 26),
                            );
                            ui.painter().rect_stroke(
                                mr,
                                CornerRadius::same(4),
                                Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(
                                        m_col.r(),
                                        m_col.g(),
                                        m_col.b(),
                                        80,
                                    ),
                                ),
                                egui::StrokeKind::Inside,
                            );
                            ui.painter().text(
                                mr.center(),
                                egui::Align2::CENTER_CENTER,
                                mode_lbl,
                                theme::font_bold(9.5),
                                m_col,
                            );
                        } else if theme::steam_play_button(
                            ui,
                            "INSTALL",
                            true,
                            Vec2::new(172.0, 46.0),
                        )
                        .clicked()
                        {
                            app.open_depot_inspector(game.appid);
                        }

                        // Cloud icon + stat column placed directly in outer row so all 4 columns share exact baseline
                        let (cr, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                        icons::draw_cloud_check(
                            ui.painter(),
                            cr.center(),
                            9.5,
                            if game.installed {
                                theme::ACCENT_CYAN
                            } else {
                                theme::TEXT_MUTED
                            },
                        );
                        ui.add_space(-14.0);
                        stat_col(
                            ui,
                            "CLOUD STATUS",
                            if game.installed {
                                "Up to date"
                            } else {
                                "Not installed"
                            },
                        );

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

                        // Right action square buttons (Star, Info, Manage)
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;

                        let (sr, sresp) =
                            ui.allocate_exact_size(Vec2::new(36.0, 34.0), Sense::click());
                        ui.painter().rect_filled(
                            sr,
                            CornerRadius::same(5),
                            if sresp.hovered() {
                                Color32::from_rgb(0x32, 0x3e, 0x50)
                            } else {
                                Color32::from_rgb(0x21, 0x2b, 0x39)
                            },
                        );
                        ui.painter().rect_stroke(
                            sr,
                            CornerRadius::same(5),
                            Stroke::new(1.0, Color32::from_white_alpha(18)),
                            egui::StrokeKind::Inside,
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

                        let (ir, iresp) =
                            ui.allocate_exact_size(Vec2::new(36.0, 34.0), Sense::click());
                        ui.painter().rect_filled(
                            ir,
                            CornerRadius::same(5),
                            if app.show_game_specs_popup || iresp.hovered() {
                                Color32::from_rgb(0x32, 0x3e, 0x50)
                            } else {
                                Color32::from_rgb(0x21, 0x2b, 0x39)
                            },
                        );
                        ui.painter().rect_stroke(
                            ir,
                            CornerRadius::same(5),
                            Stroke::new(1.0, Color32::from_white_alpha(18)),
                            egui::StrokeKind::Inside,
                        );
                        icons::draw_info_circle(
                            ui.painter(),
                            ir.center(),
                            7.0,
                            if app.show_game_specs_popup {
                                theme::ACCENT_CYAN
                            } else {
                                theme::TEXT_SECONDARY
                            },
                        );
                        if iresp
                            .on_hover_text("Toggle Build & Depot Manifest IDs")
                            .clicked()
                        {
                            app.show_game_specs_popup = !app.show_game_specs_popup;
                        }

                        ui.menu_button(
                            RichText::new("Manage")
                                .font(theme::font_medium(11.5))
                                .color(theme::TEXT_PRIMARY),
                            |ui| {
                                if ui.button("Inspect Steam CM Depots").clicked() {
                                    app.inspect_depots_for_game(game.appid);
                                    ui.close();
                                }
                                if ui.button("Copy AppID").clicked() {
                                    ui.ctx().copy_text(game.appid.to_string());
                                    app.push_toast(format!("Copied AppID {}", game.appid), false);
                                    ui.close();
                                }
                                if let Some(p) = game.full_install_path() {
                                    if ui.button("Browse Local Files").clicked() {
                                        let _ = open::that(&p);
                                        ui.close();
                                    }
                                    if ui.button("Copy Install Path").clicked() {
                                        ui.ctx().copy_text(p.display().to_string());
                                        app.push_toast("Copied install path", false);
                                        ui.close();
                                    }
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
                                if game.appid >= 0xF000_0000 {
                                    ui.separator();
                                    if ui.button("Remove Shortcut").clicked() {
                                        app.remove_non_steam_shortcut(game.appid);
                                        app.go_library_home();
                                        ui.close();
                                    }
                                }
                            },
                        );
                        });
                    },
                );
            });
            theme::paint_specular_top(ui.painter(), bar_resp.response.rect, 0.0, 22);

            // 3. Clean Sub-Nav Strip
            egui::Frame::new()
                .fill(Color32::from_rgb(0x13, 0x1a, 0x24))
                .stroke(Stroke::new(1.0, Color32::from_rgb(0x1f, 0x29, 0x37)))
                .inner_margin(Margin::symmetric(30, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 22.0;
                        for (label, action) in [
                            ("Store Page", 0u8),
                            ("Community Hub", 1),
                            ("Depots & Manifests", 2),
                            ("Open in Browser", 3),
                        ] {
                            let r = ui.add(
                                egui::Label::new(
                                    RichText::new(label)
                                        .font(theme::font_medium(12.0))
                                        .color(theme::TEXT_SECONDARY),
                                )
                                .sense(Sense::click()),
                            );
                            if r.hovered() {
                                ui.painter().rect_filled(
                                    Rect::from_min_max(
                                        pos2(r.rect.left(), r.rect.bottom() + 2.0),
                                        pos2(r.rect.right(), r.rect.bottom() + 3.5),
                                    ),
                                    1.0,
                                    theme::ACCENT_CYAN,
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

                        if game.appid < 0xF000_0000 && app.is_builtin_plugin_enabled("quick-links")
                        {
                            for (lbl, url) in [
                                (
                                    "ProtonDB",
                                    format!("https://www.protondb.com/app/{}", game.appid),
                                ),
                                (
                                    "SteamDB",
                                    format!("https://steamdb.info/app/{}/", game.appid),
                                ),
                                (
                                    "PCGW",
                                    format!(
                                        "https://www.pcgamingwiki.com/api/appid.php?appid={}",
                                        game.appid
                                    ),
                                ),
                            ] {
                                let r = ui.add(
                                    egui::Label::new(
                                        RichText::new(lbl)
                                            .font(theme::font_medium(12.0))
                                            .color(theme::TEXT_STORE_LINK),
                                    )
                                    .sense(Sense::click()),
                                );
                                if r.clicked() {
                                    let _ = open::that(url);
                                }
                            }
                        }

                        // External plugin game actions
                        let ext_actions: Vec<(
                            crate::plugins::LoadedPlugin,
                            crate::plugins::PluginAction,
                        )> = app
                            .external_plugins
                            .iter()
                            .filter(|p| app.is_external_plugin_enabled(&p.manifest.id))
                            .flat_map(|p| {
                                p.manifest
                                    .game_actions
                                    .iter()
                                    .filter(|a| p.matches_game(a, game.appid))
                                    .map(|a| (p.clone(), a.clone()))
                            })
                            .collect();
                        for (plug, act) in ext_actions {
                            let r = ui.add(
                                egui::Label::new(
                                    RichText::new(&act.label)
                                        .font(theme::font_medium(12.0))
                                        .color(theme::WARN_AMBER),
                                )
                                .sense(Sense::click()),
                            );
                            if r.on_hover_text(format!("Plugin: {}", plug.manifest.name))
                                .clicked()
                            {
                                let trusted = app.is_plugin_exec_trusted(&plug.manifest.id);
                                match crate::plugins::execute_plugin_action(
                                    &plug,
                                    &act,
                                    &game,
                                    app.local_info.steam_root.as_deref(),
                                    trusted,
                                ) {
                                    Ok(msg) => app.push_toast(msg, false),
                                    Err(e) => app.push_toast(e, true),
                                }
                            }
                        }

                        // Live ProtonDB tier badge (right-aligned)
                        if game.appid < 0xF000_0000
                            && app.is_builtin_plugin_enabled("protondb")
                            && let Some(Some(pdb)) = app.protondb_cache.get(&game.appid)
                        {
                            let col = theme::protondb_color(&pdb.tier);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let label = format!("ProtonDB: {}", pdb.tier.to_uppercase());
                                theme::status_badge(ui, &label, col);
                            });
                        }
                    });
                });

            // 4. Elevated 2-Column Body
            egui::Frame::new()
                .inner_margin(Margin::symmetric(30, 20))
                .show(ui, |ui| {
                    let avail = ui.available_width().max(520.0);
                    let gap = 24.0;
                    let left_w = ((avail - gap) * 0.64).max(320.0);
                    let right_w = (avail - gap - left_w).max(200.0);

                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;

                        // LEFT COLUMN: Activity Feed
                        ui.vertical(|ui| {
                            ui.set_width(left_w);

                            egui::Frame::new()
                                .fill(Color32::from_rgb(0x13, 0x1a, 0x24))
                                .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let resp = ui.add_sized(
                                            [ui.available_width() - 64.0, 28.0],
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

                            ui.add_space(14.0);
                            ui.label(
                                RichText::new("ACTIVITY")
                                    .font(theme::font_bold(11.0))
                                    .color(theme::TEXT_MUTED),
                            );
                            ui.add_space(6.0);

                            if let Some(notes) = app.local_activity_notes.get(&game.appid) {
                                for (ts, note) in notes {
                                    let f = egui::Frame::new()
                                        .fill(theme::BG_CARD)
                                        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                        .corner_radius(CornerRadius::same(6))
                                        .inner_margin(Margin::same(14))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "YOUR NOTE · {}",
                                                    format_unix_date(Some(*ts))
                                                ))
                                                .font(theme::font_bold(10.0))
                                                .color(theme::ACCENT_CYAN),
                                            );
                                            ui.add_space(4.0);
                                            ui.label(
                                                RichText::new(note)
                                                    .size(12.5)
                                                    .color(theme::TEXT_PRIMARY),
                                            );
                                        });
                                    theme::paint_specular_top(
                                        ui.painter(),
                                        f.response.rect,
                                        6.0,
                                        14,
                                    );
                                    ui.add_space(10.0);
                                }
                            }

                            match app.app_news.get(&game.appid) {
                                Some(items) if !items.is_empty() => {
                                    for item in items.iter().take(6) {
                                        let f = egui::Frame::new()
                                            .fill(Color32::from_rgb(0x16, 0x1f, 0x2c))
                                            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                            .corner_radius(CornerRadius::same(6))
                                            .inner_margin(Margin::same(16))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    theme::status_badge(
                                                        ui,
                                                        if item.feedlabel.is_empty() {
                                                            "NEWS"
                                                        } else {
                                                            &item.feedlabel
                                                        },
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
                                                ui.add_space(6.0);
                                                ui.label(
                                                    RichText::new(&item.title)
                                                        .font(theme::font_bold(15.5))
                                                        .color(Color32::WHITE),
                                                );
                                                if !item.contents.is_empty() {
                                                    ui.add_space(6.0);
                                                    ui.label(
                                                        RichText::new(&item.contents)
                                                            .size(12.2)
                                                            .color(theme::TEXT_SECONDARY),
                                                    );
                                                }
                                                if !item.url.is_empty() {
                                                    ui.add_space(8.0);
                                                    if ui
                                                        .link(
                                                            RichText::new(
                                                                "Read full announcement »",
                                                            )
                                                            .font(theme::font_medium(11.5)),
                                                        )
                                                        .clicked()
                                                    {
                                                        let _ = open::that(&item.url);
                                                    }
                                                }
                                            });
                                        theme::paint_specular_top(
                                            ui.painter(),
                                            f.response.rect,
                                            6.0,
                                            16,
                                        );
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

                        // RIGHT COLUMN: Elevated Frosted Info Rail
                        ui.vertical(|ui| {
                            ui.set_width(right_w);

                            if let Some(details) = app.store_details.get(&game.appid).cloned() {
                                rail_card(ui, "COMMUNITY & REVIEWS", |ui| {
                                    if let Some(players) = details.current_players {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            let (dr, _) = ui.allocate_exact_size(
                                                Vec2::splat(10.0),
                                                Sense::hover(),
                                            );
                                            theme::paint_radial_glow(
                                                ui.painter(),
                                                dr.center(),
                                                7.5,
                                                Color32::from_rgba_unmultiplied(
                                                    0x90, 0xca, 0x3c, 130,
                                                ),
                                                Color32::TRANSPARENT,
                                            );
                                            ui.painter().circle_filled(
                                                dr.center(),
                                                3.2,
                                                theme::INGAME_GREEN,
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} in-game right now",
                                                    format_commas(players)
                                                ))
                                                .font(theme::font_bold(12.5))
                                                .color(theme::INGAME_GREEN),
                                            );
                                        });
                                    }
                                    if let Some(rev) = &details.review_summary {
                                        let total = details.total_positive + details.total_negative;
                                        let pct = (details.total_positive * 100)
                                            .checked_div(total)
                                            .unwrap_or(0);
                                        ui.add_space(6.0);
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(rev)
                                                    .font(theme::font_bold(12.5))
                                                    .color(theme::ACCENT_CYAN),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new(format!("{pct}%"))
                                                            .font(theme::font_bold(12.0))
                                                            .color(theme::TEXT_PRIMARY),
                                                    );
                                                },
                                            );
                                        });
                                        ui.add_space(3.0);
                                        // Crisp split Positive / Negative sentiment bar
                                        let (bar_r, _) = ui.allocate_exact_size(
                                            Vec2::new(ui.available_width(), 6.0),
                                            Sense::hover(),
                                        );
                                        let pos_w = bar_r.width() * (pct as f32 / 100.0);
                                        ui.painter().rect_filled(
                                            bar_r,
                                            CornerRadius::same(3),
                                            Color32::from_rgb(0xb8, 0x3b, 0x3b),
                                        );
                                        ui.painter().rect_filled(
                                            Rect::from_min_size(bar_r.min, Vec2::new(pos_w, 6.0)),
                                            CornerRadius::same(3),
                                            theme::ACCENT_CYAN,
                                        );
                                        ui.add_space(3.0);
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
                                        ui.add_space(6.0);
                                        theme::status_badge(
                                            ui,
                                            &format!("METACRITIC  {mc}"),
                                            theme::WARN_AMBER,
                                        );
                                    }
                                    if !details.genres.is_empty() {
                                        ui.add_space(8.0);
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
                                        let gap = 7.0;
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
                                                    paint_cover_image(ui, r, tex, "", 4);
                                                    if resp.hovered() {
                                                        ui.painter().rect_stroke(
                                                            r,
                                                            CornerRadius::same(4),
                                                            Stroke::new(1.5, theme::ACCENT_CYAN),
                                                            egui::StrokeKind::Inside,
                                                        );
                                                    }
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

                            let playing: Vec<_> = app
                                .friends
                                .iter()
                                .filter(|f| f.game_id == game.appid)
                                .cloned()
                                .collect();
                            // Built-in Collections, Notes & Launch Profiles card
                            let show_cols = app.is_builtin_plugin_enabled("collections-notes");
                            let show_tools = app.is_builtin_plugin_enabled("launch-tools");
                            if show_cols || show_tools {
                                rail_card(ui, "LAUNCH, NOTES & COLLECTIONS", |ui| {
                                    let mut cfg = app.game_custom_config(game.appid);
                                    let mut dirty = false;

                                    if show_tools {
                                        ui.horizontal_wrapped(|ui| {
                                            if ui
                                                .checkbox(
                                                    &mut cfg.use_gamemode,
                                                    if app.gaming_tools.gamemoderun.is_some() {
                                                        "GameMode"
                                                    } else {
                                                        "GameMode (missing)"
                                                    },
                                                )
                                                .changed()
                                            {
                                                dirty = true;
                                            }
                                            if ui
                                                .checkbox(
                                                    &mut cfg.use_mangohud,
                                                    if app.gaming_tools.mangohud.is_some() {
                                                        "MangoHud"
                                                    } else {
                                                        "MangoHud (missing)"
                                                    },
                                                )
                                                .changed()
                                            {
                                                dirty = true;
                                            }
                                            if ui
                                                .checkbox(&mut cfg.use_proton_log, "PROTON_LOG")
                                                .changed()
                                            {
                                                dirty = true;
                                            }
                                            if ui
                                                .checkbox(&mut cfg.enable_hdr, "HDR")
                                                .changed()
                                            {
                                                dirty = true;
                                            }
                                            if ui
                                                .checkbox(
                                                    &mut cfg.use_gamescope,
                                                    if app.gaming_tools.gamescope.is_some() {
                                                        "Gamescope"
                                                    } else {
                                                        "Gamescope (missing)"
                                                    },
                                                )
                                                .changed()
                                            {
                                                dirty = true;
                                            }
                                        });
                                        if cfg.use_gamescope {
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 4.0;
                                                dirty |= ui
                                                    .add(
                                                        egui::DragValue::new(
                                                            &mut cfg.gamescope_width,
                                                        )
                                                        .range(320..=7680)
                                                        .suffix("w"),
                                                    )
                                                    .changed();
                                                dirty |= ui
                                                    .add(
                                                        egui::DragValue::new(
                                                            &mut cfg.gamescope_height,
                                                        )
                                                        .range(240..=4320)
                                                        .suffix("h"),
                                                    )
                                                    .changed();
                                                dirty |= ui
                                                    .add(
                                                        egui::DragValue::new(
                                                            &mut cfg.gamescope_fps,
                                                        )
                                                        .range(0..=360)
                                                        .suffix("fps"),
                                                    )
                                                    .changed();
                                                dirty |= ui
                                                    .checkbox(&mut cfg.gamescope_fsr, "FSR")
                                                    .changed();
                                                dirty |= ui
                                                    .checkbox(&mut cfg.gamescope_fullscreen, "FS")
                                                    .changed();
                                            });
                                        }
                                        ui.add_space(4.0);
                                    }

                                    ui.horizontal(|ui| {
                                        dirty |= ui
                                            .checkbox(&mut cfg.hidden, "Hide from Library")
                                            .changed();
                                        dirty |= ui
                                            .checkbox(&mut cfg.mute_notifications, "Mute Alerts")
                                            .changed();
                                    });
                                    ui.add_space(4.0);

                                    if show_cols {
                                        ui.label(
                                            RichText::new("Launch Args (Direct mode):")
                                                .size(10.5)
                                                .color(theme::TEXT_MUTED),
                                        );
                                        if ui
                                            .add_sized(
                                                [ui.available_width(), 24.0],
                                                egui::TextEdit::singleline(&mut cfg.launch_args)
                                                    .hint_text("-novid -windowed"),
                                            )
                                            .changed()
                                        {
                                            dirty = true;
                                        }
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new("Env Vars (KEY=VAL):")
                                                .size(10.5)
                                                .color(theme::TEXT_MUTED),
                                        );
                                        if ui
                                            .add_sized(
                                                [ui.available_width(), 24.0],
                                                egui::TextEdit::singleline(&mut cfg.env_vars)
                                                    .hint_text("MANGOHUD=1 DXVK_HUD=fps"),
                                            )
                                            .changed()
                                        {
                                            dirty = true;
                                        }
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new("Collections:")
                                                .size(10.5)
                                                .color(theme::TEXT_MUTED),
                                        );
                                        let all_cols = app.settings.collections.clone();
                                        ui.horizontal_wrapped(|ui| {
                                            for col_name in &all_cols {
                                                let active =
                                                    cfg.collections.iter().any(|c| c == col_name);
                                                let btn = egui::Button::new(
                                                    RichText::new(col_name).size(10.5).color(
                                                        if active {
                                                            Color32::WHITE
                                                        } else {
                                                            theme::TEXT_SECONDARY
                                                        },
                                                    ),
                                                )
                                                .fill(if active {
                                                    theme::preset_accent(app.settings.theme_preset)
                                                } else {
                                                    theme::BG_ELEVATED
                                                })
                                                .corner_radius(CornerRadius::same(4));
                                                if ui.add(btn).clicked() {
                                                    app.toggle_game_collection(
                                                        game.appid, col_name,
                                                    );
                                                }
                                            }
                                        });
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            ui.add_sized(
                                                [ui.available_width() - 56.0, 22.0],
                                                egui::TextEdit::singleline(
                                                    &mut app.collection_draft,
                                                )
                                                .hint_text("New tag…"),
                                            );
                                            if theme::secondary_button(ui, "Add").clicked() {
                                                let tag = app.collection_draft.trim().to_string();
                                                if !tag.is_empty() {
                                                    app.add_collection(&tag);
                                                    app.toggle_game_collection(game.appid, &tag);
                                                    app.collection_draft.clear();
                                                }
                                            }
                                        });
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new("Personal Notes:")
                                                .size(10.5)
                                                .color(theme::TEXT_MUTED),
                                        );
                                        if ui
                                            .add(
                                                egui::TextEdit::multiline(&mut cfg.notes)
                                                    .desired_rows(3)
                                                    .desired_width(f32::INFINITY)
                                                    .hint_text("Save tweaks, mods, or notes…"),
                                            )
                                            .changed()
                                        {
                                            dirty = true;
                                        }
                                        ui.add_space(6.0);
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("HowLongToBeat (hrs):")
                                                    .size(10.5)
                                                    .color(theme::TEXT_MUTED),
                                            );
                                            if ui.small_button("Lookup").clicked() {
                                                let q = game.name.replace(' ', "+");
                                                let _ = open::that(format!(
                                                    "https://howlongtobeat.com/?q={q}"
                                                ));
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            let mut m = cfg.hltb_main_hrs.unwrap_or(0);
                                            let mut e = cfg.hltb_extras_hrs.unwrap_or(0);
                                            let mut c = cfg.hltb_complete_hrs.unwrap_or(0);
                                            let cm = ui
                                                .add(egui::DragValue::new(&mut m).prefix("Main "))
                                                .changed();
                                            let ce = ui
                                                .add(egui::DragValue::new(&mut e).prefix("Ext "))
                                                .changed();
                                            let cc = ui
                                                .add(egui::DragValue::new(&mut c).prefix("100% "))
                                                .changed();
                                            if cm || ce || cc {
                                                cfg.hltb_main_hrs = (m > 0).then_some(m);
                                                cfg.hltb_extras_hrs = (e > 0).then_some(e);
                                                cfg.hltb_complete_hrs = (c > 0).then_some(c);
                                                dirty = true;
                                            }
                                        });
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new("Custom Artwork (URL or local path):")
                                                .size(10.5)
                                                .color(theme::TEXT_MUTED),
                                        );
                                        dirty |= ui
                                            .add_sized(
                                                [ui.available_width(), 22.0],
                                                egui::TextEdit::singleline(&mut cfg.custom_capsule)
                                                    .hint_text("Capsule cover URL / path"),
                                            )
                                            .changed();
                                        dirty |= ui
                                            .add_sized(
                                                [ui.available_width(), 22.0],
                                                egui::TextEdit::singleline(&mut cfg.custom_hero)
                                                    .hint_text("Hero banner URL / path"),
                                            )
                                            .changed();
                                        if game.appid < 0xF000_0000
                                            && ui.small_button("Search SteamGridDB").clicked()
                                        {
                                            let key = app.settings.steamgriddb_api_key.clone();
                                            if key.trim().is_empty() {
                                                app.push_toast(
                                                    "Add your SteamGridDB API key in Settings",
                                                    true,
                                                );
                                            } else {
                                                app.backend.send(
                                                    crate::backend::BackendCommand::SearchSteamGridDb {
                                                        appid: game.appid,
                                                        api_key: key,
                                                    },
                                                );
                                            }
                                        }
                                        if let Some(grids) =
                                            app.steamgrid_cache.get(&game.appid).cloned()
                                            && !grids.is_empty()
                                        {
                                            ui.horizontal_wrapped(|ui| {
                                                for g in grids.iter().take(6) {
                                                    let t = app.images.get_or_load(&g.thumb);
                                                    let (gr, gresp) = ui.allocate_exact_size(
                                                        Vec2::new(50.0, 75.0),
                                                        Sense::click(),
                                                    );
                                                    paint_cover_image(ui, gr, t, "", 4);
                                                    if gresp
                                                        .on_hover_text(format!(
                                                            "{}×{} · click to apply",
                                                            g.width, g.height
                                                        ))
                                                        .clicked()
                                                    {
                                                        cfg.custom_capsule = g.url.clone();
                                                        dirty = true;
                                                        app.push_toast(
                                                            "Applied SteamGridDB cover",
                                                            false,
                                                        );
                                                    }
                                                }
                                            });
                                        }
                                    }

                                    if dirty {
                                        app.settings.game_overrides.insert(game.appid, cfg);
                                        app.save_settings();
                                    }
                                });
                                ui.add_space(12.0);
                            }

                            // Global Achievements card (zero-auth Steam API)
                            if game.appid < 0xF000_0000
                                && let Some(achs) = app.achievements_cache.get(&game.appid)
                                && !achs.is_empty()
                            {
                                rail_card(ui, "GLOBAL ACHIEVEMENTS", |ui| {
                                    for a in achs.iter().take(6) {
                                        ui.horizontal(|ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&a.name)
                                                        .size(10.5)
                                                        .color(theme::TEXT_SECONDARY),
                                                )
                                                .truncate(),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{:.1}%",
                                                            a.global_percent
                                                        ))
                                                        .size(10.5)
                                                        .color(theme::ACCENT_CYAN),
                                                    );
                                                },
                                            );
                                        });
                                        let (br, _) = ui.allocate_exact_size(
                                            Vec2::new(ui.available_width(), 3.0),
                                            Sense::hover(),
                                        );
                                        ui.painter().rect_filled(
                                            br,
                                            1.5,
                                            Color32::from_rgb(0x1f, 0x28, 0x35),
                                        );
                                        ui.painter().rect_filled(
                                            Rect::from_min_size(
                                                br.min,
                                                Vec2::new(
                                                    br.width()
                                                        * (a.global_percent / 100.0)
                                                            .clamp(0.0, 1.0),
                                                    br.height(),
                                                ),
                                            ),
                                            1.5,
                                            theme::ACCENT_CYAN,
                                        );
                                        ui.add_space(3.0);
                                    }
                                    ui.label(
                                        RichText::new(format!("{} total achievements", achs.len()))
                                            .size(10.0)
                                            .color(theme::TEXT_MUTED),
                                    );
                                });
                                ui.add_space(12.0);
                            }

                            // Local Steam Screenshots gallery card
                            if let Some(shots) =
                                app.local_screenshots_cache.get(&game.appid).cloned()
                                && !shots.is_empty()
                            {
                                rail_card(ui, "LOCAL SCREENSHOTS", |ui| {
                                    let sw = (ui.available_width() - 6.0) / 2.0;
                                    for chunk in shots.iter().take(4).collect::<Vec<_>>().chunks(2)
                                    {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            for p in chunk {
                                                let url = format!("file://{}", p.display());
                                                let t = app.images.get_or_load(&url);
                                                let (sr, sresp) = ui.allocate_exact_size(
                                                    Vec2::new(sw, sw * 0.56),
                                                    Sense::click(),
                                                );
                                                paint_cover_image(ui, sr, t, "", 4);
                                                if sresp.clicked() {
                                                    let _ = open::that(p);
                                                }
                                            }
                                        });
                                    }
                                });
                                ui.add_space(12.0);
                            }

                            rail_card(ui, "FRIENDS WHO PLAY", |ui| {
                                if !playing.is_empty() {
                                    for f in &playing {
                                        ui.label(
                                            RichText::new(&f.persona_name)
                                                .font(theme::font_medium(12.0))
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
                                    ui.add_space(6.0);
                                    if theme::secondary_button(ui, "Sign In").clicked() {
                                        app.show_login_modal = true;
                                    }
                                }
                            });
                            ui.add_space(12.0);

                            rail_card(ui, "BUILD & DEPOTS", |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "App ID: {}  ·  Build: {}",
                                        game.appid,
                                        game.build_id
                                            .map(|b| b.to_string())
                                            .unwrap_or_else(|| "—".to_string())
                                    ))
                                    .font(theme::font_mono(11.0))
                                    .color(theme::TEXT_SECONDARY),
                                );
                                if let Some(compat) = &game.compat_tool_hint {
                                    ui.add_space(2.0);
                                    theme::status_badge(ui, compat, theme::ACCENT_CYAN);
                                } else if game.installed {
                                    ui.add_space(2.0);
                                    theme::status_badge(
                                        ui,
                                        "NATIVE LINUX BUILD",
                                        theme::INGAME_GREEN,
                                    );
                                }
                                if !game.installed_depots.is_empty() {
                                    let max_d = game
                                        .installed_depots
                                        .iter()
                                        .map(|d| d.size)
                                        .max()
                                        .unwrap_or(1)
                                        .max(1);
                                    ui.add_space(6.0);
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
                                                .font(theme::font_mono(10.2))
                                                .color(theme::TEXT_MUTED),
                                        );
                                        let (br, _) = ui.allocate_exact_size(
                                            Vec2::new(ui.available_width(), 3.0),
                                            Sense::hover(),
                                        );
                                        ui.painter().rect_filled(
                                            br,
                                            2.0,
                                            Color32::from_rgb(0x1f, 0x2a, 0x38),
                                        );
                                        let fw =
                                            br.width() * (d.size as f32 / max_d as f32).max(0.03);
                                        ui.painter().rect_filled(
                                            Rect::from_min_size(br.min, Vec2::new(fw, 3.0)),
                                            2.0,
                                            theme::ACCENT_BLUE,
                                        );
                                    }
                                }
                                ui.add_space(8.0);
                                if theme::secondary_button(ui, "Check Live CM Depots").clicked() {
                                    app.inspect_depots_for_game(game.appid);
                                }
                                if let Some(insp) = app.inspected_depots.get(&game.appid)
                                    && let Some(latest) = insp.latest_public_build_id
                                {
                                    ui.add_space(5.0);
                                    let ok = game.build_id == Some(latest);
                                    theme::status_badge(
                                        ui,
                                        if ok {
                                            "BUILD UP TO DATE"
                                        } else {
                                            "NEWER BUILD AVAILABLE"
                                        },
                                        if ok {
                                            theme::INGAME_GREEN
                                        } else {
                                            theme::WARN_AMBER
                                        },
                                    );
                                }
                            });
                        });
                    });
                });
        });
}

fn rail_card(ui: &mut egui::Ui, heading: &str, body: impl FnOnce(&mut egui::Ui)) {
    let f = egui::Frame::new()
        .fill(theme::BG_RAIL_CARD)
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x22, 0x2e, 0x3e)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(heading)
                    .font(theme::font_bold(10.0))
                    .color(theme::TEXT_MUTED),
            );
            ui.add_space(7.0);
            body(ui);
        });
    theme::paint_specular_top(ui.painter(), f.response.rect, 6.0, 14);
}

fn stat_col(ui: &mut egui::Ui, label: &str, value: &str) {
    let label_font = theme::font_bold(9.5);
    let value_font = theme::font_medium(12.5);
    let lw = ui
        .painter()
        .layout_no_wrap(label.to_string(), label_font.clone(), theme::TEXT_MUTED)
        .size()
        .x;
    let vw = ui
        .painter()
        .layout_no_wrap(value.to_string(), value_font.clone(), theme::TEXT_PRIMARY)
        .size()
        .x;
    let w = lw.max(vw).ceil();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::hover());
    let cy = rect.center().y;
    ui.painter().text(
        pos2(rect.left(), cy - 7.5),
        egui::Align2::LEFT_CENTER,
        label,
        label_font,
        theme::TEXT_MUTED,
    );
    ui.painter().text(
        pos2(rect.left(), cy + 7.5),
        egui::Align2::LEFT_CENTER,
        value,
        value_font,
        theme::TEXT_PRIMARY,
    );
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
