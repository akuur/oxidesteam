use crate::app::OxideSteamApp;
use crate::backend::BackendCommand;
use crate::backend::images::qr_to_color_image;
use crate::models::{CmConnectionState, GuardKind, LoginFlowState};
use crate::theme;
use crate::ui::icons;
use egui::{Color32, CornerRadius, Margin, RichText, Sense, Stroke, TextureOptions, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoginTab {
    #[default]
    Qr,
    Credentials,
    Anonymous,
}

pub fn draw_modal(app: &mut OxideSteamApp, ctx: &egui::Context) {
    if !app.show_login_modal {
        return;
    }

    let modal = egui::Modal::new(egui::Id::unique("steam_login_modal")).frame(
        egui::Frame::new()
            .fill(Color32::from_rgb(0x16, 0x1e, 0x2a))
            .stroke(Stroke::new(1.0, theme::BORDER_ACCENT))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(24)),
    );

    let resp = modal.show(ctx, |ui| {
        ui.set_width(430.0);

        ui.horizontal(|ui| {
            ui.heading(
                RichText::new("Sign In to Steam")
                    .size(20.0)
                    .strong()
                    .color(Color32::WHITE),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (xr, xresp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                icons::draw_close_x(
                    ui.painter(),
                    xr.center(),
                    5.0,
                    if xresp.hovered() {
                        Color32::WHITE
                    } else {
                        theme::TEXT_MUTED
                    },
                );
                if xresp.clicked() {
                    app.show_login_modal = false;
                }
            });
        });

        // Show active signed-in summary if already authenticated
        if let CmConnectionState::SignedIn {
            persona_name,
            steam_id,
            server_count,
            ..
        } = app.cm_state.clone()
        {
            ui.add_space(10.0);
            theme::card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(format!("Signed in as {persona_name}"))
                        .strong()
                        .color(theme::ONLINE_CYAN),
                );
                ui.label(
                    RichText::new(format!(
                        "SteamID64: {steam_id} · CM servers: {server_count}"
                    ))
                    .size(11.5)
                    .color(theme::TEXT_MUTED),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if theme::secondary_button(ui, "Sync Owned Games").clicked() {
                        app.backend.send(BackendCommand::SyncOwnedGames);
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Sign Out").color(Color32::WHITE))
                                .fill(theme::DANGER_RED)
                                .corner_radius(CornerRadius::same(6)),
                        )
                        .clicked()
                    {
                        app.backend.send(BackendCommand::SignOut);
                        app.qr_texture = None;
                        app.qr_url_cached.clear();
                    }
                });
            });
            return;
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            for (tab, label) in [
                (LoginTab::Qr, "QR Code"),
                (LoginTab::Credentials, "Password"),
                (LoginTab::Anonymous, "Anonymous CM"),
            ] {
                let active = app.login_tab == tab;
                if ui
                    .add(
                        egui::Button::new(RichText::new(label).size(12.5).strong().color(
                            if active {
                                Color32::WHITE
                            } else {
                                theme::TEXT_SECONDARY
                            },
                        ))
                        .fill(if active {
                            theme::ACCENT_BLUE
                        } else {
                            theme::BG_CARD
                        })
                        .corner_radius(CornerRadius::same(6)),
                    )
                    .clicked()
                {
                    app.login_tab = tab;
                }
            }
        });

        ui.separator();
        ui.add_space(6.0);

        match app.login_tab {
            LoginTab::Qr => draw_qr_tab(app, ui),
            LoginTab::Credentials => draw_credentials_tab(app, ui),
            LoginTab::Anonymous => draw_anonymous_tab(app, ui),
        }

        // Status feedback bar
        match app.login_state.clone() {
            LoginFlowState::Working(msg) => {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(msg).color(theme::ACCENT_BLUE_SOFT));
                });
            }
            LoginFlowState::NeedsMobileConfirm { message } => {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(message).color(theme::WARN_AMBER));
                });
            }
            LoginFlowState::Failed(err) => {
                ui.add_space(10.0);
                ui.label(RichText::new(err).size(12.0).color(theme::DANGER_RED));
            }
            LoginFlowState::Success { account_name, .. } => {
                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!("Welcome, {account_name}!"))
                        .color(theme::INGAME_GREEN)
                        .strong(),
                );
            }
            _ => {}
        }
    });

    if resp.should_close() {
        app.show_login_modal = false;
    }
}

fn draw_qr_tab(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    ui.vertical_centered(|ui| {
        if let LoginFlowState::QrReady { url, status } = &app.login_state.clone() {
            if app.qr_url_cached != *url
                && let Some(color_img) = qr_to_color_image(url, 6)
            {
                app.qr_texture = Some(ui.ctx().load_texture(
                    "steam_qr_login",
                    color_img,
                    TextureOptions::NEAREST,
                ));
                app.qr_url_cached = url.clone();
            }
            if let Some(tex) = &app.qr_texture {
                let sz = Vec2::splat(220.0);
                let (rect, _) = ui.allocate_exact_size(sz, egui::Sense::hover());
                ui.painter().image(
                    tex.id(),
                    rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            ui.add_space(8.0);
            ui.label(RichText::new(status).size(12.0).color(theme::TEXT_SECONDARY));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if theme::secondary_button(ui, "Regenerate QR").clicked() {
                    app.qr_texture = None;
                    app.qr_url_cached.clear();
                    app.backend.send(BackendCommand::StartQrLogin {
                        remember: app.settings.remember_login,
                    });
                }
                if theme::secondary_button(ui, "Cancel").clicked() {
                    app.backend.send(BackendCommand::CancelLoginFlow);
                }
            });
        } else {
            ui.add_space(8.0);
            ui.label(
                RichText::new("Sign in with the Steam Mobile App using a scannable QR code — your password never enters OxideSteam.")
                    .size(12.5)
                    .color(theme::TEXT_SECONDARY),
            );
            ui.add_space(8.0);
            ui.checkbox(
                &mut app.settings.remember_login,
                "Remember session token locally (chmod 0600)",
            );
            ui.add_space(10.0);
            if theme::primary_button(
                ui,
                "Generate Steam QR Code",
                theme::ACCENT_BLUE,
                Vec2::new(220.0, 38.0),
            )
            .clicked()
            {
                app.save_settings();
                app.backend.send(BackendCommand::StartQrLogin {
                    remember: app.settings.remember_login,
                });
            }
        }
    });
}

fn draw_credentials_tab(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    if let LoginFlowState::NeedsGuardCode {
        allow_device,
        allow_email,
        message,
        kind,
    } = app.login_state.clone()
    {
        ui.label(RichText::new(message).size(12.5).color(theme::WARN_AMBER));
        ui.add_space(8.0);
        if allow_device && allow_email {
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut app.login_guard_kind,
                    GuardKind::DeviceCode,
                    "Mobile Code",
                );
                ui.selectable_value(
                    &mut app.login_guard_kind,
                    GuardKind::EmailCode,
                    "Email Code",
                );
            });
        } else if let Some(k) = kind {
            app.login_guard_kind = k;
        }
        ui.add_space(4.0);
        ui.add_sized(
            [ui.available_width(), 32.0],
            egui::TextEdit::singleline(&mut app.login_guard_code)
                .hint_text("5-character Steam Guard code"),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if theme::primary_button(
                ui,
                "Verify Code",
                theme::ACCENT_BLUE,
                Vec2::new(130.0, 34.0),
            )
            .clicked()
                && !app.login_guard_code.trim().is_empty()
            {
                let code = std::mem::take(&mut app.login_guard_code);
                app.backend.send(BackendCommand::SubmitGuardCode {
                    code,
                    kind: app.login_guard_kind,
                });
            }
            if theme::secondary_button(ui, "Cancel").clicked() {
                app.backend.send(BackendCommand::CancelLoginFlow);
            }
        });
        return;
    }

    ui.label(
        RichText::new("Steam Account Name")
            .size(12.0)
            .color(theme::TEXT_SECONDARY),
    );
    ui.add_sized(
        [ui.available_width(), 30.0],
        egui::TextEdit::singleline(&mut app.login_username).hint_text("username"),
    );
    ui.add_space(6.0);
    ui.label(
        RichText::new("Password")
            .size(12.0)
            .color(theme::TEXT_SECONDARY),
    );
    ui.add_sized(
        [ui.available_width(), 30.0],
        egui::TextEdit::singleline(&mut app.login_password)
            .password(true)
            .hint_text("••••••••"),
    );
    ui.add_space(6.0);
    ui.checkbox(
        &mut app.settings.remember_login,
        "Remember session token locally (chmod 0600)",
    );
    ui.label(
        RichText::new(
            "Password is RSA-encrypted directly to Valve's Steam CM servers and never stored.",
        )
        .size(11.0)
        .color(theme::TEXT_MUTED),
    );
    ui.add_space(10.0);
    if theme::primary_button(
        ui,
        "Sign In",
        theme::ACCENT_BLUE,
        Vec2::new(ui.available_width(), 36.0),
    )
    .clicked()
    {
        if app.login_username.trim().is_empty() || app.login_password.is_empty() {
            app.login_state =
                LoginFlowState::Failed("Enter both username and password".to_string());
        } else {
            app.save_settings();
            let account = app.login_username.trim().to_string();
            let password = std::mem::take(&mut app.login_password);
            app.backend.send(BackendCommand::StartPasswordLogin {
                account,
                password,
                remember: app.settings.remember_login,
            });
        }
    }
}

fn draw_anonymous_tab(app: &mut OxideSteamApp, ui: &mut egui::Ui) {
    ui.label(
        RichText::new(
            "Connect directly to Valve's Steam CM network without signing in. Great for inspecting public app manifests, branches, build IDs, and depots.",
        )
        .size(12.5)
        .color(theme::TEXT_SECONDARY),
    );
    ui.add_space(12.0);
    if theme::primary_button(
        ui,
        "Connect Anonymously to Steam CM",
        theme::PLAY_GREEN,
        Vec2::new(ui.available_width(), 38.0),
    )
    .clicked()
    {
        app.backend.send(BackendCommand::ConnectAnonymous);
        app.show_login_modal = false;
    }
}
