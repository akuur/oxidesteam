pub mod config;
pub mod downloads;
pub mod images;
pub mod local_steam;
pub mod mpris;
pub mod processes;
pub mod steam_cm;
pub mod web_api;

use crate::backend::downloads::{DownloadRequest, DownloadUpdate};
use crate::backend::steam_cm::{OwnedGameInfo, PendingGuard};
use crate::backend::web_api::SteamWebApi;
use crate::models::{
    AchievementStat, AppDepotInspection, AppSettings, ChatMessage, CmConnectionState, FriendEntry,
    GuardKind, LocalSteamInfo, LoginFlowState, NewsItem, PersonaStatus, ProtonDbSummary,
    SavedSession, SteamGridResult, StorageBreakdown, StoreAppDetails, StoreAppSummary,
    StoreFeatured,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use steam_vent::Connection;
use steamroom::auth::GuardType;
use steamroom::client::{LoggedIn, SteamClient};
use tokio::sync::{Mutex, mpsc};
use tokio::task::JoinHandle;

#[derive(Debug)]
pub enum BackendCommand {
    ScanLocal {
        override_root: Option<std::path::PathBuf>,
        extra_libraries: Vec<std::path::PathBuf>,
    },
    LoadStoreFeatured {
        country: String,
        language: String,
        force: bool,
    },
    SearchStore {
        term: String,
        country: String,
        language: String,
    },
    LoadAppDetails {
        appid: u32,
        country: String,
        language: String,
    },
    LoadAppNews {
        appid: u32,
        app_name: String,
        count: u32,
    },
    LoadNewsFeed {
        apps: Vec<(u32, String)>,
    },
    ConnectAnonymous,
    StartQrLogin {
        remember: bool,
    },
    CancelLoginFlow,
    StartPasswordLogin {
        account: String,
        password: String,
        remember: bool,
    },
    SubmitGuardCode {
        code: String,
        kind: GuardKind,
    },
    ResumeSavedSession {
        session: SavedSession,
    },
    SignOut,
    SyncOwnedGames,
    SetPersonaStatus(PersonaStatus),
    SendChatMessage {
        friend_steam_id: u64,
        text: String,
    },
    LoadChatHistory {
        friend_steam_id: u64,
        friend_name: String,
        my_name: String,
    },
    InspectAppDepots {
        appid: u32,
    },
    StartDepotDownload(DownloadRequest),
    CancelDownload {
        id: u64,
    },
    LoadProtonDb {
        appid: u32,
    },
    LoadAchievements {
        appid: u32,
    },
    SearchSteamGridDb {
        appid: u32,
        api_key: String,
    },
    ScanStorage {
        libraries: Vec<std::path::PathBuf>,
    },
    SaveSettings(Box<AppSettings>),
}

#[derive(Debug)]
pub enum BackendEvent {
    LocalScanned(LocalSteamInfo),
    StoreFeaturedLoaded(Result<StoreFeatured, String>),
    StoreSearchLoaded(Result<(String, Vec<StoreAppSummary>), String>),
    AppDetailsLoaded(u32, Box<Result<StoreAppDetails, String>>),
    AppNewsLoaded(u32, Result<Vec<NewsItem>, String>),
    NewsFeedLoaded(Result<Vec<NewsItem>, String>),
    CmStateChanged(CmConnectionState),
    LoginStateChanged(LoginFlowState),
    OwnedGamesLoaded(Result<Vec<OwnedGameInfo>, String>),
    FriendsUpdated(Vec<FriendEntry>),
    SelfPersonaUpdated {
        name: String,
        status: Option<PersonaStatus>,
    },
    IncomingChatMessage(ChatMessage),
    ChatHistoryLoaded {
        friend_steam_id: u64,
        result: Result<Vec<ChatMessage>, String>,
    },
    AppDepotsInspected {
        appid: u32,
        result: Result<AppDepotInspection, String>,
    },
    DownloadUpdated(DownloadUpdate),
    ProtonDbLoaded(u32, Result<Option<ProtonDbSummary>, String>),
    AchievementsLoaded(u32, Result<Vec<AchievementStat>, String>),
    SteamGridResultsLoaded(u32, Result<Vec<SteamGridResult>, String>),
    StorageScanned(Vec<StorageBreakdown>),
    Toast {
        message: String,
        is_error: bool,
    },
}

#[derive(Clone)]
pub struct BackendHandle {
    cmd_tx: mpsc::UnboundedSender<BackendCommand>,
}

impl BackendHandle {
    pub fn send(&self, cmd: BackendCommand) {
        let _ = self.cmd_tx.send(cmd);
    }
}

struct ActiveSession {
    room_client: Arc<Mutex<SteamClient<LoggedIn>>>,
    vent_conn: Option<Connection>,
    is_anonymous: bool,
    social_tasks: Vec<JoinHandle<()>>,
}

impl ActiveSession {
    fn abort_tasks(&mut self) {
        for h in self.social_tasks.drain(..) {
            h.abort();
        }
    }
}

pub fn spawn_backend(
    rt: &tokio::runtime::Handle,
    ctx: egui::Context,
) -> (BackendHandle, mpsc::UnboundedReceiver<BackendEvent>) {
    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<BackendCommand>();
    let (evt_tx, evt_rx) = mpsc::unbounded_channel::<BackendEvent>();

    let emit_ctx = ctx.clone();
    let emit = Arc::new(move |evt: BackendEvent| {
        let _ = evt_tx.send(evt);
        emit_ctx.request_repaint();
    });

    rt.spawn(async move {
        let web_api = match SteamWebApi::new() {
            Ok(w) => Arc::new(w),
            Err(e) => {
                emit(BackendEvent::Toast {
                    message: e,
                    is_error: true,
                });
                return;
            }
        };

        let active_session: Arc<Mutex<Option<ActiveSession>>> = Arc::new(Mutex::new(None));
        let pending_guard: Arc<Mutex<Option<(String, bool, PendingGuard)>>> =
            Arc::new(Mutex::new(None));
        let login_task: Arc<Mutex<Option<JoinHandle<()>>>> = Arc::new(Mutex::new(None));
        let cancel_flags: Arc<Mutex<HashMap<u64, Arc<AtomicBool>>>> =
            Arc::new(Mutex::new(HashMap::new()));

        while let Some(cmd) = cmd_rx.recv().await {
            match cmd {
                BackendCommand::ScanLocal {
                    override_root,
                    extra_libraries,
                } => {
                    let emit = emit.clone();
                    tokio::task::spawn_blocking(move || {
                        let info = local_steam::scan_local_steam(
                            override_root.as_deref(),
                            &extra_libraries,
                        );
                        emit(BackendEvent::LocalScanned(info));
                    });
                }
                BackendCommand::LoadStoreFeatured {
                    country,
                    language,
                    force,
                } => {
                    let api = web_api.clone();
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        let res = api.fetch_featured(&country, &language, force).await;
                        emit(BackendEvent::StoreFeaturedLoaded(res));
                    });
                }
                BackendCommand::SearchStore {
                    term,
                    country,
                    language,
                } => {
                    let api = web_api.clone();
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        let res = api
                            .search_store(&term, &country, &language)
                            .await
                            .map(|items| (term, items));
                        emit(BackendEvent::StoreSearchLoaded(res));
                    });
                }
                BackendCommand::LoadAppDetails {
                    appid,
                    country,
                    language,
                } => {
                    let api = web_api.clone();
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        let res = api.fetch_app_details(appid, &country, &language).await;
                        emit(BackendEvent::AppDetailsLoaded(appid, Box::new(res)));
                    });
                }
                BackendCommand::LoadAppNews {
                    appid,
                    app_name,
                    count,
                } => {
                    let api = web_api.clone();
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        let res = api.fetch_app_news(appid, &app_name, count).await;
                        emit(BackendEvent::AppNewsLoaded(appid, res));
                    });
                }
                BackendCommand::LoadNewsFeed { apps } => {
                    let api = web_api.clone();
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        let mut all = Vec::new();
                        let mut first_err = None;
                        for (appid, name) in apps.into_iter().take(10) {
                            match api.fetch_app_news(appid, &name, 4).await {
                                Ok(mut items) => all.append(&mut items),
                                Err(e) => {
                                    if first_err.is_none() {
                                        first_err = Some(e);
                                    }
                                }
                            }
                        }
                        all.sort_by_key(|a| std::cmp::Reverse(a.date));
                        if all.is_empty()
                            && let Some(e) = first_err
                        {
                            emit(BackendEvent::NewsFeedLoaded(Err(e)));
                        } else {
                            emit(BackendEvent::NewsFeedLoaded(Ok(all)));
                        }
                    });
                }
                BackendCommand::ConnectAnonymous => {
                    let sess = active_session.clone();
                    let emit = emit.clone();
                    emit(BackendEvent::CmStateChanged(CmConnectionState::Connecting));
                    tokio::spawn(async move {
                        match steam_cm::connect_anonymous().await {
                            Ok((server_count, steam_id, room_client, vent_conn)) => {
                                let mut lock = sess.lock().await;
                                if let Some(mut old) = lock.take() {
                                    old.abort_tasks();
                                }
                                *lock = Some(ActiveSession {
                                    room_client,
                                    vent_conn: Some(vent_conn),
                                    is_anonymous: true,
                                    social_tasks: Vec::new(),
                                });
                                emit(BackendEvent::CmStateChanged(CmConnectionState::Anonymous {
                                    server_count,
                                    steam_id,
                                }));
                                emit(BackendEvent::Toast {
                                    message: format!(
                                        "Connected anonymously to Steam CM ({server_count} servers discovered)"
                                    ),
                                    is_error: false,
                                });
                            }
                            Err(e) => {
                                emit(BackendEvent::CmStateChanged(CmConnectionState::Error(
                                    e.clone(),
                                )));
                                emit(BackendEvent::Toast {
                                    message: e,
                                    is_error: true,
                                });
                            }
                        }
                    });
                }
                BackendCommand::CancelLoginFlow => {
                    if let Some(h) = login_task.lock().await.take() {
                        h.abort();
                    }
                    *pending_guard.lock().await = None;
                    emit(BackendEvent::LoginStateChanged(LoginFlowState::Idle));
                }
                BackendCommand::StartQrLogin { remember } => {
                    if let Some(h) = login_task.lock().await.take() {
                        h.abort();
                    }
                    *pending_guard.lock().await = None;
                    let sess = active_session.clone();
                    let emit = emit.clone();
                    emit(BackendEvent::LoginStateChanged(LoginFlowState::Working(
                        "Requesting QR session from Steam…".to_string(),
                    )));
                    let handle = tokio::spawn(async move {
                        let qr_flow = match steam_cm::start_qr_login().await {
                            Ok(f) => f,
                            Err(e) => {
                                emit(BackendEvent::LoginStateChanged(LoginFlowState::Failed(e)));
                                return;
                            }
                        };
                        let url = qr_flow.challenge_url().to_string();
                        emit(BackendEvent::LoginStateChanged(LoginFlowState::QrReady {
                            url,
                            status: "Scan this code with the Steam Mobile app to sign in".to_string(),
                        }));
                        let approved = match qr_flow.wait_for_scan().await {
                            Ok(a) => a,
                            Err(e) => {
                                emit(BackendEvent::LoginStateChanged(LoginFlowState::Failed(
                                    format!("QR login failed or expired: {e}"),
                                )));
                                return;
                            }
                        };
                        emit(BackendEvent::LoginStateChanged(LoginFlowState::Working(
                            "Completing Steam session…".to_string(),
                        )));
                        finish_authenticated_login(approved, "", remember, sess, emit).await;
                    });
                    *login_task.lock().await = Some(handle);
                }
                BackendCommand::StartPasswordLogin {
                    account,
                    password,
                    remember,
                } => {
                    if let Some(h) = login_task.lock().await.take() {
                        h.abort();
                    }
                    *pending_guard.lock().await = None;
                    let sess = active_session.clone();
                    let pending = pending_guard.clone();
                    let emit = emit.clone();
                    emit(BackendEvent::LoginStateChanged(LoginFlowState::Working(
                        "Encrypting credentials & contacting Steam…".to_string(),
                    )));
                    let handle = tokio::spawn(async move {
                        match steam_cm::start_password_login(&account, &password).await {
                            Ok(Ok(approved)) => {
                                finish_authenticated_login(approved, &account, remember, sess, emit)
                                    .await;
                            }
                            Ok(Err(PendingGuard::Code(challenge))) => {
                                let kinds = challenge.allowed_kinds();
                                let allow_device = kinds.contains(&GuardType::DeviceCode);
                                let allow_email = kinds.contains(&GuardType::EmailCode);
                                let default_kind = if allow_device {
                                    Some(GuardKind::DeviceCode)
                                } else if allow_email {
                                    Some(GuardKind::EmailCode)
                                } else {
                                    None
                                };
                                *pending.lock().await =
                                    Some((account, remember, PendingGuard::Code(challenge)));
                                emit(BackendEvent::LoginStateChanged(
                                    LoginFlowState::NeedsGuardCode {
                                        kind: default_kind,
                                        allow_device,
                                        allow_email,
                                        message: if allow_device {
                                            "Enter your 5-character Steam Guard Mobile Authenticator code"
                                                .to_string()
                                        } else {
                                            "Enter the Steam Guard code sent to your email".to_string()
                                        },
                                    },
                                ));
                            }
                            Ok(Err(PendingGuard::Mobile(challenge))) => {
                                emit(BackendEvent::LoginStateChanged(
                                    LoginFlowState::NeedsMobileConfirm {
                                        message: "Approve the sign-in request in your Steam Mobile app…"
                                            .to_string(),
                                    },
                                ));
                                match challenge.wait_for_confirmation().await {
                                    Ok(approved) => {
                                        finish_authenticated_login(
                                            approved, &account, remember, sess, emit,
                                        )
                                        .await;
                                    }
                                    Err(e) => {
                                        emit(BackendEvent::LoginStateChanged(
                                            LoginFlowState::Failed(format!(
                                                "Mobile confirmation failed: {e}"
                                            )),
                                        ));
                                    }
                                }
                            }
                            Err(e) => {
                                emit(BackendEvent::LoginStateChanged(LoginFlowState::Failed(e)));
                            }
                        }
                    });
                    *login_task.lock().await = Some(handle);
                }
                BackendCommand::SubmitGuardCode { code, kind } => {
                    let pending_opt = pending_guard.lock().await.take();
                    let Some((account, remember, PendingGuard::Code(challenge))) = pending_opt else {
                        emit(BackendEvent::LoginStateChanged(LoginFlowState::Failed(
                            "No active Steam Guard challenge. Please sign in again.".to_string(),
                        )));
                        continue;
                    };
                    let sess = active_session.clone();
                    let pending = pending_guard.clone();
                    let emit = emit.clone();
                    emit(BackendEvent::LoginStateChanged(LoginFlowState::Working(
                        "Verifying Steam Guard code…".to_string(),
                    )));
                    tokio::spawn(async move {
                        let sr_kind = steam_cm::guard_kind_to_steamroom(kind);
                        match challenge.submit_code(code.trim(), sr_kind).await {
                            Ok(approved) => {
                                finish_authenticated_login(approved, &account, remember, sess, emit)
                                    .await;
                            }
                            Err((returned_challenge, err)) => {
                                let kinds = returned_challenge.allowed_kinds();
                                let allow_device = kinds.contains(&GuardType::DeviceCode);
                                let allow_email = kinds.contains(&GuardType::EmailCode);
                                *pending.lock().await = Some((
                                    account,
                                    remember,
                                    PendingGuard::Code(returned_challenge),
                                ));
                                emit(BackendEvent::LoginStateChanged(
                                    LoginFlowState::NeedsGuardCode {
                                        kind: Some(kind),
                                        allow_device,
                                        allow_email,
                                        message: format!("Code rejected: {err}. Try again."),
                                    },
                                ));
                            }
                        }
                    });
                }
                BackendCommand::ResumeSavedSession { session } => {
                    let sess = active_session.clone();
                    let emit = emit.clone();
                    emit(BackendEvent::CmStateChanged(CmConnectionState::Connecting));
                    tokio::spawn(async move {
                        match steam_cm::connect_with_refresh_token(&session).await {
                            Ok(auth) => {
                                install_authenticated_session(auth, false, sess, emit).await;
                            }
                            Err(e) => {
                                config::clear_session();
                                emit(BackendEvent::CmStateChanged(CmConnectionState::Disconnected));
                                emit(BackendEvent::Toast {
                                    message: format!("Saved Steam session expired: {e}"),
                                    is_error: true,
                                });
                            }
                        }
                    });
                }
                BackendCommand::SignOut => {
                    config::clear_session();
                    let mut lock = active_session.lock().await;
                    if let Some(mut old) = lock.take() {
                        old.abort_tasks();
                    }
                    emit(BackendEvent::CmStateChanged(CmConnectionState::Disconnected));
                    emit(BackendEvent::FriendsUpdated(Vec::new()));
                    emit(BackendEvent::LoginStateChanged(LoginFlowState::Idle));
                    emit(BackendEvent::Toast {
                        message: "Signed out of Steam".to_string(),
                        is_error: false,
                    });
                }
                BackendCommand::SyncOwnedGames => {
                    let conn_opt = {
                        let lock = active_session.lock().await;
                        lock.as_ref()
                            .filter(|s| !s.is_anonymous)
                            .and_then(|s| s.vent_conn.clone())
                    };
                    let Some(conn) = conn_opt else {
                        emit(BackendEvent::Toast {
                            message: "Sign in to sync your owned Steam games".to_string(),
                            is_error: true,
                        });
                        continue;
                    };
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        let res = steam_cm::fetch_owned_games(&conn).await;
                        emit(BackendEvent::OwnedGamesLoaded(res));
                    });
                }
                BackendCommand::SetPersonaStatus(status) => {
                    let conn_opt = {
                        let lock = active_session.lock().await;
                        lock.as_ref()
                            .filter(|s| !s.is_anonymous)
                            .and_then(|s| s.vent_conn.clone())
                    };
                    if let Some(conn) = conn_opt {
                        let emit = emit.clone();
                        tokio::spawn(async move {
                            if let Err(e) = steam_cm::set_persona_status(&conn, status).await {
                                emit(BackendEvent::Toast {
                                    message: e,
                                    is_error: true,
                                });
                            }
                        });
                    }
                }
                BackendCommand::SendChatMessage {
                    friend_steam_id,
                    text,
                } => {
                    let conn_opt = {
                        let lock = active_session.lock().await;
                        lock.as_ref()
                            .filter(|s| !s.is_anonymous)
                            .and_then(|s| s.vent_conn.clone())
                    };
                    let Some(conn) = conn_opt else {
                        emit(BackendEvent::Toast {
                            message: "Sign in to send Steam chat messages".to_string(),
                            is_error: true,
                        });
                        continue;
                    };
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        if let Err(e) =
                            steam_cm::send_friend_message(&conn, friend_steam_id, &text).await
                        {
                            emit(BackendEvent::Toast {
                                message: e,
                                is_error: true,
                            });
                        }
                    });
                }
                BackendCommand::LoadChatHistory {
                    friend_steam_id,
                    friend_name,
                    my_name,
                } => {
                    let conn_opt = {
                        let lock = active_session.lock().await;
                        lock.as_ref()
                            .filter(|s| !s.is_anonymous)
                            .and_then(|s| s.vent_conn.clone())
                    };
                    let Some(conn) = conn_opt else {
                        continue;
                    };
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        let result = steam_cm::fetch_chat_history(
                            &conn,
                            friend_steam_id,
                            &friend_name,
                            &my_name,
                        )
                        .await;
                        emit(BackendEvent::ChatHistoryLoaded {
                            friend_steam_id,
                            result,
                        });
                    });
                }
                BackendCommand::InspectAppDepots { appid } => {
                    let sess = active_session.clone();
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        // Reuse existing CM session if available, else auto-connect anonymously!
                        let client_opt = {
                            let lock = sess.lock().await;
                            lock.as_ref().map(|s| s.room_client.clone())
                        };
                        let room_client = match client_opt {
                            Some(c) => c,
                            None => {
                                emit(BackendEvent::CmStateChanged(CmConnectionState::Connecting));
                                match steam_cm::connect_anonymous().await {
                                    Ok((server_count, steam_id, c, vent_conn)) => {
                                        *sess.lock().await = Some(ActiveSession {
                                            room_client: c.clone(),
                                            vent_conn: Some(vent_conn),
                                            is_anonymous: true,
                                            social_tasks: Vec::new(),
                                        });
                                        emit(BackendEvent::CmStateChanged(
                                            CmConnectionState::Anonymous {
                                                server_count,
                                                steam_id,
                                            },
                                        ));
                                        c
                                    }
                                    Err(e) => {
                                        emit(BackendEvent::CmStateChanged(
                                            CmConnectionState::Error(e.clone()),
                                        ));
                                        emit(BackendEvent::AppDepotsInspected {
                                            appid,
                                            result: Err(e),
                                        });
                                        return;
                                    }
                                }
                            }
                        };
                        let result = steam_cm::inspect_app_depots(room_client, appid).await;
                        emit(BackendEvent::AppDepotsInspected { appid, result });
                    });
                }
                BackendCommand::StartDepotDownload(req) => {
                    let sess = active_session.clone();
                    let flags = cancel_flags.clone();
                    let emit = emit.clone();
                    let flag = Arc::new(AtomicBool::new(false));
                    flags.lock().await.insert(req.id, flag.clone());

                    tokio::spawn(async move {
                        let client_opt = {
                            let lock = sess.lock().await;
                            lock.as_ref().map(|s| s.room_client.clone())
                        };
                        let room_client = match client_opt {
                            Some(c) => c,
                            None => match steam_cm::connect_anonymous().await {
                                Ok((server_count, steam_id, c, vent_conn)) => {
                                    *sess.lock().await = Some(ActiveSession {
                                        room_client: c.clone(),
                                        vent_conn: Some(vent_conn),
                                        is_anonymous: true,
                                        social_tasks: Vec::new(),
                                    });
                                    emit(BackendEvent::CmStateChanged(
                                        CmConnectionState::Anonymous {
                                            server_count,
                                            steam_id,
                                        },
                                    ));
                                    c
                                }
                                Err(e) => {
                                    emit(BackendEvent::DownloadUpdated(DownloadUpdate {
                                        id: req.id,
                                        status: crate::models::DownloadStatus::Failed(e.clone()),
                                        bytes_downloaded: 0,
                                        total_bytes: 0,
                                        files_completed: 0,
                                        total_files: 0,
                                        speed_bps: 0.0,
                                        current_file: String::new(),
                                        error: Some(e),
                                        manifest_id: req.manifest_id,
                                    }));
                                    return;
                                }
                            },
                        };

                        let emit_cb = emit.clone();
                        downloads::run_depot_download(room_client, req, flag, move |upd| {
                            emit_cb(BackendEvent::DownloadUpdated(upd));
                        })
                        .await;
                    });
                }
                BackendCommand::CancelDownload { id } => {
                    if let Some(flag) = cancel_flags.lock().await.get(&id) {
                        flag.store(true, Ordering::Relaxed);
                    }
                }
                BackendCommand::LoadProtonDb { appid } => {
                    let api = web_api.clone();
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        let res = api.fetch_protondb_summary(appid).await;
                        emit(BackendEvent::ProtonDbLoaded(appid, res));
                    });
                }
                BackendCommand::LoadAchievements { appid } => {
                    let api = web_api.clone();
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        let res = api.fetch_global_achievements(appid).await;
                        emit(BackendEvent::AchievementsLoaded(appid, res));
                    });
                }
                BackendCommand::SearchSteamGridDb { appid, api_key } => {
                    let api = web_api.clone();
                    let emit = emit.clone();
                    tokio::spawn(async move {
                        let res = api.search_steamgriddb_grids(&api_key, appid).await;
                        emit(BackendEvent::SteamGridResultsLoaded(appid, res));
                    });
                }
                BackendCommand::ScanStorage { libraries } => {
                    let emit = emit.clone();
                    tokio::task::spawn_blocking(move || {
                        let rows = processes::scan_steam_storage(&libraries);
                        emit(BackendEvent::StorageScanned(rows));
                    });
                }
                BackendCommand::SaveSettings(settings) => {
                    if let Err(e) = config::save_settings(&settings) {
                        emit(BackendEvent::Toast {
                            message: e,
                            is_error: true,
                        });
                    }
                }
            }
        }
    });

    (BackendHandle { cmd_tx }, evt_rx)
}

async fn finish_authenticated_login(
    approved: steamroom_client::login::ApprovedAuth,
    fallback_account: &str,
    remember: bool,
    sess: Arc<Mutex<Option<ActiveSession>>>,
    emit: Arc<dyn Fn(BackendEvent) + Send + Sync>,
) {
    match steam_cm::finalize_approved_auth(approved, fallback_account).await {
        Ok(auth) => {
            install_authenticated_session(auth, remember, sess, emit).await;
        }
        Err(e) => {
            emit(BackendEvent::LoginStateChanged(LoginFlowState::Failed(e)));
        }
    }
}

async fn install_authenticated_session(
    auth: steam_cm::AuthSessionResult,
    save_token: bool,
    sess: Arc<Mutex<Option<ActiveSession>>>,
    emit: Arc<dyn Fn(BackendEvent) + Send + Sync>,
) {
    if save_token {
        let _ = config::save_session(&SavedSession {
            account_name: auth.account_name.clone(),
            refresh_token: auth.refresh_token.clone(),
            steam_id: auth.steam_id,
        });
    }

    let vent_conn = auth.vent_conn.clone();
    let emit_friends = emit.clone();
    let emit_self = emit.clone();
    let emit_chat = emit.clone();

    let mut social_tasks = steam_cm::spawn_social_listeners(
        vent_conn.clone(),
        move |list| emit_friends(BackendEvent::FriendsUpdated(list)),
        move |name, status| emit_self(BackendEvent::SelfPersonaUpdated { name, status }),
    );
    social_tasks.push(steam_cm::spawn_chat_listener(
        vent_conn.clone(),
        move |msg| {
            emit_chat(BackendEvent::IncomingChatMessage(msg));
        },
    ));

    // Announce online status so Steam sends friends list + persona updates
    let _ = steam_cm::set_persona_status(&vent_conn, PersonaStatus::Online).await;

    let account_name = auth.account_name.clone();
    let steam_id = auth.steam_id;
    let server_count = auth.server_count;
    // Fetch the user's public Steam IGN (persona name) & avatar hash immediately.
    let (fetched_name, avatar_hash) = steam_cm::fetch_own_profile(&vent_conn, steam_id).await;
    let display_name = fetched_name.unwrap_or_else(|| account_name.clone());

    {
        let mut lock = sess.lock().await;
        if let Some(mut old) = lock.take() {
            old.abort_tasks();
        }
        *lock = Some(ActiveSession {
            room_client: auth.room_client,
            vent_conn: Some(vent_conn.clone()),
            is_anonymous: false,
            social_tasks,
        });
    }

    emit(BackendEvent::CmStateChanged(CmConnectionState::SignedIn {
        server_count,
        steam_id,
        account_name: account_name.clone(),
        persona_name: display_name.clone(),
        avatar_hash,
    }));
    emit(BackendEvent::LoginStateChanged(LoginFlowState::Success {
        account_name: display_name.clone(),
        steam_id,
    }));
    emit(BackendEvent::Toast {
        message: format!("Signed in as {display_name}"),
        is_error: false,
    });

    // Automatically sync owned games right after sign-in!
    let emit_games = emit.clone();
    tokio::spawn(async move {
        let res = steam_cm::fetch_owned_games(&vent_conn).await;
        emit_games(BackendEvent::OwnedGamesLoaded(res));
    });
}
