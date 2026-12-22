use crate::app::OxideSteamApp;
use crate::backend::{BackendCommand, config};
use crate::models::{CmConnectionState, LaunchMode, format_bytes};
use crate::theme;
use egui::{Margin, RichText};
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
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin::same(26))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("Settings & Diagnostics")
                                    .font(theme::font_bold(24.0))
                                    .color(egui::Color32::WHITE),
                            );
                            ui.add_space(14.0);

                            // Local Steam integration
                            theme::card_frame().show(ui, |ui| {
                                ui.label(
                                    RichText::new("Local Steam & Launching").size(15.0).strong(),
                                );
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.label("Launch Mode:");
                                    let prev = app.settings.launch_mode;
                                    ui.radio_value(
                                        &mut app.settings.launch_mode,
                                        LaunchMode::SteamProtocol,
                                        "Hybrid (steam:// via Steam wrapper)",
                                    );
                                    ui.radio_value(
                                        &mut app.settings.launch_mode,
                                        LaunchMode::DirectWhenPossible,
                                        "Direct native executable when available",
                                    );
                                    if app.settings.launch_mode != prev {
                                        app.save_settings();
                                    }
                                });
                                if ui
                                    .checkbox(
                                        &mut app.settings.hide_tools_by_default,
                                        "Hide Proton & Steam Linux Runtimes from 'All' filter",
                                    )
                                    .changed()
                                {
                                    app.save_settings();
                                }
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label("Default Download Dir:");
                                    ui.add_sized(
                                        [340.0, 26.0],
                                        egui::TextEdit::singleline(&mut app.settings_dl_dir_buf),
                                    );
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Store Country / Language:");
                                    ui.add_sized(
                                        [56.0, 26.0],
                                        egui::TextEdit::singleline(&mut app.settings.store_country),
                                    );
                                    ui.add_sized(
                                        [100.0, 26.0],
                                        egui::TextEdit::singleline(
                                            &mut app.settings.store_language,
                                        ),
                                    );
                                });
                                ui.add_space(6.0);
                                if ui
                                    .checkbox(
                                        &mut app.settings.hide_store_clutter,
                                        "Hide DLC, soundtracks & demos in Store search",
                                    )
                                    .changed()
                                {
                                    app.save_settings();
                                }
                                if ui
                                    .checkbox(
                                        &mut app.settings.show_media_player,
                                        "Show MPRIS media mini-player in bottom bar",
                                    )
                                    .changed()
                                {
                                    app.save_settings();
                                }
                                ui.horizontal(|ui| {
                                    ui.label("SteamGridDB API Key (optional):");
                                    ui.add_sized(
                                        [240.0, 24.0],
                                        egui::TextEdit::singleline(
                                            &mut app.settings.steamgriddb_api_key,
                                        )
                                        .password(true)
                                        .hint_text("Stored locally (chmod 0600)"),
                                    );
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Bandwidth Limit (KB/s, 0 = unlimited):");
                                    ui.add(
                                        egui::DragValue::new(
                                            &mut app.settings.bandwidth_limit_kbps,
                                        )
                                        .range(0..=1_000_000),
                                    );
                                });
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    if theme::primary_button(
                                        ui,
                                        "Save Settings",
                                        theme::ACCENT_BLUE,
                                        egui::vec2(130.0, 32.0),
                                    )
                                    .clicked()
                                    {
                                        let trimmed = app.settings_dl_dir_buf.trim();
                                        if !trimmed.is_empty() {
                                            app.settings.default_download_dir =
                                                PathBuf::from(trimmed);
                                        }
                                        app.save_settings();
                                        app.rescan_local();
                                        app.push_toast("Settings saved".to_string(), false);
                                    }
                                    if theme::secondary_button(ui, "Rescan Steam Libraries")
                                        .clicked()
                                    {
                                        app.rescan_local();
                                        app.push_toast(
                                            "Rescanned local Steam libraries".to_string(),
                                            false,
                                        );
                                    }
                                });
                            });

                            ui.add_space(14.0);

                            // Detected Runtimes & Paths
                            theme::card_frame().show(ui, |ui| {
                                ui.label(
                                    RichText::new("Detected Steam Environment")
                                        .size(15.0)
                                        .strong(),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Steam Root: {}",
                                        app.local_info
                                            .steam_root
                                            .as_ref()
                                            .map(|p| p.display().to_string())
                                            .unwrap_or_else(|| "Not found".to_string())
                                    ))
                                    .monospace()
                                    .size(12.0)
                                    .color(theme::TEXT_SECONDARY),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "Steam Wrapper: {}",
                                        app.local_info
                                            .steam_binary
                                            .as_ref()
                                            .map(|p| p.display().to_string())
                                            .unwrap_or_else(|| "Not found".to_string())
                                    ))
                                    .monospace()
                                    .size(12.0)
                                    .color(theme::TEXT_SECONDARY),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "Library Folders: {}",
                                        app.local_info.library_paths.len()
                                    ))
                                    .size(12.0)
                                    .color(theme::TEXT_SECONDARY),
                                );
                                if !app.local_info.proton_versions.is_empty() {
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new("Installed Compatibility Tools:")
                                            .size(12.0)
                                            .strong()
                                            .color(theme::TEXT_SECONDARY),
                                    );
                                    for v in &app.local_info.proton_versions {
                                        ui.label(
                                            RichText::new(format!("  • {v}"))
                                                .size(11.5)
                                                .color(theme::TEXT_MUTED),
                                        );
                                    }
                                }
                            });

                            ui.add_space(14.0);

                            // Account & Cache
                            theme::card_frame().show(ui, |ui| {
                                ui.label(RichText::new("Account & Cache").size(15.0).strong());
                                ui.add_space(6.0);
                                let state_label = match &app.cm_state {
                                    CmConnectionState::SignedIn {
                                        persona_name,
                                        steam_id,
                                        ..
                                    } => {
                                        format!(
                                            "Signed in as {persona_name} (SteamID64 {steam_id})"
                                        )
                                    }
                                    CmConnectionState::Anonymous { server_count, .. } => {
                                        format!("Anonymous CM ({server_count} servers)")
                                    }
                                    CmConnectionState::Connecting => {
                                        "Connecting to Steam CM…".to_string()
                                    }
                                    CmConnectionState::Error(e) => format!("Error: {e}"),
                                    CmConnectionState::Disconnected => {
                                        "Not connected to Steam CM".to_string()
                                    }
                                };
                                ui.label(
                                    RichText::new(state_label)
                                        .size(12.5)
                                        .color(theme::TEXT_SECONDARY),
                                );
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    if theme::secondary_button(ui, "Manage Sign-In").clicked() {
                                        app.show_login_modal = true;
                                    }
                                    if theme::secondary_button(ui, "Connect Anonymous CM").clicked()
                                    {
                                        app.backend.send(BackendCommand::ConnectAnonymous);
                                    }
                                    if theme::secondary_button(ui, "Plugins & Themes").clicked() {
                                        app.switch_tab(crate::models::NavTab::Plugins);
                                    }
                                    if theme::secondary_button(ui, "Servers & Running").clicked() {
                                        app.switch_tab(crate::models::NavTab::Servers);
                                    }
                                    if theme::secondary_button(ui, "Clear Image Cache").clicked() {
                                        app.images.clear_memory();
                                        match config::clear_image_cache() {
                                            Ok(freed) => app.push_toast(
                                                format!(
                                                    "Cleared {} of cached images",
                                                    format_bytes(freed)
                                                ),
                                                false,
                                            ),
                                            Err(e) => app.push_toast(e, true),
                                        }
                                    }
                                    if theme::secondary_button(ui, "Copy Diagnostics").clicked() {
                                        let diag = format!(
                                            "OxideSteam {}\nOS: {}\nRAM: {} PSS / {} RSS\nSteam Root: {:?}\nLibraries: {}\nGames: {} ({} installed)\nRuntimes: {}\nTheme: {}",
                                            env!("CARGO_PKG_VERSION"),
                                            std::env::consts::OS,
                                            format_bytes(app.self_pss_bytes),
                                            format_bytes(app.self_rss_bytes),
                                            app.local_info.steam_root,
                                            app.local_info.library_paths.len(),
                                            app.games.len(),
                                            app.games.iter().filter(|g| g.installed && !g.is_tool_or_runtime).count(),
                                            app.local_info.proton_versions.len(),
                                            app.settings.theme_preset.label(),
                                        );
                                        ui.ctx().copy_text(diag);
                                        app.push_toast("Copied diagnostics (no account/keys included)", false);
                                    }
                                });
                                ui.add_space(6.0);
                                let cache_bytes =
                                    config::dir_size_bytes(&config::image_cache_dir());
                                ui.label(
                                    RichText::new(format!(
                                        "Disk image cache: {} · Config dir: {}",
                                        format_bytes(cache_bytes),
                                        config::config_dir().display()
                                    ))
                                    .size(11.0)
                                    .color(theme::TEXT_MUTED),
                                );
                            });

                            ui.add_space(14.0);
                            theme::card_frame().show(ui, |ui| {
                                ui.label(RichText::new("Keyboard & Mouse Shortcuts").size(15.0).strong());
                                ui.add_space(6.0);
                                for (key, desc) in [
                                    ("Ctrl+K / Ctrl+P", "Open Command Palette (jump, play, switch theme)"),
                                    ("Ctrl+1 .. Ctrl+6", "Store / Library / Community / Downloads / Plugins / Servers"),
                                    ("Ctrl+F or /", "Focus search box in Library or Store"),
                                    ("Alt+Left / Right", "Navigate back & forward (or Mouse Back/Forward buttons)"),
                                    ("Up / Down + Enter", "Select and run items in Command Palette"),
                                    ("Esc", "Close active modal or Command Palette"),
                                ] {
                                    ui.horizontal(|ui| {
                                        ui.add_sized(
                                            [136.0, 18.0],
                                            egui::Label::new(
                                                RichText::new(key)
                                                    .font(theme::font_mono(11.0))
                                                    .color(theme::ACCENT_CYAN),
                                            ),
                                        );
                                        ui.label(
                                            RichText::new(desc)
                                                .size(12.0)
                                                .color(theme::TEXT_SECONDARY),
                                        );
                                    });
                                }
                            });
                        });
                });
        });
}
