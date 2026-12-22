use crate::app::OxideSteamApp;
use crate::models::{DownloadStatus, format_bytes, format_speed, format_unix_date};
use crate::theme;
use crate::ui::{icons, paint_cover_image};
use egui::{Align, Color32, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2, pos2};

pub fn draw(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(theme::BG_DARK).inner_margin(Margin::same(0)))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("steam_downloads_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // 1:1 Official Steam Downloads Telemetry Hero Strip (#14191f)
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x14, 0x18, 0x1f))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(0x23, 0x2b, 0x36)))
                        .inner_margin(Margin::symmetric(28, 18))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                // Current / Peak / Total readouts
                                let cur_bps = app.current_total_bps();
                                let total_dl: u64 = app.downloads.iter().map(|d| d.bytes_downloaded).sum();

                                ui.vertical(|ui| {
                                    ui.set_width(135.0);
                                    stat_big(ui, "CURRENT", &format_speed(cur_bps), theme::ACCENT_BLUE);
                                    ui.add_space(6.0);
                                    stat_big(ui, "PEAK", &format_speed(app.peak_bps), theme::TEXT_PRIMARY);
                                    ui.add_space(6.0);
                                    stat_big(ui, "TOTAL", &format_bytes(total_dl), theme::TEXT_SECONDARY);
                                });

                                ui.add_space(18.0);

                                // Iconic Steam blue bandwidth bar graph
                                let gw = (ui.available_width() - 180.0).max(200.0);
                                let gh = 112.0;
                                let (gr, _) = ui.allocate_exact_size(Vec2::new(gw, gh), Sense::hover());
                                ui.painter().rect_filled(gr, 2.0, Color32::from_rgb(0x0c, 0x10, 0x15));
                                ui.painter().rect_stroke(gr, 2.0, Stroke::new(1.0, Color32::from_rgb(0x22, 0x2a, 0x35)), egui::StrokeKind::Inside);

                                // Subtle horizontal grid lines
                                for f in [0.25_f32, 0.5, 0.75] {
                                    let y = gr.top() + gh * f;
                                    ui.painter().line_segment([pos2(gr.left(), y), pos2(gr.right(), y)], Stroke::new(0.6, Color32::from_white_alpha(16)));
                                }

                                let max_val = app
                                    .bandwidth_history
                                    .iter()
                                    .copied()
                                    .fold(1024.0_f32, f32::max);
                                let n = app.bandwidth_history.len().max(1);
                                let bw = (gw - 8.0) / n as f32;
                                for (i, &val) in app.bandwidth_history.iter().enumerate() {
                                    let h = ((val / max_val) * (gh - 10.0)).max(if val > 0.0 { 2.0 } else { 0.0 });
                                    let bx = gr.left() + 4.0 + i as f32 * bw;
                                    let bar = Rect::from_min_max(
                                        pos2(bx, gr.bottom() - 4.0 - h),
                                        pos2(bx + (bw - 2.0).max(2.0), gr.bottom() - 4.0),
                                    );
                                    ui.painter().rect_filled(bar, 0.0, theme::ACCENT_BLUE);
                                }
                                if cur_bps <= 0.0 && app.downloads.is_empty() {
                                    ui.painter().text(
                                        gr.center(),
                                        egui::Align2::CENTER_CENTER,
                                        "NO ACTIVE NETWORK TRAFFIC",
                                        egui::FontId::proportional(11.0),
                                        theme::TEXT_MUTED,
                                    );
                                }

                                ui.add_space(16.0);
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let (sr, sresp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                                    ui.painter().rect_filled(sr, 2.0, if sresp.hovered() { theme::CHROME_BTN_HOVER } else { theme::CHROME_BTN });
                                    icons::draw_gear(ui.painter(), sr.center(), 6.5, theme::TEXT_SECONDARY);
                                    if sresp.on_hover_text("Download Settings").clicked() {
                                        app.switch_tab(crate::models::NavTab::Settings);
                                    }
                                    if theme::secondary_button(
                                        ui,
                                        if app.show_depot_inspector { "Hide Inspector" } else { "Depot Inspector" },
                                    )
                                    .clicked()
                                    {
                                        app.show_depot_inspector = !app.show_depot_inspector;
                                    }
                                });
                            });
                        });

                    egui::Frame::new().inner_margin(Margin::symmetric(28, 18)).show(ui, |ui| {
                        // Depot Inspector & Downloader drawer
                        if app.show_depot_inspector {
                            theme::card_frame().show(ui, |ui| {
                                ui.label(RichText::new("STEAM CM DEPOT INSPECTOR & DOWNLOADER").size(11.5).strong().color(theme::TEXT_SECONDARY));
                                ui.add_space(8.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label("App ID:");
                                    ui.add_sized([92.0, 26.0], egui::TextEdit::singleline(&mut app.dl_appid_input));
                                    ui.label("Depot ID:");
                                    ui.add_sized([92.0, 26.0], egui::TextEdit::singleline(&mut app.dl_depot_input));
                                    ui.label("Branch:");
                                    ui.add_sized([92.0, 26.0], egui::TextEdit::singleline(&mut app.dl_branch_input));
                                    if theme::secondary_button(ui, "Inspect App Depots").clicked() {
                                        if let Ok(appid) = app.dl_appid_input.trim().parse::<u32>() {
                                            app.inspect_depots_for_game(appid);
                                        } else {
                                            app.push_toast("Enter a valid numeric App ID".to_string(), true);
                                        }
                                    }
                                    if theme::steam_play_button(ui, "DOWNLOAD", true, Vec2::new(146.0, 28.0)).clicked() {
                                        let appid_res = app.dl_appid_input.trim().parse::<u32>();
                                        let depot_res = app.dl_depot_input.trim().parse::<u32>();
                                        match (appid_res, depot_res) {
                                            (Ok(appid), Ok(depot_id)) => {
                                                let branch = if app.dl_branch_input.trim().is_empty() {
                                                    "public".to_string()
                                                } else {
                                                    app.dl_branch_input.trim().to_string()
                                                };
                                                let name = app
                                                    .inspected_depots
                                                    .get(&appid)
                                                    .map(|i| i.name.clone())
                                                    .or_else(|| app.games.iter().find(|g| g.appid == appid).map(|g| g.name.clone()))
                                                    .unwrap_or_else(|| format!("App {appid}"));
                                                app.queue_depot_download(appid, &name, depot_id, &branch, None);
                                            }
                                            _ => app.push_toast("Enter valid App ID and Depot ID".to_string(), true),
                                        }
                                    }
                                });

                                if let Ok(appid) = app.dl_appid_input.trim().parse::<u32>()
                                    && let Some(info) = app.inspected_depots.get(&appid).cloned()
                                {
                                    ui.separator();
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!("{} ({}) · {} · change #{}", info.name, info.appid, info.app_type, info.change_number))
                                                .size(12.5)
                                                .strong()
                                                .color(theme::ACCENT_BLUE_SOFT),
                                        );
                                        if let Some(bid) = info.latest_public_build_id {
                                            theme::status_badge(ui, &format!("build {bid}"), theme::INGAME_GREEN);
                                        }
                                    });
                                    ui.add_space(4.0);
                                    for d in &info.depots {
                                        let os = d.os_list.as_deref().unwrap_or("all");
                                        let sz = d.max_size.map(format_bytes).unwrap_or_else(|| "—".to_string());
                                        let manifest = d
                                            .branch_manifests
                                            .iter()
                                            .find(|(b, _)| b == app.dl_branch_input.trim())
                                            .map(|(_, g)| *g)
                                            .or(d.public_manifest_id);
                                        egui::Frame::new()
                                            .fill(theme::BG_DARK)
                                            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                            .inner_margin(Margin::symmetric(10, 5))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new(format!("Depot {}", d.depot_id)).monospace().strong().size(11.5));
                                                    theme::status_badge(ui, os, theme::TEXT_SECONDARY);
                                                    ui.label(RichText::new(sz).size(11.5).color(theme::TEXT_SECONDARY));
                                                    if let Some(mid) = manifest {
                                                        ui.label(RichText::new(format!("manifest {mid}")).monospace().size(10.5).color(theme::TEXT_MUTED));
                                                    }
                                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                        if ui.small_button("Download").clicked() {
                                                            app.dl_depot_input = d.depot_id.to_string();
                                                            let br = if app.dl_branch_input.trim().is_empty() {
                                                                "public".to_string()
                                                            } else {
                                                                app.dl_branch_input.trim().to_string()
                                                            };
                                                            app.queue_depot_download(info.appid, &info.name, d.depot_id, &br, manifest);
                                                        }
                                                    });
                                                });
                                            });
                                    }
                                }
                            });
                            ui.add_space(16.0);
                        }

                        // Active & Completed Queue
                        if !app.downloads.is_empty() {
                            ui.label(RichText::new(format!("DOWNLOAD QUEUE  ({})", app.downloads.len())).size(11.5).strong().color(theme::TEXT_MUTED));
                            ui.add_space(6.0);
                            let mut cancel_id = None;
                            for dl in app.downloads.iter().rev() {
                                let hdr = app.games.iter().find(|g| g.appid == dl.appid).map(|g| g.header_source()).unwrap_or_else(|| {
                                    format!("https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{}/header.jpg", dl.appid)
                                });
                                let tex = app.images.get_or_load(&hdr);
                                egui::Frame::new()
                                    .fill(theme::BG_CARD)
                                    .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                    .inner_margin(Margin::same(10))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let (ir, _) = ui.allocate_exact_size(Vec2::new(152.0, 71.0), Sense::hover());
                                            paint_cover_image(ui, ir, tex, &dl.name, 0);
                                            ui.add_space(10.0);
                                            ui.vertical(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new(&dl.name).size(14.5).strong().color(Color32::WHITE));
                                                    let col = match &dl.status {
                                                        DownloadStatus::Completed => theme::INGAME_GREEN,
                                                        DownloadStatus::Failed(_) => theme::DANGER_RED,
                                                        DownloadStatus::Cancelled => theme::TEXT_MUTED,
                                                        _ => theme::ACCENT_BLUE_SOFT,
                                                    };
                                                    theme::status_badge(ui, dl.status.label(), col);
                                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                        if dl.status.is_active() && ui.small_button("Cancel").clicked() {
                                                            cancel_id = Some(dl.id);
                                                        }
                                                    });
                                                });
                                                ui.add(egui::ProgressBar::new(dl.progress()).fill(theme::ACCENT_BLUE).show_percentage());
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
                                                    ui.label(RichText::new(err).size(11.0).color(theme::DANGER_RED));
                                                }
                                            });
                                        });
                                    });
                                ui.add_space(8.0);
                            }
                            if let Some(id) = cancel_id {
                                app.cancel_download(id);
                            }
                            ui.add_space(12.0);
                        }

                        // Completed / Installed Local Steam Apps (Steam banner row style!)
                        ui.label(RichText::new("INSTALLED").size(11.5).strong().color(theme::TEXT_MUTED));
                        ui.add_space(6.0);
                        let local: Vec<_> = app.games.iter().filter(|g| g.installed && !g.is_tool_or_runtime).cloned().collect();
                        let mut launch_id = None;
                        for g in &local {
                            let tex = app.images.get_or_load(&g.header_source());
                            egui::Frame::new()
                                .fill(Color32::from_rgb(0x1c, 0x22, 0x2b))
                                .stroke(Stroke::new(1.0, Color32::from_rgb(0x27, 0x30, 0x3c)))
                                .inner_margin(Margin::symmetric(10, 8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (ir, _) = ui.allocate_exact_size(Vec2::new(128.0, 60.0), Sense::hover());
                                        paint_cover_image(ui, ir, tex, &g.name, 0);
                                        ui.add_space(10.0);
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(&g.name).size(13.5).strong().color(Color32::WHITE));
                                            ui.label(
                                                RichText::new(format!(
                                                    "{}  ·  Build {}  ·  Updated {}",
                                                    format_bytes(g.size_on_disk),
                                                    g.build_id.map(|b| b.to_string()).unwrap_or_else(|| "?".to_string()),
                                                    format_unix_date(g.last_updated)
                                                ))
                                                .size(11.0)
                                                .color(theme::TEXT_MUTED),
                                            );
                                        });
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if theme::secondary_button(ui, "Play").clicked() {
                                                launch_id = Some(g.appid);
                                            }
                                            let badge_text = if g.needs_update() { "Update Required" } else { "Up to Date" };
                                            let badge_col = if g.needs_update() { theme::WARN_AMBER } else { theme::INGAME_GREEN };
                                            ui.label(RichText::new(badge_text).size(11.5).strong().color(badge_col));
                                        });
                                    });
                                });
                            ui.add_space(4.0);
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
                .size(9.5)
                .strong()
                .color(theme::TEXT_MUTED),
        );
        ui.label(RichText::new(value).size(17.0).strong().color(color));
    });
}
