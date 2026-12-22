use crate::app::OxideSteamApp;
use crate::models::{ThemePreset, format_bytes};
use crate::plugins::{self, BUILTIN_PLUGINS, PluginAction, PluginActionKind, PluginManifest};
use crate::theme;
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Vec2};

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
                .id_salt("plugins_hub_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin::same(24))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Plugins & Extensions")
                                            .font(theme::font_bold(24.0))
                                            .color(Color32::WHITE),
                                    );
                                    let active_builtin = BUILTIN_PLUGINS
                                        .iter()
                                        .filter(|p| app.is_builtin_plugin_enabled(p.id))
                                        .count();
                                    let active_ext = app
                                        .external_plugins
                                        .iter()
                                        .filter(|p| app.is_external_plugin_enabled(&p.manifest.id))
                                        .count();
                                    ui.label(
                                        RichText::new(format!(
                                            "{active_builtin}/{} built-in active · {active_ext}/{} external active",
                                            BUILTIN_PLUGINS.len(),
                                            app.external_plugins.len()
                                        ))
                                        .size(12.0)
                                        .color(theme::TEXT_SECONDARY),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if theme::secondary_button(ui, "Open Folder").clicked() {
                                            let dir = plugins::plugins_dir();
                                            let _ = std::fs::create_dir_all(&dir);
                                            let _ = open::that(&dir);
                                        }
                                        if theme::secondary_button(ui, "Create Example").clicked() {
                                            match plugins::write_example_plugin() {
                                                Ok(p) => {
                                                    app.reload_plugins();
                                                    if !app
                                                        .is_external_plugin_enabled("pcgw-community")
                                                    {
                                                        app.toggle_external_plugin("pcgw-community");
                                                    }
                                                    app.plugins_tab = 1;
                                                    app.push_toast(
                                                        format!("Created {}", p.display()),
                                                        false,
                                                    );
                                                }
                                                Err(e) => app.push_toast(e, true),
                                            }
                                        }
                                        if theme::primary_button(
                                            ui,
                                            "Reload",
                                            theme::ACCENT_BLUE,
                                            Vec2::new(82.0, 28.0),
                                        )
                                        .clicked()
                                        {
                                            let ctx = ui.ctx().clone();
                                            app.reload_plugins();
                                            app.apply_active_theme(&ctx);
                                            app.push_toast("Reloaded plugins", false);
                                        }
                                    },
                                );
                            });

                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                let tabs = [
                                    (0u8, "Built-in"),
                                    (1u8, "External Manifests"),
                                    (2u8, "Create Plugin"),
                                    (3u8, "Theme & Storage"),
                                ];
                                for (id, label) in tabs {
                                    let active = app.plugins_tab == id;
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
                                        app.plugins_tab = id;
                                        if id == 3 && app.storage_breakdown.is_empty() {
                                            app.request_storage_scan();
                                        }
                                    }
                                }
                            });
                            ui.add_space(14.0);

                            match app.plugins_tab {
                                0 => draw_builtin_tab(app, ui),
                                1 => draw_external_tab(app, ui),
                                2 => draw_creator_tab(app, ui),
                                _ => draw_theme_and_storage_tab(app, ui),
                            }
                        });
                });
        });
}

fn draw_builtin_tab(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    for meta in BUILTIN_PLUGINS {
        let enabled = app.is_builtin_plugin_enabled(meta.id);
        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(meta.name)
                                .font(theme::font_bold(14.5))
                                .color(Color32::WHITE),
                        );
                        perm_badge(ui, meta.category, theme::ACCENT_BLUE_SOFT);
                        ui.label(
                            RichText::new(format!("v{}", meta.version))
                                .size(11.0)
                                .color(theme::TEXT_MUTED),
                        );
                    });
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(meta.description)
                            .size(12.0)
                            .color(theme::TEXT_SECONDARY),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        for p in meta.permissions {
                            perm_badge(ui, p, theme::TEXT_MUTED);
                        }
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = if enabled { "Enabled" } else { "Enable" };
                    let fill = if enabled {
                        theme::PLAY_GREEN
                    } else {
                        theme::BG_ELEVATED
                    };
                    if ui
                        .add(
                            egui::Button::new(RichText::new(label).color(Color32::WHITE))
                                .fill(fill)
                                .min_size(Vec2::new(82.0, 28.0))
                                .corner_radius(CornerRadius::same(5)),
                        )
                        .clicked()
                    {
                        app.toggle_builtin_plugin(meta.id);
                    }
                    if meta.id == "theme-studio"
                        && theme::secondary_button(ui, "Configure").clicked()
                    {
                        app.plugins_tab = 3;
                    }
                    if meta.id == "storage-analyzer"
                        && theme::secondary_button(ui, "Scan").clicked()
                    {
                        app.plugins_tab = 3;
                        app.request_storage_scan();
                    }
                });
            });
        });
        ui.add_space(8.0);
    }
}

fn draw_external_tab(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    ui.label(
        RichText::new(format!(
            "Manifest directory: {}",
            plugins::plugins_dir().display()
        ))
        .font(theme::font_mono(11.0))
        .color(theme::TEXT_MUTED),
    );
    ui.add_space(8.0);

    if !app.plugin_errors.is_empty() {
        egui::Frame::new()
            .fill(Color32::from_rgb(0x3a, 0x1c, 0x1e))
            .stroke(Stroke::new(1.0, theme::DANGER_RED))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Manifest Load Errors")
                        .strong()
                        .color(theme::DANGER_RED),
                );
                for err in &app.plugin_errors {
                    ui.label(RichText::new(err).size(11.5).color(theme::TEXT_PRIMARY));
                }
            });
        ui.add_space(10.0);
    }

    if app.external_plugins.is_empty() {
        theme::card_frame().show(ui, |ui| {
            ui.label(
                RichText::new("No external plugins installed yet.")
                    .font(theme::font_bold(14.0))
                    .color(Color32::WHITE),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Click 'Create Example' above to generate a sample manifest, or build a custom one in the 'Create Plugin' tab. External plugins are declarative JSON manifests — no hidden native code runs.",
                )
                .size(12.0)
                .color(theme::TEXT_SECONDARY),
            );
        });
        return;
    }

    let snapshot = app.external_plugins.clone();
    let mut need_reload = false;
    let mut need_theme = false;

    for plug in snapshot {
        let id = plug.manifest.id.clone();
        let enabled = app.is_external_plugin_enabled(&id);
        let has_exec = plug.has_exec_permission();
        let trusted = app.is_plugin_exec_trusted(&id);

        theme::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&plug.manifest.name)
                                .font(theme::font_bold(14.5))
                                .color(Color32::WHITE),
                        );
                        ui.label(
                            RichText::new(format!(
                                "v{} · by {}",
                                plug.manifest.version, plug.manifest.author
                            ))
                            .size(11.0)
                            .color(theme::TEXT_MUTED),
                        );
                        if let Some(hex) = &plug.manifest.theme_accent
                            && let Some(c) = plugins::parse_hex_color(hex)
                        {
                            let (sw, _) =
                                ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                            ui.painter().circle_filled(sw.center(), 5.0, c);
                        }
                    });
                    if !plug.manifest.description.is_empty() {
                        ui.label(
                            RichText::new(&plug.manifest.description)
                                .size(12.0)
                                .color(theme::TEXT_SECONDARY),
                        );
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        for p in &plug.manifest.permissions {
                            let col = if p.eq_ignore_ascii_case("exec") {
                                theme::WARN_AMBER
                            } else {
                                theme::ACCENT_BLUE_SOFT
                            };
                            perm_badge(ui, p, col);
                        }
                        if !plug.manifest.game_actions.is_empty() {
                            perm_badge(
                                ui,
                                &format!("{} game actions", plug.manifest.game_actions.len()),
                                theme::TEXT_MUTED,
                            );
                        }
                    });
                    if !plug.manifest.quick_links.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            for ql in &plug.manifest.quick_links {
                                if plugins::is_safe_http_url(&ql.url)
                                    && theme::secondary_button(ui, &ql.label).clicked()
                                {
                                    let _ = open::that(&ql.url);
                                }
                            }
                        });
                    }
                    if has_exec {
                        ui.add_space(4.0);
                        let mut t = trusted;
                        if ui
                            .checkbox(
                                &mut t,
                                RichText::new("Allow this plugin to run local commands (exec)")
                                    .size(11.5)
                                    .color(theme::WARN_AMBER),
                            )
                            .changed()
                        {
                            app.toggle_plugin_exec_trust(&id);
                        }
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.confirm_delete_plugin.as_deref() == Some(&id) {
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
                            app.confirm_delete_plugin = None;
                            if let Err(e) = plugins::remove_external_plugin(&plug.path) {
                                app.push_toast(e, true);
                            } else {
                                need_reload = true;
                                need_theme = true;
                                app.push_toast(format!("Removed '{}'", plug.manifest.name), false);
                            }
                        }
                        if theme::secondary_button(ui, "Cancel").clicked() {
                            app.confirm_delete_plugin = None;
                        }
                    } else if theme::secondary_button(ui, "Delete").clicked() {
                        app.confirm_delete_plugin = Some(id.clone());
                    }
                    let btn_label = if enabled { "Enabled" } else { "Enable" };
                    let fill = if enabled {
                        theme::PLAY_GREEN
                    } else {
                        theme::BG_ELEVATED
                    };
                    if ui
                        .add(
                            egui::Button::new(RichText::new(btn_label).color(Color32::WHITE))
                                .fill(fill)
                                .min_size(Vec2::new(78.0, 28.0))
                                .corner_radius(CornerRadius::same(5)),
                        )
                        .clicked()
                    {
                        app.toggle_external_plugin(&id);
                        need_theme = true;
                    }
                });
            });
        });
        ui.add_space(8.0);
    }

    if need_reload {
        app.reload_plugins();
    }
    if need_theme {
        let ctx = ui.ctx().clone();
        app.apply_active_theme(&ctx);
    }
}

fn draw_creator_tab(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    theme::card_frame().show(ui, |ui| {
        ui.label(
            RichText::new("Create Declarative Game-Action Plugin")
                .font(theme::font_bold(15.0))
                .color(Color32::WHITE),
        );
        ui.label(
            RichText::new("Supports template variables: {appid}, {name}, {install_dir}, {compat_dir}, {steam_root}")
                .size(11.5)
                .color(theme::TEXT_MUTED),
        );
        ui.add_space(10.0);

        egui::Grid::new("plugin_creator_grid")
            .num_columns(2)
            .spacing([12.0, 8.0])
            .show(ui, |ui| {
                ui.label("Plugin ID:");
                ui.add_sized(
                    [320.0, 26.0],
                    egui::TextEdit::singleline(&mut app.plugin_draft_id)
                        .hint_text("e.g. my-wiki-links"),
                );
                ui.end_row();
                ui.label("Display Name:");
                ui.add_sized(
                    [320.0, 26.0],
                    egui::TextEdit::singleline(&mut app.plugin_draft_name)
                        .hint_text("e.g. My Wiki Links"),
                );
                ui.end_row();
                ui.label("Description:");
                ui.add_sized(
                    [420.0, 26.0],
                    egui::TextEdit::singleline(&mut app.plugin_draft_desc)
                        .hint_text("Adds a custom action button to every game"),
                );
                ui.end_row();
                ui.label("Action Button Label:");
                ui.add_sized(
                    [260.0, 26.0],
                    egui::TextEdit::singleline(&mut app.plugin_draft_action_label),
                );
                ui.end_row();
                ui.label("URL Template:");
                ui.add_sized(
                    [420.0, 26.0],
                    egui::TextEdit::singleline(&mut app.plugin_draft_action_url),
                );
                ui.end_row();
            });

        ui.add_space(12.0);
        if theme::primary_button(
            ui,
            "Save & Enable Plugin",
            theme::PLAY_GREEN,
            Vec2::new(170.0, 32.0),
        )
        .clicked()
        {
            if !plugins::is_safe_http_url(&app.plugin_draft_action_url) {
                app.push_toast("URL template must start with https:// or http://", true);
                return;
            }
            let manifest = PluginManifest {
                id: app.plugin_draft_id.clone(),
                name: if app.plugin_draft_name.trim().is_empty() {
                    app.plugin_draft_id.clone()
                } else {
                    app.plugin_draft_name.clone()
                },
                version: "1.0.0".to_string(),
                author: "Local User".to_string(),
                description: app.plugin_draft_desc.clone(),
                permissions: vec!["library".to_string()],
                game_actions: vec![PluginAction {
                    label: app.plugin_draft_action_label.clone(),
                    kind: PluginActionKind::Url,
                    target: app.plugin_draft_action_url.clone(),
                    args: Vec::new(),
                    appids: Vec::new(),
                }],
                store_links: Vec::new(),
                quick_links: Vec::new(),
                launch_env: Vec::new(),
                launch_args_prefix: Vec::new(),
                theme_accent: None,
            };
            match plugins::write_plugin_manifest(&manifest) {
                Ok(path) => {
                    let clean_id = manifest.id.trim().to_lowercase();
                    app.reload_plugins();
                    if !app.is_external_plugin_enabled(&clean_id) {
                        app.toggle_external_plugin(&clean_id);
                    }
                    app.plugins_tab = 1;
                    app.push_toast(format!("Saved plugin to {}", path.display()), false);
                }
                Err(e) => app.push_toast(e, true),
            }
        }
    });
}

fn draw_theme_and_storage_tab(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    // Theme Studio
    theme::card_frame().show(ui, |ui| {
        ui.label(
            RichText::new("Theme Studio")
                .font(theme::font_bold(15.0))
                .color(Color32::WHITE),
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for &preset in ThemePreset::ALL {
                let active = app.settings.theme_preset == preset;
                let acc = theme::preset_accent(preset);
                let btn = egui::Button::new(
                    RichText::new(preset.label())
                        .color(if active {
                            Color32::WHITE
                        } else {
                            theme::TEXT_PRIMARY
                        })
                        .font(theme::font_medium(12.0)),
                )
                .fill(if active { acc } else { theme::BG_ELEVATED })
                .stroke(Stroke::new(1.0, acc))
                .corner_radius(CornerRadius::same(6));
                if ui.add(btn).clicked() {
                    let ctx = ui.ctx().clone();
                    app.set_theme_preset(&ctx, preset);
                }
            }
        });
        ui.add_space(8.0);
        if ui
            .checkbox(
                &mut app.settings.compact_library_rows,
                "Compact library sidebar rows",
            )
            .changed()
        {
            app.save_settings();
        }
        if ui
            .checkbox(
                &mut app.settings.show_media_player,
                "Show MPRIS media mini-player in bottom bar (Linux D-Bus)",
            )
            .changed()
        {
            app.save_settings();
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Custom accent hex:")
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
            );
            ui.add_sized(
                [100.0, 24.0],
                egui::TextEdit::singleline(&mut app.settings.custom_accent_hex)
                    .hint_text("#ff6b35"),
            );
            if theme::secondary_button(ui, "Apply").clicked() {
                let ctx = ui.ctx().clone();
                app.apply_active_theme(&ctx);
                app.save_settings();
            }
            if theme::secondary_button(ui, "Reset").clicked() {
                app.settings.custom_accent_hex.clear();
                let ctx = ui.ctx().clone();
                app.apply_active_theme(&ctx);
                app.save_settings();
            }
        });
    });

    ui.add_space(12.0);

    // Detected Linux gaming tools
    theme::card_frame().show(ui, |ui| {
        ui.label(
            RichText::new("Detected Linux Gaming Tools")
                .font(theme::font_bold(15.0))
                .color(Color32::WHITE),
        );
        ui.add_space(6.0);
        let tools = [
            ("mangohud", app.gaming_tools.mangohud.as_ref()),
            ("gamemoderun", app.gaming_tools.gamemoderun.as_ref()),
            ("gamescope", app.gaming_tools.gamescope.as_ref()),
            ("steamcmd", app.gaming_tools.steamcmd.as_ref()),
        ];
        ui.horizontal_wrapped(|ui| {
            for (name, path) in tools {
                let col = if path.is_some() {
                    theme::INGAME_GREEN
                } else {
                    theme::TEXT_MUTED
                };
                let label = if path.is_some() {
                    format!("{name}: found")
                } else {
                    format!("{name}: missing")
                };
                perm_badge(ui, &label, col);
            }
        });
    });

    ui.add_space(12.0);

    // Steam Storage Analyzer
    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Steam Storage Analyzer")
                    .font(theme::font_bold(15.0))
                    .color(Color32::WHITE),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::secondary_button(ui, "Scan Libraries").clicked() {
                    app.request_storage_scan();
                }
            });
        });
        ui.add_space(6.0);
        if app.storage_breakdown.is_empty() {
            ui.label(
                RichText::new("Click 'Scan Libraries' to calculate shadercache, compatdata, downloading, and workshop disk usage.")
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
            );
        } else {
            for row in &app.storage_breakdown {
                ui.label(
                    RichText::new(row.library_path.display().to_string())
                        .font(theme::font_mono(11.5))
                        .color(theme::ACCENT_BLUE_SOFT),
                );
                ui.horizontal_wrapped(|ui| {
                    storage_chip(ui, "ShaderCache", row.shadercache_bytes, &row.library_path.join("steamapps/shadercache"));
                    storage_chip(ui, "CompatData", row.compatdata_bytes, &row.library_path.join("steamapps/compatdata"));
                    storage_chip(ui, "Downloading", row.downloading_bytes, &row.library_path.join("steamapps/downloading"));
                    storage_chip(ui, "Workshop", row.workshop_bytes, &row.library_path.join("steamapps/workshop"));
                });
                ui.add_space(6.0);
            }
        }
    });
}

fn storage_chip(ui: &mut egui::Ui, label: &str, bytes: u64, dir: &std::path::Path) {
    if ui
        .add(
            egui::Button::new(
                RichText::new(format!("{label}: {}", format_bytes(bytes)))
                    .size(11.5)
                    .color(theme::TEXT_PRIMARY),
            )
            .fill(theme::BG_ELEVATED)
            .corner_radius(CornerRadius::same(5)),
        )
        .on_hover_text(format!("Open {}", dir.display()))
        .clicked()
        && dir.exists()
    {
        let _ = open::that(dir);
    }
}

fn perm_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(
            color.r(),
            color.g(),
            color.b(),
            28,
        ))
        .stroke(Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 85),
        ))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).color(color));
        });
}
