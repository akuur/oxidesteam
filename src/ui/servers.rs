use crate::app::OxideSteamApp;
use crate::backend::processes::{ManagedKind, format_uptime};
use crate::models::{DedicatedServerConfig, ServerPreset, format_bytes};
use crate::theme;
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Vec2};
use std::path::PathBuf;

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
                .id_salt("servers_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin::same(24))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Processes & Dedicated Servers")
                                            .font(theme::font_bold(24.0))
                                            .color(Color32::WHITE),
                                    );
                                    let child_rss: u64 = app
                                        .process_snapshots
                                        .iter()
                                        .filter(|p| p.alive)
                                        .map(|p| p.rss_bytes)
                                        .sum();
                                    let alive =
                                        app.process_snapshots.iter().filter(|p| p.alive).count();
                                    ui.label(
                                        RichText::new(format!(
                                            "OxideSteam: {} PSS ({} RSS) · {alive} running child processes ({} RSS)",
                                            format_bytes(app.self_pss_bytes),
                                            format_bytes(app.self_rss_bytes),
                                            format_bytes(child_rss),
                                        ))
                                        .size(12.0)
                                        .color(theme::TEXT_SECONDARY),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if theme::secondary_button(ui, "Clear Exited").clicked() {
                                            app.process_mgr.clear_finished();
                                            app.process_snapshots =
                                                app.process_mgr.poll_snapshots();
                                        }
                                        if theme::secondary_button(ui, "Refresh").clicked() {
                                            app.process_snapshots =
                                                app.process_mgr.poll_snapshots();
                                        }
                                    },
                                );
                            });

                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                for (idx, label) in [
                                    (0u8, "Running Games & Processes"),
                                    (1u8, "Dedicated Servers"),
                                ] {
                                    let active = app.servers_tab == idx;
                                    let btn = egui::Button::new(
                                        RichText::new(label)
                                            .font(theme::font_medium(12.0))
                                            .color(if active {
                                                Color32::WHITE
                                            } else {
                                                theme::TEXT_SECONDARY
                                            }),
                                    )
                                    .fill(if active {
                                        theme::preset_accent(app.settings.theme_preset)
                                    } else {
                                        theme::BG_CARD
                                    })
                                    .corner_radius(CornerRadius::same(6));
                                    if ui.add(btn).clicked() {
                                        app.servers_tab = idx;
                                    }
                                }
                            });
                            ui.add_space(14.0);

                            match app.servers_tab {
                                0 => draw_running_tab(app, ui),
                                _ => draw_servers_tab(app, ui),
                            }
                        });
                });
        });
}

fn draw_running_tab(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    if app.process_snapshots.is_empty() {
        theme::card_frame().show(ui, |ui| {
            ui.label(
                RichText::new("No tracked processes right now.")
                    .font(theme::font_bold(14.0))
                    .color(Color32::WHITE),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Launch native games in Direct mode, add Non-Steam shortcuts, or start a Dedicated Server to run multiple processes simultaneously with live PID, RAM, Pause/Resume, and Stop/Kill controls.",
                )
                .size(12.0)
                .color(theme::TEXT_SECONDARY),
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if theme::secondary_button(ui, "Open Library").clicked() {
                    app.go_library_home();
                }
                if theme::secondary_button(ui, "Add Non-Steam Shortcut").clicked() {
                    app.show_add_game_modal = true;
                }
                if theme::secondary_button(ui, "Configure Dedicated Server").clicked() {
                    app.servers_tab = 1;
                }
            });
        });
        return;
    }

    let snaps = app.process_snapshots.clone();
    for p in snaps {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let dot_col = if !p.alive {
                            theme::TEXT_MUTED
                        } else if p.paused {
                            theme::WARN_AMBER
                        } else {
                            theme::INGAME_GREEN
                        };
                        let (dr, _) =
                            ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                        ui.painter().circle_filled(dr.center(), 4.0, dot_col);
                        ui.label(
                            RichText::new(&p.label)
                                .font(theme::font_bold(14.5))
                                .color(Color32::WHITE),
                        );
                        if p.alive && p.paused {
                            theme::status_badge(ui, "PAUSED", theme::WARN_AMBER);
                        }
                        let kind_label = match p.kind {
                            ManagedKind::Game { .. } => "Game",
                            ManagedKind::Server { .. } => "Server",
                        };
                        ui.label(
                            RichText::new(format!(
                                "{kind_label} · PID {} · {} · {}",
                                p.pid,
                                if p.alive {
                                    format_uptime(p.uptime_secs)
                                } else {
                                    format!(
                                        "Exited ({})",
                                        p.exit_code
                                            .map(|c| c.to_string())
                                            .unwrap_or_else(|| "signal".to_string())
                                    )
                                },
                                format_bytes(p.rss_bytes),
                            ))
                            .size(11.5)
                            .color(theme::TEXT_SECONDARY),
                        );
                    });
                    ui.label(
                        RichText::new(&p.command_line)
                            .font(theme::font_mono(10.5))
                            .color(theme::TEXT_MUTED),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if p.alive {
                        if theme::secondary_button(ui, "Kill").clicked() {
                            if let Err(e) = app.process_mgr.stop(p.id, true) {
                                app.push_toast(e, true);
                            }
                            app.process_snapshots = app.process_mgr.poll_snapshots();
                        }
                        if ui
                            .add(
                                egui::Button::new(RichText::new("Stop").color(Color32::WHITE))
                                    .fill(theme::DANGER_RED)
                                    .corner_radius(CornerRadius::same(5)),
                            )
                            .clicked()
                        {
                            if let Err(e) = app.process_mgr.stop(p.id, false) {
                                app.push_toast(e, true);
                            }
                            app.process_snapshots = app.process_mgr.poll_snapshots();
                        }
                        if theme::secondary_button(ui, if p.paused { "Resume" } else { "Pause" })
                            .clicked()
                        {
                            match app.process_mgr.toggle_pause(p.id) {
                                Ok(paused) => app.push_toast(
                                    format!(
                                        "{} {}",
                                        if paused { "Paused" } else { "Resumed" },
                                        p.label
                                    ),
                                    false,
                                ),
                                Err(e) => app.push_toast(e, true),
                            }
                            app.process_snapshots = app.process_mgr.poll_snapshots();
                        }
                        if matches!(p.kind, ManagedKind::Server { .. })
                            && theme::secondary_button(ui, "Console").clicked()
                        {
                            app.active_console_proc = Some(p.id);
                            app.servers_tab = 1;
                        }
                    } else if theme::secondary_button(ui, "Remove").clicked() {
                        app.process_mgr.remove_finished(p.id);
                        app.process_snapshots = app.process_mgr.poll_snapshots();
                    }
                });
            });
        });
        ui.add_space(8.0);
    }
}

fn draw_servers_tab(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    // New dedicated server preset builder
    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Add Local Dedicated Server")
                    .font(theme::font_bold(15.0))
                    .color(Color32::WHITE),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let sc = if app.gaming_tools.steamcmd.is_some() {
                    "steamcmd detected"
                } else {
                    "steamcmd not on PATH"
                };
                let col = if app.gaming_tools.steamcmd.is_some() {
                    theme::INGAME_GREEN
                } else {
                    theme::WARN_AMBER
                };
                ui.label(RichText::new(sc).size(11.0).color(col));
            });
        });
        ui.label(
            RichText::new("For private/community practice servers using Valve's official dedicated server binaries (e.g. TF2 App ID 232250 with built-in AI bots).")
                .size(11.5)
                .color(theme::TEXT_MUTED),
        );
        ui.add_space(6.0);

        if app.server_draft_preset == ServerPreset::Tf2Dedicated {
            let cmd = "steamcmd +login anonymous +force_install_dir ~/servers/tf2 +app_update 232250 validate +quit";
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(cmd)
                        .font(theme::font_mono(10.5))
                        .color(theme::ACCENT_BLUE_SOFT),
                );
                if theme::secondary_button(ui, "Copy").clicked() {
                    ui.ctx().copy_text(cmd.to_string());
                    app.push_toast("Copied SteamCMD install command", false);
                }
            });
            ui.add_space(6.0);
        }

        egui::Grid::new("server_creator_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label("Preset:");
                egui::ComboBox::from_id_salt("server_preset_cb")
                    .selected_text(app.server_draft_preset.label())
                    .show_ui(ui, |ui| {
                        for p in [
                            ServerPreset::Tf2Dedicated,
                            ServerPreset::ValheimDedicated,
                            ServerPreset::Custom,
                        ] {
                            ui.selectable_value(&mut app.server_draft_preset, p, p.label());
                        }
                    });
                ui.end_row();
                ui.label("Server Name:");
                ui.add_sized(
                    [300.0, 24.0],
                    egui::TextEdit::singleline(&mut app.server_draft_name),
                );
                ui.end_row();
                ui.label("Executable Path:");
                ui.add_sized(
                    [420.0, 24.0],
                    egui::TextEdit::singleline(&mut app.server_draft_exe)
                        .hint_text("/home/you/servers/tf2/srcds_run"),
                );
                ui.end_row();
                ui.label("Map / World:");
                ui.add_sized(
                    [200.0, 24.0],
                    egui::TextEdit::singleline(&mut app.server_draft_map),
                );
                ui.end_row();
                ui.label("Port / Max Players / AI Bots:");
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut app.server_draft_port).range(1024..=65535));
                    ui.label("players:");
                    ui.add(egui::DragValue::new(&mut app.server_draft_max_players).range(2..=32));
                    if app.server_draft_preset == ServerPreset::Tf2Dedicated {
                        ui.label("tf_bot_quota:");
                        ui.add(egui::DragValue::new(&mut app.server_draft_bots).range(0..=24));
                    }
                    ui.checkbox(&mut app.server_draft_lan, "LAN / Private");
                });
                ui.end_row();
                ui.label("Extra Args:");
                ui.add_sized(
                    [360.0, 24.0],
                    egui::TextEdit::singleline(&mut app.server_draft_extra)
                        .hint_text("e.g. -insecure +sv_pure 0"),
                );
                ui.end_row();
            });
        ui.add_space(10.0);
        if theme::primary_button(
            ui,
            "Save Server Profile",
            theme::ACCENT_BLUE,
            Vec2::new(150.0, 30.0),
        )
        .clicked()
        {
            let exe = PathBuf::from(app.server_draft_exe.trim());
            if app.server_draft_exe.trim().is_empty() {
                app.push_toast("Enter the server executable path", true);
            } else {
                let work = exe
                    .parent()
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."));
                let cfg = DedicatedServerConfig {
                    id: 0,
                    name: app.server_draft_name.trim().to_string(),
                    preset: app.server_draft_preset,
                    executable: exe,
                    working_dir: work,
                    map: app.server_draft_map.trim().to_string(),
                    max_players: app.server_draft_max_players,
                    port: app.server_draft_port,
                    lan_only: app.server_draft_lan,
                    bot_quota: app.server_draft_bots,
                    extra_args: app.server_draft_extra.trim().to_string(),
                };
                app.save_server_config(cfg);
                app.push_toast("Saved dedicated server profile", false);
            }
        }
    });

    ui.add_space(12.0);

    // Saved servers list
    let saved = app.settings.servers.clone();
    for srv in saved {
        let running = app
            .process_snapshots
            .iter()
            .find(|p| p.alive && p.kind == ManagedKind::Server { config_id: srv.id })
            .cloned();
        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(&srv.name)
                            .font(theme::font_bold(14.0))
                            .color(Color32::WHITE),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} · map '{}' · port {} · max {} players{}",
                            srv.preset.label(),
                            srv.map,
                            srv.port,
                            srv.max_players,
                            if srv.lan_only { " · LAN" } else { "" },
                        ))
                        .size(11.5)
                        .color(theme::TEXT_SECONDARY),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.confirm_delete_server == Some(srv.id) {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Confirm Delete").color(Color32::WHITE),
                                )
                                .fill(theme::DANGER_RED)
                                .corner_radius(CornerRadius::same(5)),
                            )
                            .clicked()
                        {
                            app.confirm_delete_server = None;
                            app.settings.servers.retain(|s| s.id != srv.id);
                            app.save_settings();
                            app.push_toast(format!("Deleted server '{}'", srv.name), false);
                        }
                        if theme::secondary_button(ui, "Cancel").clicked() {
                            app.confirm_delete_server = None;
                        }
                    } else if theme::secondary_button(ui, "Delete").clicked() {
                        app.confirm_delete_server = Some(srv.id);
                    }
                    if let Some(rp) = running {
                        if ui
                            .add(
                                egui::Button::new(RichText::new("Stop").color(Color32::WHITE))
                                    .fill(theme::DANGER_RED)
                                    .corner_radius(CornerRadius::same(5)),
                            )
                            .clicked()
                        {
                            let _ = app.process_mgr.stop(rp.id, false);
                            app.process_snapshots = app.process_mgr.poll_snapshots();
                        }
                        if theme::secondary_button(ui, "Console").clicked() {
                            app.active_console_proc = Some(rp.id);
                        }
                        ui.label(
                            RichText::new(format!(
                                "PID {} · {}",
                                rp.pid,
                                format_bytes(rp.rss_bytes)
                            ))
                            .size(11.0)
                            .color(theme::INGAME_GREEN),
                        );
                    } else if theme::primary_button(
                        ui,
                        "Start",
                        theme::PLAY_GREEN,
                        Vec2::new(72.0, 26.0),
                    )
                    .clicked()
                    {
                        app.start_server(srv.id);
                    }
                });
            });
        });
        ui.add_space(6.0);
    }

    // Live interactive console viewer
    if let Some(cid) = app.active_console_proc
        && let Some(snap) = app.process_snapshots.iter().find(|p| p.id == cid).cloned()
    {
        ui.add_space(10.0);
        egui::Frame::new()
            .fill(theme::BG_INPUT)
            .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("Console — {} (PID {})", snap.label, snap.pid))
                        .font(theme::font_bold(13.0))
                        .color(theme::ACCENT_CYAN),
                );
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .id_salt("srv_console_scroll")
                    .max_height(220.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &snap.console_lines {
                            ui.label(
                                RichText::new(line)
                                    .font(theme::font_mono(11.0))
                                    .color(theme::TEXT_PRIMARY),
                            );
                        }
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let resp = ui.add_sized(
                        [ui.available_width() - 90.0, 26.0],
                        egui::TextEdit::singleline(&mut app.server_console_input)
                            .hint_text("Send server command (e.g. status, tf_bot_add 4)…"),
                    );
                    let send = theme::primary_button(
                        ui,
                        "Send",
                        theme::ACCENT_BLUE,
                        Vec2::new(72.0, 26.0),
                    )
                    .clicked()
                        || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                    if send && !app.server_console_input.trim().is_empty() {
                        let cmd = app.server_console_input.trim().to_string();
                        if let Err(e) = app.process_mgr.send_stdin(cid, &cmd) {
                            app.push_toast(e, true);
                        } else {
                            app.server_console_input.clear();
                            app.process_snapshots = app.process_mgr.poll_snapshots();
                        }
                    }
                });
            });
    }
}
