use crate::backend::downloads::{DownloadRequest, make_task};
use crate::backend::images::ImageCache;
use crate::backend::steam_cm::OwnedGameInfo;
use crate::backend::{
    BackendCommand, BackendEvent, BackendHandle, config, local_steam, spawn_backend,
};
use crate::models::{
    AppDepotInspection, AppSettings, ChatMessage, CmConnectionState, DownloadTask, FriendEntry,
    GameEntry, GuardKind, LibraryFilter, LibrarySort, LibraryViewMode, LocalSteamInfo,
    LoginFlowState, NavTab, NewsItem, PersonaStatus, StoreAppDetails, StoreAppSummary,
    StoreFeatured, Toast,
};
use crate::theme;
use crate::ui;
use crate::ui::login::LoginTab;
use crate::ui::store::StoreCategory;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavLocation {
    pub tab: NavTab,
    pub library_mode: LibraryViewMode,
    pub selected_game: Option<u32>,
    pub selected_store: Option<u32>,
}

pub struct OxideSteamApp {
    pub backend: BackendHandle,
    event_rx: mpsc::UnboundedReceiver<BackendEvent>,
    pub images: ImageCache,
    pub brand_logo: Option<egui::TextureHandle>,
    pub brand_logo_lg: Option<egui::TextureHandle>,

    pub settings: AppSettings,
    pub settings_dl_dir_buf: String,
    pub active_tab: NavTab,

    // Real Steam back/forward history stack
    pub nav_history: Vec<NavLocation>,
    pub nav_index: usize,

    // Library state
    pub local_info: LocalSteamInfo,
    pub owned_games: Vec<OwnedGameInfo>,
    pub games: Vec<GameEntry>,
    pub library_search: String,
    pub library_filter: LibraryFilter,
    pub library_sort: LibrarySort,
    pub library_view_mode: LibraryViewMode,
    pub selected_game_appid: Option<u32>,
    pub ready_only_filter: bool,
    pub group_favorites_open: bool,
    pub group_games_open: bool,
    pub group_cloud_open: bool,
    pub group_tools_open: bool,
    pub show_game_specs_popup: bool,
    pub activity_draft: String,
    pub local_activity_notes: HashMap<u32, Vec<(i64, String)>>,

    // Store state
    pub store_featured: Option<StoreFeatured>,
    pub store_error: Option<String>,
    pub store_category: StoreCategory,
    pub store_search: String,
    pub store_search_results: Vec<StoreAppSummary>,
    pub selected_store_appid: Option<u32>,
    pub store_details: HashMap<u32, StoreAppDetails>,
    pub store_carousel_idx: usize,
    pub store_active_screenshot: usize,
    pub store_requested_spotlights: HashSet<u32>,

    // News / Community state
    pub app_news: HashMap<u32, Vec<NewsItem>>,
    pub news_feed: Vec<NewsItem>,
    pub news_error: Option<String>,
    pub news_filter_appid: Option<u32>,

    // Downloads & Depots state
    pub dl_appid_input: String,
    pub dl_depot_input: String,
    pub dl_branch_input: String,
    pub inspected_depots: HashMap<u32, AppDepotInspection>,
    pub downloads: Vec<DownloadTask>,
    pub bandwidth_history: Vec<f32>,
    pub peak_bps: f64,
    pub show_depot_inspector: bool,
    next_download_id: u64,
    last_bw_sample: Instant,

    // Auth / CM state
    pub cm_state: CmConnectionState,
    pub login_state: LoginFlowState,
    pub show_login_modal: bool,
    pub login_tab: LoginTab,
    pub login_username: String,
    pub login_password: String,
    pub login_guard_code: String,
    pub login_guard_kind: GuardKind,
    pub qr_url_cached: String,
    pub qr_texture: Option<egui::TextureHandle>,

    // Friends & Chat state
    pub self_status: PersonaStatus,
    pub friends: Vec<FriendEntry>,
    pub friends_search: String,
    pub active_chat_friend: Option<u64>,
    pub chat_messages: HashMap<u64, Vec<ChatMessage>>,
    pub chat_draft: String,
    pub friends_ingame_open: bool,
    pub friends_online_open: bool,
    pub friends_offline_open: bool,

    // Chrome popups & notifications
    pub show_notifications_popup: bool,
    pub show_add_game_modal: bool,
    pub add_game_appid_buf: String,
    pub notification_log: Vec<(String, bool, i64)>,
    pub unread_notifications: u32,
    pub toasts: Vec<Toast>,
    news_preloaded: bool,
}

impl OxideSteamApp {
    pub fn new(cc: &eframe::CreationContext<'_>, rt: tokio::runtime::Handle) -> Self {
        theme::apply_theme(&cc.egui_ctx);

        let settings = config::load_settings();
        let settings_dl_dir_buf = settings.default_download_dir.display().to_string();
        let (backend, event_rx) = spawn_backend(&rt, cc.egui_ctx.clone());
        let images = ImageCache::new(rt, cc.egui_ctx.clone());
        let load_brand = |name: &str, bytes: &[u8]| {
            image::load_from_memory(bytes).ok().map(|img| {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                cc.egui_ctx
                    .load_texture(name, color_image, egui::TextureOptions::LINEAR)
            })
        };
        let brand_logo = load_brand(
            "oxidesteam_brand_logo",
            include_bytes!("../assets/icon-64.png"),
        );
        let brand_logo_lg = load_brand(
            "oxidesteam_brand_logo_lg",
            include_bytes!("../assets/icon-256.png"),
        );

        let initial_loc = NavLocation {
            tab: NavTab::Library,
            library_mode: LibraryViewMode::Grid,
            selected_game: None,
            selected_store: None,
        };

        let mut app = Self {
            backend,
            event_rx,
            images,
            brand_logo,
            brand_logo_lg,
            settings,
            settings_dl_dir_buf,
            active_tab: NavTab::Library,
            nav_history: vec![initial_loc],
            nav_index: 0,
            local_info: LocalSteamInfo::default(),
            owned_games: Vec::new(),
            games: Vec::new(),
            library_search: String::new(),
            library_filter: LibraryFilter::All,
            library_sort: LibrarySort::RecentlyPlayed,
            library_view_mode: LibraryViewMode::Grid,
            selected_game_appid: None,
            ready_only_filter: false,
            group_favorites_open: true,
            group_games_open: true,
            group_cloud_open: false,
            group_tools_open: false,
            show_game_specs_popup: false,
            activity_draft: String::new(),
            local_activity_notes: HashMap::new(),
            store_featured: None,
            store_error: None,
            store_category: StoreCategory::Specials,
            store_search: String::new(),
            store_search_results: Vec::new(),
            selected_store_appid: None,
            store_details: HashMap::new(),
            store_carousel_idx: 0,
            store_active_screenshot: 0,
            store_requested_spotlights: HashSet::new(),
            app_news: HashMap::new(),
            news_feed: Vec::new(),
            news_error: None,
            news_filter_appid: None,
            dl_appid_input: "480".to_string(),
            dl_depot_input: "481".to_string(),
            dl_branch_input: "public".to_string(),
            inspected_depots: HashMap::new(),
            downloads: Vec::new(),
            bandwidth_history: vec![0.0; 48],
            peak_bps: 0.0,
            show_depot_inspector: true,
            next_download_id: 1,
            last_bw_sample: Instant::now(),
            cm_state: CmConnectionState::Disconnected,
            login_state: LoginFlowState::Idle,
            show_login_modal: false,
            login_tab: LoginTab::Qr,
            login_username: String::new(),
            login_password: String::new(),
            login_guard_code: String::new(),
            login_guard_kind: GuardKind::DeviceCode,
            qr_url_cached: String::new(),
            qr_texture: None,
            self_status: PersonaStatus::Online,
            friends: Vec::new(),
            friends_search: String::new(),
            active_chat_friend: None,
            chat_messages: HashMap::new(),
            chat_draft: String::new(),
            friends_ingame_open: true,
            friends_online_open: true,
            friends_offline_open: true,
            show_notifications_popup: false,
            show_add_game_modal: false,
            add_game_appid_buf: String::new(),
            notification_log: Vec::new(),
            unread_notifications: 0,
            toasts: Vec::new(),
            news_preloaded: false,
        };

        app.rescan_local();

        if app.settings.remember_login
            && let Some(saved) = config::load_session()
        {
            app.backend
                .send(BackendCommand::ResumeSavedSession { session: saved });
        }

        app.load_store_featured(false);
        app
    }

    pub fn current_location(&self) -> NavLocation {
        NavLocation {
            tab: self.active_tab,
            library_mode: self.library_view_mode,
            selected_game: self.selected_game_appid,
            selected_store: self.selected_store_appid,
        }
    }

    fn push_history(&mut self) {
        let loc = self.current_location();
        if self.nav_history.get(self.nav_index) == Some(&loc) {
            return;
        }
        self.nav_history.truncate(self.nav_index + 1);
        self.nav_history.push(loc);
        if self.nav_history.len() > 64 {
            self.nav_history.remove(0);
        }
        self.nav_index = self.nav_history.len().saturating_sub(1);
    }

    pub fn can_go_back(&self) -> bool {
        self.nav_index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.nav_index + 1 < self.nav_history.len()
    }

    pub fn go_back(&mut self) {
        if self.can_go_back() {
            self.nav_index -= 1;
            let loc = self.nav_history[self.nav_index].clone();
            self.apply_location(loc);
        }
    }

    pub fn go_forward(&mut self) {
        if self.can_go_forward() {
            self.nav_index += 1;
            let loc = self.nav_history[self.nav_index].clone();
            self.apply_location(loc);
        }
    }

    fn apply_location(&mut self, loc: NavLocation) {
        self.active_tab = loc.tab;
        self.library_view_mode = loc.library_mode;
        self.selected_game_appid = loc.selected_game;
        self.selected_store_appid = loc.selected_store;
    }

    pub fn rescan_local(&mut self) {
        self.backend.send(BackendCommand::ScanLocal {
            override_root: self.settings.steam_root_override.clone(),
            extra_libraries: self.settings.extra_library_paths.clone(),
        });
    }

    pub fn save_settings(&mut self) {
        self.backend
            .send(BackendCommand::SaveSettings(self.settings.clone()));
    }

    pub fn is_favorite(&self, appid: u32) -> bool {
        self.settings.favorites.contains(&appid)
    }

    pub fn toggle_favorite(&mut self, appid: u32) {
        if let Some(pos) = self.settings.favorites.iter().position(|&id| id == appid) {
            self.settings.favorites.remove(pos);
        } else {
            self.settings.favorites.push(appid);
        }
        self.save_settings();
    }

    pub fn switch_tab(&mut self, tab: NavTab) {
        self.active_tab = tab;
        match tab {
            NavTab::Store if self.store_featured.is_none() => self.load_store_featured(false),
            NavTab::News if self.news_feed.is_empty() => self.load_news_feed(),
            _ => {}
        }
        self.push_history();
    }

    pub fn go_library_home(&mut self) {
        self.active_tab = NavTab::Library;
        self.library_view_mode = LibraryViewMode::Grid;
        self.push_history();
    }

    pub fn load_store_featured(&mut self, force: bool) {
        self.store_error = None;
        self.backend.send(BackendCommand::LoadStoreFeatured {
            country: self.settings.store_country.clone(),
            language: self.settings.store_language.clone(),
            force,
        });
    }

    pub fn search_store(&mut self) {
        self.selected_store_appid = None;
        self.backend.send(BackendCommand::SearchStore {
            term: self.store_search.clone(),
            country: self.settings.store_country.clone(),
            language: self.settings.store_language.clone(),
        });
    }

    pub fn open_store_details(&mut self, appid: u32) {
        self.active_tab = NavTab::Store;
        self.selected_store_appid = Some(appid);
        self.store_active_screenshot = 0;
        if !self.store_details.contains_key(&appid) {
            self.backend.send(BackendCommand::LoadAppDetails {
                appid,
                country: self.settings.store_country.clone(),
                language: self.settings.store_language.clone(),
            });
        }
        self.push_history();
    }

    pub fn select_library_game(&mut self, appid: u32) {
        self.active_tab = NavTab::Library;
        self.selected_game_appid = Some(appid);
        self.library_view_mode = LibraryViewMode::Detail;
        if !self.app_news.contains_key(&appid) {
            let name = self
                .games
                .iter()
                .find(|g| g.appid == appid)
                .map(|g| g.name.clone())
                .unwrap_or_else(|| format!("App {appid}"));
            self.backend.send(BackendCommand::LoadAppNews {
                appid,
                app_name: name,
                count: 6,
            });
        }
        // Fetch live store stats/players/reviews/screenshots for the right rail
        if !self.store_details.contains_key(&appid) {
            self.backend.send(BackendCommand::LoadAppDetails {
                appid,
                country: self.settings.store_country.clone(),
                language: self.settings.store_language.clone(),
            });
        }
        self.push_history();
    }

    pub fn load_news_feed(&mut self) {
        self.news_error = None;
        let apps: Vec<(u32, String)> = self
            .games
            .iter()
            .filter(|g| g.installed && !g.is_tool_or_runtime)
            .map(|g| (g.appid, g.name.clone()))
            .collect();
        if apps.is_empty() {
            self.backend.send(BackendCommand::LoadNewsFeed {
                apps: vec![
                    (730, "Counter-Strike 2".to_string()),
                    (440, "Team Fortress 2".to_string()),
                    (105600, "Terraria".to_string()),
                ],
            });
        } else {
            self.backend.send(BackendCommand::LoadNewsFeed { apps });
        }
    }

    pub fn launch_game_by_id(&mut self, appid: u32) {
        let Some(game) = self.games.iter().find(|g| g.appid == appid).cloned() else {
            return;
        };
        match local_steam::launch_game(
            &game,
            self.local_info.steam_binary.as_deref(),
            self.settings.launch_mode,
        ) {
            Ok(msg) => self.push_toast(msg, false),
            Err(e) => self.push_toast(e, true),
        }
    }

    pub fn open_depot_inspector(&mut self, appid: u32) {
        self.active_tab = NavTab::Downloads;
        self.show_depot_inspector = true;
        self.dl_appid_input = appid.to_string();
        self.inspect_depots_for_game(appid);
        self.push_history();
    }

    pub fn inspect_depots_for_game(&mut self, appid: u32) {
        self.push_toast(
            format!("Querying Steam CM PICS info for app {appid}…"),
            false,
        );
        self.backend
            .send(BackendCommand::InspectAppDepots { appid });
    }

    pub fn queue_depot_download(
        &mut self,
        appid: u32,
        name: &str,
        depot_id: u32,
        branch: &str,
        manifest_id: Option<u64>,
    ) {
        let id = self.next_download_id;
        self.next_download_id += 1;
        let req = DownloadRequest {
            id,
            appid,
            name: name.to_string(),
            depot_id,
            branch: branch.to_string(),
            manifest_id,
            output_dir: self.settings.default_download_dir.clone(),
            write_steam_manifest: true,
        };
        self.downloads.push(make_task(&req));
        self.active_tab = NavTab::Downloads;
        self.backend.send(BackendCommand::StartDepotDownload(req));
        self.push_toast(format!("Queued {name} (depot {depot_id})"), false);
        self.push_history();
    }

    pub fn cancel_download(&mut self, id: u64) {
        self.backend.send(BackendCommand::CancelDownload { id });
    }

    pub fn active_download_count(&self) -> usize {
        self.downloads
            .iter()
            .filter(|d| d.status.is_active())
            .count()
    }

    pub fn current_total_bps(&self) -> f64 {
        self.downloads
            .iter()
            .filter(|d| d.status.is_active())
            .map(|d| d.speed_bps)
            .sum()
    }

    pub fn set_self_status(&mut self, status: PersonaStatus) {
        self.self_status = status;
        self.backend.send(BackendCommand::SetPersonaStatus(status));
    }

    pub fn open_chat_with(&mut self, friend_steam_id: u64) {
        self.active_chat_friend = Some(friend_steam_id);
        let mut friend_name = String::new();
        if let Some(f) = self
            .friends
            .iter_mut()
            .find(|f| f.steam_id == friend_steam_id)
        {
            f.unread_count = 0;
            friend_name = f.persona_name.clone();
        }
        let my_name = match &self.cm_state {
            CmConnectionState::SignedIn { persona_name, .. } => persona_name.clone(),
            _ => "You".to_string(),
        };
        if !self.chat_messages.contains_key(&friend_steam_id) {
            self.backend.send(BackendCommand::LoadChatHistory {
                friend_steam_id,
                friend_name,
                my_name,
            });
        }
    }

    pub fn send_chat_message(&mut self, friend_steam_id: u64, text: String) {
        let (my_id, my_name) = match &self.cm_state {
            CmConnectionState::SignedIn {
                steam_id,
                persona_name,
                ..
            } => (*steam_id, persona_name.clone()),
            _ => (0, "You".to_string()),
        };
        let entry = self.chat_messages.entry(friend_steam_id).or_default();
        entry.push(ChatMessage {
            from_steam_id: my_id,
            sender_name: my_name,
            text: text.clone(),
            timestamp: chrono::Utc::now().timestamp(),
            is_outgoing: true,
        });
        self.backend.send(BackendCommand::SendChatMessage {
            friend_steam_id,
            text,
        });
    }

    pub fn push_toast(&mut self, message: String, is_error: bool) {
        self.notification_log
            .push((message.clone(), is_error, chrono::Utc::now().timestamp()));
        if self.notification_log.len() > 40 {
            self.notification_log.remove(0);
        }
        if !self.show_notifications_popup {
            self.unread_notifications = self.unread_notifications.saturating_add(1);
        }
        self.toasts.push(Toast {
            message,
            is_error,
            created_at: Instant::now(),
        });
    }

    pub fn filtered_library_appids(&self) -> Vec<u32> {
        let query = self.library_search.trim().to_lowercase();
        let mut items: Vec<&GameEntry> = self
            .games
            .iter()
            .filter(|g| {
                if !query.is_empty()
                    && !g.name.to_lowercase().contains(&query)
                    && !g.appid.to_string().contains(&query)
                {
                    return false;
                }
                if self.ready_only_filter && !g.installed {
                    return false;
                }
                match self.library_filter {
                    LibraryFilter::All => {
                        !(self.settings.hide_tools_by_default && g.is_tool_or_runtime)
                    }
                    LibraryFilter::Installed => g.installed && !g.is_tool_or_runtime,
                    LibraryFilter::OwnedNotInstalled => g.owned_via_account && !g.installed,
                    LibraryFilter::Updates => g.needs_update(),
                    LibraryFilter::Tools => g.is_tool_or_runtime,
                }
            })
            .collect();

        match self.library_sort {
            LibrarySort::RecentlyPlayed => items.sort_by(|a, b| {
                b.last_played
                    .unwrap_or(0)
                    .cmp(&a.last_played.unwrap_or(0))
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }),
            LibrarySort::Name => {
                items.sort_by_key(|a| a.name.to_lowercase());
            }
            LibrarySort::SizeOnDisk => {
                items.sort_by_key(|a| std::cmp::Reverse(a.size_on_disk));
            }
            LibrarySort::LastUpdated => {
                items.sort_by_key(|a| std::cmp::Reverse(a.last_updated.unwrap_or(0)));
            }
            LibrarySort::Playtime => {
                items.sort_by_key(|a| std::cmp::Reverse(a.playtime_forever_mins));
            }
        }

        items.into_iter().map(|g| g.appid).collect()
    }

    pub fn sidebar_groups(&self) -> (Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>) {
        let query = self.library_search.trim().to_lowercase();
        let fav_set: HashSet<u32> = self.settings.favorites.iter().copied().collect();
        let mut favs = Vec::new();
        let mut installed = Vec::new();
        let mut cloud = Vec::new();
        let mut tools = Vec::new();

        for g in &self.games {
            if !query.is_empty()
                && !g.name.to_lowercase().contains(&query)
                && !g.appid.to_string().contains(&query)
            {
                continue;
            }
            if self.ready_only_filter && !g.installed {
                continue;
            }
            if g.is_tool_or_runtime {
                if self.library_filter == LibraryFilter::All
                    || self.library_filter == LibraryFilter::Tools
                    || self.library_filter == LibraryFilter::Installed
                {
                    tools.push(g.appid);
                }
                continue;
            }
            if fav_set.contains(&g.appid) {
                favs.push(g.appid);
            }
            if g.installed {
                installed.push(g.appid);
            } else if g.owned_via_account {
                cloud.push(g.appid);
            }
        }

        (favs, installed, cloud, tools)
    }

    fn merge_library(&mut self) {
        let mut map: HashMap<u32, GameEntry> = HashMap::new();
        for g in &self.local_info.games {
            map.insert(g.appid, g.clone());
        }
        for owned in &self.owned_games {
            map.entry(owned.appid)
                .and_modify(|g| {
                    g.owned_via_account = true;
                    g.playtime_forever_mins = owned.playtime_forever_mins;
                    g.playtime_2weeks_mins = owned.playtime_2weeks_mins;
                    if g.icon_url_hash.is_none() {
                        g.icon_url_hash = owned.icon_hash.clone();
                    }
                    if g.last_played.is_none() {
                        g.last_played = owned.last_played;
                    }
                })
                .or_insert_with(|| GameEntry {
                    appid: owned.appid,
                    name: owned.name.clone(),
                    installed: false,
                    owned_via_account: true,
                    is_tool_or_runtime: local_steam::is_runtime_or_tool(owned.appid, &owned.name),
                    playtime_forever_mins: owned.playtime_forever_mins,
                    playtime_2weeks_mins: owned.playtime_2weeks_mins,
                    last_played: owned.last_played,
                    icon_url_hash: owned.icon_hash.clone(),
                    ..Default::default()
                });
        }
        let mut merged: Vec<GameEntry> = map.into_values().collect();
        merged.sort_by_key(|a| a.name.to_lowercase());
        self.games = merged;
    }

    fn poll_events(&mut self) {
        while let Ok(evt) = self.event_rx.try_recv() {
            match evt {
                BackendEvent::LocalScanned(info) => {
                    self.local_info = info;
                    self.merge_library();
                    // Preload What's New strip for Library Home once!
                    if !self.news_preloaded && !self.games.is_empty() {
                        self.news_preloaded = true;
                        self.load_news_feed();
                    }
                }
                BackendEvent::StoreFeaturedLoaded(res) => match res {
                    Ok(feat) => {
                        self.store_featured = Some(feat);
                        self.store_error = None;
                    }
                    Err(e) => self.store_error = Some(e),
                },
                BackendEvent::StoreSearchLoaded(res) => match res {
                    Ok((_term, items)) => {
                        self.store_search_results = items;
                    }
                    Err(e) => self.push_toast(e, true),
                },
                BackendEvent::AppDetailsLoaded(appid, res) => match *res {
                    Ok(details) => {
                        self.store_details.insert(appid, details);
                    }
                    Err(e) => {
                        // Only toast if user is actively viewing the Store page for this app
                        if self.active_tab == NavTab::Store
                            && self.selected_store_appid == Some(appid)
                        {
                            self.push_toast(e, true);
                        }
                    }
                },
                BackendEvent::AppNewsLoaded(appid, res) => match res {
                    Ok(items) => {
                        self.app_news.insert(appid, items);
                    }
                    Err(e) => self.push_toast(e, true),
                },
                BackendEvent::NewsFeedLoaded(res) => match res {
                    Ok(items) => {
                        self.news_feed = items;
                        self.news_error = None;
                    }
                    Err(e) => self.news_error = Some(e),
                },
                BackendEvent::CmStateChanged(state) => {
                    self.cm_state = state;
                }
                BackendEvent::LoginStateChanged(state) => {
                    if matches!(state, LoginFlowState::Success { .. }) {
                        self.show_login_modal = false;
                    }
                    self.login_state = state;
                }
                BackendEvent::OwnedGamesLoaded(res) => match res {
                    Ok(games) => {
                        let count = games.len();
                        self.owned_games = games;
                        self.merge_library();
                        self.push_toast(format!("Synced {count} owned Steam games"), false);
                    }
                    Err(e) => self.push_toast(e, true),
                },
                BackendEvent::FriendsUpdated(mut list) => {
                    let old_unread: HashMap<u64, u32> = self
                        .friends
                        .iter()
                        .map(|f| (f.steam_id, f.unread_count))
                        .collect();
                    for f in &mut list {
                        if let Some(&u) = old_unread.get(&f.steam_id) {
                            f.unread_count = u;
                        }
                    }
                    self.friends = list;
                }
                BackendEvent::SelfPersonaUpdated { name, status } => {
                    if let CmConnectionState::SignedIn { persona_name, .. } = &mut self.cm_state {
                        *persona_name = name;
                    }
                    self.self_status = status;
                }
                BackendEvent::IncomingChatMessage(mut msg) => {
                    let friend_id = msg.from_steam_id;
                    if !msg.is_outgoing
                        && let Some(f) = self.friends.iter_mut().find(|f| f.steam_id == friend_id)
                    {
                        msg.sender_name = f.persona_name.clone();
                        if self.active_chat_friend != Some(friend_id)
                            || !self.settings.show_friends_drawer
                        {
                            f.unread_count += 1;
                        }
                    }
                    if !msg.is_outgoing {
                        self.chat_messages.entry(friend_id).or_default().push(msg);
                    }
                }
                BackendEvent::ChatHistoryLoaded {
                    friend_steam_id,
                    result,
                } => match result {
                    Ok(msgs) => {
                        self.chat_messages.insert(friend_steam_id, msgs);
                    }
                    Err(e) => self.push_toast(e, true),
                },
                BackendEvent::AppDepotsInspected { appid, result } => match result {
                    Ok(info) => {
                        self.inspected_depots.insert(appid, info.clone());
                        if let Some(first_depot) = info.depots.first()
                            && self.dl_appid_input.trim() == appid.to_string()
                        {
                            self.dl_depot_input = first_depot.depot_id.to_string();
                        }
                        self.push_toast(
                            format!("Loaded {} depots for {}", info.depots.len(), info.name),
                            false,
                        );
                    }
                    Err(e) => self.push_toast(e, true),
                },
                BackendEvent::DownloadUpdated(upd) => {
                    if upd.speed_bps > self.peak_bps {
                        self.peak_bps = upd.speed_bps;
                    }
                    if let Some(task) = self.downloads.iter_mut().find(|d| d.id == upd.id) {
                        task.status = upd.status;
                        task.bytes_downloaded = upd.bytes_downloaded;
                        task.total_bytes = upd.total_bytes;
                        task.files_completed = upd.files_completed;
                        task.total_files = upd.total_files;
                        task.speed_bps = upd.speed_bps;
                        task.current_file = upd.current_file;
                        task.error = upd.error;
                        if upd.manifest_id.is_some() {
                            task.manifest_id = upd.manifest_id;
                        }
                    }
                }
                BackendEvent::Toast { message, is_error } => {
                    self.push_toast(message, is_error);
                }
            }
        }

        if self.last_bw_sample.elapsed() >= Duration::from_millis(700) {
            let bps = self.current_total_bps();
            if bps > self.peak_bps {
                self.peak_bps = bps;
            }
            self.bandwidth_history.push(bps as f32);
            if self.bandwidth_history.len() > 48 {
                self.bandwidth_history.remove(0);
            }
            self.last_bw_sample = Instant::now();
        }
    }
}

impl eframe::App for OxideSteamApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_events();
        self.images.poll();

        self.toasts
            .retain(|t| t.created_at.elapsed() < Duration::from_secs(5));

        ui::draw_top_bar(self, ui);
        ui::draw_bottom_bar(self, ui);

        if self.settings.show_friends_drawer {
            ui::friends::draw_drawer(self, ui);
        }

        match self.active_tab {
            NavTab::Store => ui::store::draw(self, ui),
            NavTab::Library => ui::library::draw(self, ui),
            NavTab::News => ui::news::draw(self, ui),
            NavTab::Profile => ui::profile::draw(self, ui),
            NavTab::Downloads => ui::downloads::draw(self, ui),
            NavTab::Settings => ui::settings::draw(self, ui),
        }

        let ctx = ui.ctx().clone();
        ui::login::draw_modal(self, &ctx);
        ui::draw_add_game_modal(self, &ctx);
        ui::draw_notifications_popup(self, &ctx);
        ui::draw_toasts(self, &ctx);
    }
}
