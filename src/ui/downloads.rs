use crate::app::OxideSteamApp;
use crate::models::{DownloadStatus, format_bytes, format_speed, format_unix_date};
use crate::theme;
use crate::ui::{icons, paint_cover_image};
use egui::{
    Align, Color32, CornerRadius, Layout, Margin, Rect, RichText, Sense, Shape, Stroke, Vec2,
    epaint::Vertex, pos2,
};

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
                .id_salt("steam_downloads_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Telemetry Hero Strip with smooth area line chart
                    let strip_resp = egui::Frame::new()
                        .fill(Color32::from_rgb(0x0f, 0x15, 0x1e))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(0x1f, 0x2a, 0x39)))
                        .inner_margin(Margin::symmetric(30, 20))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let cur_bps = app.current_total_bps();
                                let total_dl: u64 =
                                    app.downloads.iter().map(|d| d.bytes_downloaded).sum();

                                ui.vertical(|ui| {
                                    ui.set_width(142.0);
                                    stat_big(ui, "CURRENT", &format_speed(cur_bps), theme::ACCENT_CYAN);
                                    ui.add_space(8.0);
                                    stat_big(ui, "PEAK", &format_speed(app.peak_bps), theme::TEXT_PRIMARY);
                                    ui.add_space(8.0);
                                    stat_big(ui, "TOTAL", &format_bytes(total_dl), theme::TEXT_SECONDARY);
                                });

                                ui.add_space(18.0);

                                // Smooth filled cyan-blue area line chart
                                let gw = (ui.available_width() - 190.0).max(200.0);
                                let gh = 118.0;
                                let (gr, _) =
                                    ui.allocate_exact_size(Vec2::new(gw, gh), Sense::hover());
                                let gcr = CornerRadius::same(6);
                                ui.painter()
                                    .rect_filled(gr, gcr, Color32::from_rgb(0x0a, 0x0f, 0x16));
                                ui.painter().rect_stroke(
                                    gr,
                                    gcr,
                                    Stroke::new(1.0, Color32::from_rgb(0x1d, 0x28, 0x36)),
                                    egui::StrokeKind::Inside,
                                );

                                for f in [0.25_f32, 0.5, 0.75] {
                                    let y = gr.top() + gh * f;
                                    ui.painter().line_segment(
                                        [pos2(gr.left() + 8.0, y), pos2(gr.right() - 8.0, y)],
                                        Stroke::new(0.8, Color32::from_white_alpha(12)),
                                    );
                                }

                                let max_val = app
                                    .bandwidth_history
                                    .iter()
                                    .copied()
                                    .fold(1024.0_f32, f32::max);
                                let n = app.bandwidth_history.len().max(2);
                                let mut line_pts = Vec::with_capacity(n);
                                for (i, &val) in app.bandwidth_history.iter().enumerate() {
                                    let x = gr.left() + 8.0 + (i as f32 / (n - 1) as f32) * (gw - 16.0);
                                    let h = (val / max_val) * (gh - 20.0);
                                    let y = gr.bottom() - 8.0 - h;
                                    line_pts.push(pos2(x, y));
                                }

                                if line_pts.len() >= 2 {
                                    // Translucent cyan area gradient under the line
                                    let mut mesh = egui::Mesh::default();
                                    let top_col =
                                        Color32::from_rgba_unmultiplied(0x38, 0xbd, 0xf8, 72);
                                    let bot_col =
                                        Color32::from_rgba_unmultiplied(0x1a, 0x9f, 0xff, 0);
                                    let base_y = gr.bottom() - 8.0;
                                    for p in &line_pts {
                                        mesh.vertices.push(Vertex {
                                            pos: *p,
                                            uv: egui::Pos2::ZERO,
                                            color: top_col,
                                        });
                                        mesh.vertices.push(Vertex {
                                            pos: pos2(p.x, base_y),
                                            uv: egui::Pos2::ZERO,
                                            color: bot_col,
                                        });
                                    }
                                    for i in 0..(line_pts.len() as u32 - 1) {
                                        let a = i * 2;
                                        let b = a + 1;
                                        let c = a + 2;
                                        let d = a + 3;
                                        mesh.add_triangle(a, c, b);
                                        mesh.add_triangle(b, c, d);
                                    }
                                    ui.painter().add(Shape::mesh(mesh));
                                    ui.painter()
                                        .add(Shape::line(line_pts, Stroke::new(2.0, theme::ACCENT_CYAN)));
                                }

                                if cur_bps <= 0.0 && app.downloads.is_empty() {
                                    let pill_r = Rect::from_center_size(
                                        gr.center(),
                                        Vec2::new(152.0, 24.0),
                                    );
                                    ui.painter().rect_filled(
                                        pill_r,
                                        CornerRadius::same(12),
                                        Color32::from_rgba_unmultiplied(0x14, 0x1d, 0x2a, 220),
                                    );
                                    ui.painter().rect_stroke(
                                        pill_r,
                                        CornerRadius::same(12),
                                        Stroke::new(1.0, Color32::from_white_alpha(18)),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.painter().text(
                                        pill_r.center(),
                                        egui::Align2::CENTER_CENTER,
                                        "IDLE  ·  NO ACTIVE TRAFFIC",
                                        theme::font_bold(9.5),
                                        theme::TEXT_MUTED,
                                    );
                                }

                                ui.add_space(16.0);
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let (sr, sresp) =
                                        ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
                                    ui.painter().rect_filled(
                                        sr,
                                        CornerRadius::same(5),
                                        if sresp.hovered() {
                                            theme::CHROME_BTN_HOVER
                                        } else {
                                            theme::CHROME_BTN
                                        },
                                    );
                                    icons::draw_gear(
                                        ui.painter(),
                                        sr.center(),
                                        6.5,
                                        theme::TEXT_SECONDARY,
                                    );
                                    if sresp.on_hover_text("Download Settings").clicked() {
                                        app.switch_tab(crate::models::NavTab::Settings);
                                    }
                                    if theme::secondary_button(
                                        ui,
                                        if app.show_depot_inspector {
                                            "Hide Inspector"
                                        } else {
                                            "Depot Inspector"
                                        },
                                    )
                                    .clicked()
                                    {
                                        app.show_depot_inspector = !app.show_depot_inspector;
                                    }
                                });
                            });
                        });
                    theme::paint_specular_top(ui.painter(), strip_resp.response.rect, 0.0, 14);

                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(30, 20))
                        .show(ui, |ui| {
                            if app.show_depot_inspector {
                                let card_resp = theme::card_frame().show(ui, |ui| {
                                    ui.label(
                                        RichText::new("STEAM CM DEPOT INSPECTOR & DOWNLOADER")
                                            .font(theme::font_bold(11.0))
                                            .color(theme::ACCENT_CYAN),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new("App ID:")
                                                .font(theme::font_medium(12.0))
                                                .color(theme::TEXT_SECONDARY),
                                        );
                                        ui.add_sized(
                                            [92.0, 28.0],
                                            egui::TextEdit::singleline(&mut app.dl_appid_input),
                                        );
                                        ui.label(
                                            RichText::new("Depot ID:")
                                                .font(theme::font_medium(12.0))
                                                .color(theme::TEXT_SECONDARY),
                                        );
                                        ui.add_sized(
                                            [92.0, 28.0],
                                            egui::TextEdit::singleline(&mut app.dl_depot_input),
                                        );
                                        ui.label(
                                            RichText::new("Branch:")
                                                .font(theme::font_medium(12.0))
                                                .color(theme::TEXT_SECONDARY),
                                        );
                                        ui.add_sized(
                                            [92.0, 28.0],
                                            egui::TextEdit::singleline(&mut app.dl_branch_input),
                                        );
                                        if theme::secondary_button(ui, "Inspect App Depots")
                                            .clicked()
                                        {
                                            if let Ok(appid) =
                                                app.dl_appid_input.trim().parse::<u32>()
                                            {
                                                app.inspect_depots_for_game(appid);
                                            } else {
                                                app.push_toast(
                                                    "Enter a valid numeric App ID".to_string(),
                                                    true,
                                                );
                                            }
                                        }
                                        if theme::steam_play_button(
                                            ui,
                                            "DOWNLOAD",
                                            true,
                                            Vec2::new(150.0, 32.0),
                                        )
                                        .clicked()
                                        {
                                            let appid_res =
                                                app.dl_appid_input.trim().parse::<u32>();
                                            let depot_res =
                                                app.dl_depot_input.trim().parse::<u32>();
                                            match (appid_res, depot_res) {
                                                (Ok(appid), Ok(depot_id)) => {
                                                    let branch =
                                                        if app.dl_branch_input.trim().is_empty() {
                                                            "public".to_string()
                                                        } else {
                                                            app.dl_branch_input.trim().to_string()
                                                        };
                                                    let name = app
                                                        .inspected_depots
                                                        .get(&appid)
                                                        .map(|i| i.name.clone())
                                                        .or_else(|| {
                                                            app.games
                                                                .iter()
                                                                .find(|g| g.appid == appid)
                                                                .map(|g| g.name.clone())
                                                        })
                                                        .unwrap_or_else(|| format!("App {appid}"));
                                                    app.queue_depot_download(
                                                        appid, &name, depot_id, &branch, None,
                                                    );
                                                }
                                                _ => app.push_toast(
                                                    "Enter valid App ID and Depot ID".to_string(),
                                                    true,
                                                ),
                                            }
                                        }
                                    });

                                    if let Ok(appid) = app.dl_appid_input.trim().parse::<u32>()
                                        && let Some(info) = app.inspected_depots.get(&appid).cloned()
                                    {
                                        ui.separator();
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} ({}) · {} · change #{}",
                                                    info.name,
                                                    info.appid,
                                                    info.app_type,
                                                    info.change_number
                                                ))
                                                .font(theme::font_bold(12.5))
                                                .color(theme::ACCENT_CYAN),
                                            );
                                            if let Some(bid) = info.latest_public_build_id {
                                                theme::status_badge(
                                                    ui,
                                                    &format!("build {bid}"),
                                                    theme::INGAME_GREEN,
                                                );
                                            }
                                        });
                                        ui.add_space(6.0);
                                        for d in &info.depots {
                                            let os = d.os_list.as_deref().unwrap_or("all");
                                            let sz = d
                                                .max_size
                                                .map(format_bytes)
                                                .unwrap_or_else(|| "—".to_string());
                                            let manifest = d
                                                .branch_manifests
                                                .iter()
                                                .find(|(b, _)| b == app.dl_branch_input.trim())
                                                .map(|(_, g)| *g)
                                                .or(d.public_manifest_id);
                                            egui::Frame::new()
                                                .fill(theme::BG_DARK)
                                                .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                                .corner_radius(CornerRadius::same(4))
                                                .inner_margin(Margin::symmetric(10, 6))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "Depot {}",
                                                                d.depot_id
                                                            ))
                                                            .font(theme::font_mono(11.5))
                                                            .color(Color32::WHITE),
                                                        );
                                                        theme::status_badge(
                                                            ui,
                                                            os,
                                                            theme::TEXT_SECONDARY,
                                                        );
                                                        ui.label(
                                                            RichText::new(sz)
                                                                .size(11.5)
                                                                .color(theme::TEXT_SECONDARY),
                                                        );
                                                        if let Some(mid) = manifest {
                                                            ui.label(
                                                                RichText::new(format!(
                                                                    "manifest {mid}"
                                                                ))
                                                                .font(theme::font_mono(10.5))
                                                                .color(theme::TEXT_MUTED),
                                                            );
                                                        }
                                                        ui.with_layout(
                                                            Layout::right_to_left(Align::Center),
                                                            |ui| {
                                                                if ui.small_button("Download").clicked() {
                                                                    app.dl_depot_input =
                                                                        d.depot_id.to_string();
                                                                    let br = if app
                                                                        .dl_branch_input
                                                                        .trim()
                                                                        .is_empty()
                                                                    {
                                                                        "public".to_string()
                                                                    } else {
                                                                        app.dl_branch_input
                                                                            .trim()
                                                                            .to_string()
                                                                    };
                                                                    app.queue_depot_download(
                                                                        info.appid,
                                                                        &info.name,
                                                                        d.depot_id,
                                                                        &br,
                                                                        manifest,
                                                                    );
                                                                }
                                                            },
                                                        );
                                                    });
                                                });
                                            ui.add_space(4.0);
                                        }
                                    }
                                });
                                theme::paint_specular_top(
                                    ui.painter(),
                                    card_resp.response.rect,
                                    6.0,
                                    16,
                                );
                                ui.add_space(18.0);
                            }

                            if !app.downloads.is_empty() {
                                ui.label(
                                    RichText::new(format!(
                                        "DOWNLOAD QUEUE  ({})",
                                        app.downloads.len()
                                    ))
                                    .font(theme::font_bold(11.0))
                                    .color(theme::TEXT_MUTED),
                                );
                                ui.add_space(6.0);
                                let mut cancel_id = None;
                                for dl in app.downloads.iter().rev() {
                                    let hdr = app
                                        .games
                                        .iter()
                                        .find(|g| g.appid == dl.appid)
                                        .map(|g| g.header_source())
                                        .unwrap_or_else(|| {
                                            format!(
                                                "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{}/header.jpg",
                                                dl.appid
                                            )
                                        });
                                    let tex = app.images.get_or_load(&hdr);
                                    let f = egui::Frame::new()
                                        .fill(theme::BG_CARD)
                                        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                        .corner_radius(CornerRadius::same(6))
                                        .inner_margin(Margin::same(12))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                let (ir, _) = ui.allocate_exact_size(
                                                    Vec2::new(152.0, 70.0),
                                                    Sense::hover(),
                                                );
                                                paint_cover_image(ui, ir, tex, &dl.name, 4);
                                                ui.add_space(12.0);
                                                ui.vertical(|ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.label(
                                                            RichText::new(&dl.name)
                                                                .font(theme::font_bold(14.5))
                                                                .color(Color32::WHITE),
                                                        );
                                                        let col = match &dl.status {
                                                            DownloadStatus::Completed => {
                                                                theme::INGAME_GREEN
                                                            }
                                                            DownloadStatus::Failed(_) => {
                                                                theme::DANGER_RED
                                                            }
                                                            DownloadStatus::Cancelled => {
                                                                theme::TEXT_MUTED
                                                            }
                                                            _ => theme::ACCENT_CYAN,
                                                        };
                                                        theme::status_badge(
                                                            ui,
                                                            dl.status.label(),
                                                            col,
                                                        );
                                                        ui.with_layout(
                                                            Layout::right_to_left(Align::Center),
                                                            |ui| {
                                                                if dl.status.is_active()
                                                                    && ui
                                                                        .small_button("Cancel")
                                                                        .clicked()
                                                                {
                                                                    cancel_id = Some(dl.id);
                                                                }
                                                            },
                                                        );
                                                    });
                                                    ui.add(
                                                        egui::ProgressBar::new(dl.progress())
                                                            .fill(theme::ACCENT_CYAN)
                                                            .show_percentage(),
                                                    );
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "Depot {} ({})  ·  {} / {}  ·  {}",
                                                            dl.depot_id,
                                                            dl.branch,
                                                            format_bytes(dl.bytes_downloaded),
                                                            format_bytes(dl.total_bytes),
                                                            format_speed(dl.speed_bps)
                                                        ))
                                                        .size(11.0)
                                                        .color(theme::TEXT_SECONDARY),
                                                    );
                                                    if let Some(err) = &dl.error {
                                                        ui.label(
                                                            RichText::new(err)
                                                                .size(11.0)
                                                                .color(theme::DANGER_RED),
                                                        );
                                                    }
                                                });
                                            });
                                        });
                                    theme::paint_specular_top(ui.painter(), f.response.rect, 6.0, 14);
                                    ui.add_space(8.0);
                                }
                                if let Some(id) = cancel_id {
                                    app.cancel_download(id);
                                }
                                ui.add_space(12.0);
                            }

                            ui.label(
                                RichText::new("INSTALLED")
                                    .font(theme::font_bold(11.0))
                                    .color(theme::TEXT_MUTED),
                            );
                            ui.add_space(8.0);
                            let local: Vec<_> = app
                                .games
                                .iter()
                                .filter(|g| g.installed && !g.is_tool_or_runtime)
                                .cloned()
                                .collect();
                            let max_disk = local
                                .iter()
                                .map(|g| g.size_on_disk)
                                .max()
                                .unwrap_or(1)
                                .max(1);
                            let mut launch_id = None;
                            for g in &local {
                                let tex = app.images.get_or_load(&g.header_source());
                                let f = egui::Frame::new()
                                    .fill(Color32::from_rgb(0x16, 0x1e, 0x2a))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x23, 0x2f, 0x40)))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::symmetric(12, 9))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let (ir, _) = ui.allocate_exact_size(
                                                Vec2::new(132.0, 60.0),
                                                Sense::hover(),
                                            );
                                            paint_cover_image(ui, ir, tex, &g.name, 4);
                                            ui.add_space(12.0);
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    RichText::new(&g.name)
                                                        .font(theme::font_bold(13.8))
                                                        .color(Color32::WHITE),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}  ·  Build {}  ·  Updated {}",
                                                        format_bytes(g.size_on_disk),
                                                        g.build_id
                                                            .map(|b| b.to_string())
                                                            .unwrap_or_else(|| "?".to_string()),
                                                        format_unix_date(g.last_updated)
                                                    ))
                                                    .size(11.0)
                                                    .color(theme::TEXT_MUTED),
                                                );
                                                ui.add_space(3.0);
                                                let (br, _) = ui.allocate_exact_size(
                                                    Vec2::new(180.0, 3.0),
                                                    Sense::hover(),
                                                );
                                                ui.painter().rect_filled(
                                                    br,
                                                    2.0,
                                                    Color32::from_rgb(0x21, 0x2b, 0x39),
                                                );
                                                let fw = br.width()
                                                    * (g.size_on_disk as f32 / max_disk as f32)
                                                        .max(0.03);
                                                ui.painter().rect_filled(
                                                    Rect::from_min_size(br.min, Vec2::new(fw, 3.0)),
                                                    2.0,
                                                    theme::ACCENT_CYAN,
                                                );
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if theme::primary_button(
                                                        ui,
                                                        "Play",
                                                        theme::PLAY_GREEN,
                                                        Vec2::new(72.0, 28.0),
                                                    )
                                                    .clicked()
                                                    {
                                                        launch_id = Some(g.appid);
                                                    }
                                                    ui.add_space(10.0);
                                                    let badge_text = if g.needs_update() {
                                                        "Update Required"
                                                    } else {
                                                        "Up to Date"
                                                    };
                                                    let badge_col = if g.needs_update() {
                                                        theme::WARN_AMBER
                                                    } else {
                                                        theme::INGAME_GREEN
                                                    };
                                                    ui.label(
                                                        RichText::new(badge_text)
                                                            .font(theme::font_medium(11.5))
                                                            .color(badge_col),
                                                    );
                                                    let (dr, _) = ui.allocate_exact_size(
                                                        Vec2::splat(8.0),
                                                        Sense::hover(),
                                                    );
                                                    ui.painter().circle_filled(
                                                        dr.center(),
                                                        3.0,
                                                        badge_col,
                                                    );
                                                },
                                            );
                                        });
                                    });
                                theme::paint_specular_top(ui.painter(), f.response.rect, 6.0, 12);
                                if f.response.hovered() {
                                    ui.painter().rect_stroke(
                                        f.response.rect,
                                        CornerRadius::same(6),
                                        Stroke::new(1.0, theme::BORDER_ACCENT),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                                ui.add_space(6.0);
                            }
                            if let Some(id) = launch_id {
                                app.launch_game_by_id(id);
                            }
                        });
                });
        });
}

fn stat_big(ui: &mut egui::Ui, label: &str, value: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(
            RichText::new(label)
                .font(theme::font_bold(9.5))
                .color(theme::TEXT_MUTED),
        );
        ui.label(
            RichText::new(value)
                .font(theme::font_bold(18.5))
                .color(color),
        );
    });
}
