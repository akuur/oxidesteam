use crate::backend::downloads::{DownloadRequest, make_task};
use crate::backend::images::ImageCache;
use crate::backend::mpris::{self, MediaTrack};
use crate::backend::processes::{
    DetectedGamingTools, ProcessManager, ProcessSnapshot, detect_gaming_tools, read_self_memory,
    split_args_simple,
};
use crate::backend::steam_cm::OwnedGameInfo;
use crate::backend::{
    BackendCommand, BackendEvent, BackendHandle, config, local_steam, spawn_backend,
};
use crate::models::{
    AchievementStat, AppDepotInspection, AppSettings, ChatMessage, CmConnectionState,
    DedicatedServerConfig, DownloadTask, FriendEntry, GameCustomConfig, GameEntry, GuardKind,
    LaunchMode, LibraryFilter, LibrarySort, LibraryViewMode, LocalSteamInfo, LoginFlowState,
    NavTab, NewsItem, NonSteamShortcut, PersonaStatus, ProtonDbSummary, ServerPreset,
    SmartCollection, SteamGridResult, StorageBreakdown, StoreAppDetails, StoreAppSummary,
    StoreFeatured, ThemePreset, Toast, WishlistEntry,
};
use crate::plugins::{self, LoadedPlugin};
use crate::theme;
use crate::ui;
use crate::ui::login::LoginTab;
use crate::ui::store::StoreCategory;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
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
    pub show_account_menu: bool,
    pub saved_accounts: Vec<crate::models::SavedSession>,
    pub show_notifications_popup: bool,
    pub show_add_game_modal: bool,
    pub add_game_appid_buf: String,
    pub add_shortcut_name_buf: String,
    pub add_shortcut_exe_buf: String,
    pub add_shortcut_args_buf: String,
    pub notification_log: Vec<(String, bool, i64)>,
    pub unread_notifications: u32,
    pub toasts: Vec<Toast>,
    news_preloaded: bool,

    // Plugins, ProtonDB, Collections & Storage
    pub external_plugins: Vec<LoadedPlugin>,
    pub plugin_errors: Vec<String>,
    pub plugins_tab: u8,
    pub plugin_draft_id: String,
    pub plugin_draft_name: String,
    pub plugin_draft_desc: String,
    pub plugin_draft_action_label: String,
    pub plugin_draft_action_url: String,
    pub protondb_cache: HashMap<u32, Option<ProtonDbSummary>>,
    pub protondb_requested: HashSet<u32>,
    pub storage_breakdown: Vec<StorageBreakdown>,
    pub collection_draft: String,
    pub selected_collection_filter: Option<String>,
    pub smart_collection: SmartCollection,
    pub achievements_cache: HashMap<u32, Vec<AchievementStat>>,
    pub achievements_requested: HashSet<u32>,
    pub steamgrid_cache: HashMap<u32, Vec<SteamGridResult>>,
    pub local_screenshots_cache: HashMap<u32, Vec<PathBuf>>,
    pub store_show_wishlist: bool,
    pub media_track: Option<MediaTrack>,
    media_poll_rx: std::sync::mpsc::Receiver<Option<MediaTrack>>,
    media_poll_tx: std::sync::mpsc::Sender<Option<MediaTrack>>,
    last_media_poll: Instant,
    pub gaming_tools: DetectedGamingTools,

    // Process Manager & Dedicated Servers
    pub process_mgr: ProcessManager,
    pub process_snapshots: Vec<ProcessSnapshot>,
    pub servers_tab: u8,
    pub active_console_proc: Option<u64>,
    pub server_console_input: String,
    pub server_draft_name: String,
    pub server_draft_preset: ServerPreset,
    pub server_draft_exe: String,
    pub server_draft_map: String,
    pub server_draft_max_players: u32,
    pub server_draft_port: u16,
    pub server_draft_lan: bool,
    pub server_draft_bots: u32,
    pub server_draft_extra: String,
    last_proc_poll: Instant,

    // Command Palette & Live Self Metrics
    pub show_command_palette: bool,
    pub palette_query: String,
    pub palette_selected: usize,
    pub focus_library_search: bool,
    pub focus_store_search: bool,
    pub confirm_delete_server: Option<u64>,
    pub confirm_delete_plugin: Option<String>,
    pub self_rss_bytes: u64,
    pub self_pss_bytes: u64,
    last_mem_poll: Instant,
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

        let (media_poll_tx, media_poll_rx) = std::sync::mpsc::channel();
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
            group_cloud_open: true,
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
            show_account_menu: false,
            saved_accounts: Vec::new(),
            show_notifications_popup: false,
            show_add_game_modal: false,
            add_game_appid_buf: String::new(),
            add_shortcut_name_buf: String::new(),
            add_shortcut_exe_buf: String::new(),
            add_shortcut_args_buf: String::new(),
            notification_log: Vec::new(),
            unread_notifications: 0,
            toasts: Vec::new(),
            news_preloaded: false,
            external_plugins: Vec::new(),
            plugin_errors: Vec::new(),
            plugins_tab: 0,
            plugin_draft_id: String::new(),
            plugin_draft_name: String::new(),
            plugin_draft_desc: String::new(),
            plugin_draft_action_label: "Open Wiki".to_string(),
            plugin_draft_action_url: "https://www.pcgamingwiki.com/api/appid.php?appid={appid}"
                .to_string(),
            protondb_cache: HashMap::new(),
            protondb_requested: HashSet::new(),
            storage_breakdown: Vec::new(),
            collection_draft: String::new(),
            selected_collection_filter: None,
            smart_collection: SmartCollection::None,
            achievements_cache: HashMap::new(),
            achievements_requested: HashSet::new(),
            steamgrid_cache: HashMap::new(),
            local_screenshots_cache: HashMap::new(),
            store_show_wishlist: false,
            media_track: None,
            media_poll_rx,
            media_poll_tx,
            last_media_poll: Instant::now() - Duration::from_secs(10),
            gaming_tools: detect_gaming_tools(),
            process_mgr: ProcessManager::new(),
            process_snapshots: Vec::new(),
            servers_tab: 0,
            active_console_proc: None,
            server_console_input: String::new(),
            server_draft_name: "Oxide Local Practice".to_string(),
            server_draft_preset: ServerPreset::Tf2Dedicated,
            server_draft_exe: String::new(),
            server_draft_map: "pl_upward".to_string(),
            server_draft_max_players: 24,
            server_draft_port: 27015,
            server_draft_lan: true,
            server_draft_bots: 8,
            server_draft_extra: String::new(),
            last_proc_poll: Instant::now(),
            show_command_palette: false,
            palette_query: String::new(),
            palette_selected: 0,
            focus_library_search: false,
            focus_store_search: false,
            confirm_delete_server: None,
            confirm_delete_plugin: None,
            self_rss_bytes: 0,
            self_pss_bytes: 0,
            last_mem_poll: Instant::now() - Duration::from_secs(10),
        };

        app.saved_accounts = config::load_saved_accounts();
        app.reload_plugins();
        app.apply_active_theme(&cc.egui_ctx);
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
        self.backend.send(BackendCommand::SaveSettings(Box::new(
            self.settings.clone(),
        )));
    }

    pub fn reload_plugins(&mut self) {
        let (loaded, errs) = plugins::scan_external_plugins();
        self.external_plugins = loaded;
        self.plugin_errors = errs;
    }

    pub fn is_builtin_plugin_enabled(&self, id: &str) -> bool {
        plugins::is_builtin_enabled(&self.settings, id)
    }

    pub fn toggle_builtin_plugin(&mut self, id: &str) {
        if let Some(pos) = self
            .settings
            .disabled_builtin_plugins
            .iter()
            .position(|x| x == id)
        {
            self.settings.disabled_builtin_plugins.remove(pos);
        } else {
            self.settings.disabled_builtin_plugins.push(id.to_string());
        }
        self.save_settings();
    }

    pub fn is_external_plugin_enabled(&self, id: &str) -> bool {
        self.settings
            .enabled_external_plugins
            .iter()
            .any(|x| x == id)
    }

    pub fn toggle_external_plugin(&mut self, id: &str) {
        if let Some(pos) = self
            .settings
            .enabled_external_plugins
            .iter()
            .position(|x| x == id)
        {
            self.settings.enabled_external_plugins.remove(pos);
        } else {
            self.settings.enabled_external_plugins.push(id.to_string());
        }
        self.save_settings();
    }

    pub fn is_plugin_exec_trusted(&self, id: &str) -> bool {
        self.settings.trusted_exec_plugins.iter().any(|x| x == id)
    }

    pub fn toggle_plugin_exec_trust(&mut self, id: &str) {
        if let Some(pos) = self
            .settings
            .trusted_exec_plugins
            .iter()
            .position(|x| x == id)
        {
            self.settings.trusted_exec_plugins.remove(pos);
        } else {
            self.settings.trusted_exec_plugins.push(id.to_string());
        }
        self.save_settings();
    }

    pub fn apply_active_theme(&self, ctx: &egui::Context) {
        let custom_accent = (!self.settings.custom_accent_hex.trim().is_empty())
            .then(|| plugins::parse_hex_color(&self.settings.custom_accent_hex))
            .flatten();
        let plugin_accent = custom_accent.or_else(|| {
            self.external_plugins
                .iter()
                .filter(|p| self.is_external_plugin_enabled(&p.manifest.id))
                .find_map(|p| {
                    p.manifest
                        .theme_accent
                        .as_deref()
                        .and_then(plugins::parse_hex_color)
                })
        });
        theme::apply_theme_preset(ctx, self.settings.theme_preset, plugin_accent);
    }

    pub fn effective_capsule_source(&self, g: &GameEntry) -> String {
        if let Some(ov) = self.settings.game_overrides.get(&g.appid)
            && !ov.custom_capsule.trim().is_empty()
        {
            let s = ov.custom_capsule.trim();
            return if s.starts_with("http://")
                || s.starts_with("https://")
                || s.starts_with("file://")
            {
                s.to_string()
            } else {
                format!("file://{s}")
            };
        }
        g.capsule_source()
    }

    pub fn effective_header_source(&self, g: &GameEntry) -> String {
        if let Some(ov) = self.settings.game_overrides.get(&g.appid)
            && !ov.custom_header.trim().is_empty()
        {
            let s = ov.custom_header.trim();
            return if s.starts_with("http://")
                || s.starts_with("https://")
                || s.starts_with("file://")
            {
                s.to_string()
            } else {
                format!("file://{s}")
            };
        }
        g.header_source()
    }

    pub fn effective_hero_source(&self, g: &GameEntry) -> String {
        if let Some(ov) = self.settings.game_overrides.get(&g.appid)
            && !ov.custom_hero.trim().is_empty()
        {
            let s = ov.custom_hero.trim();
            return if s.starts_with("http://")
                || s.starts_with("https://")
                || s.starts_with("file://")
            {
                s.to_string()
            } else {
                format!("file://{s}")
            };
        }
        g.hero_source()
    }

    pub fn is_wishlisted(&self, appid: u32) -> bool {
        self.settings.wishlist.iter().any(|w| w.appid == appid)
    }

    pub fn toggle_wishlist(&mut self, appid: u32, name: &str) {
        if let Some(pos) = self.settings.wishlist.iter().position(|w| w.appid == appid) {
            self.settings.wishlist.remove(pos);
            self.push_toast(format!("Removed {name} from Wishlist"), false);
        } else {
            self.settings.wishlist.push(WishlistEntry {
                appid,
                name: name.to_string(),
                category: "General".to_string(),
                target_discount_pct: 50,
            });
            self.push_toast(format!("Added {name} to Wishlist"), false);
            if !self.store_details.contains_key(&appid) {
                self.backend.send(BackendCommand::LoadAppDetails {
                    appid,
                    country: self.settings.store_country.clone(),
                    language: self.settings.store_language.clone(),
                });
            }
        }
        self.save_settings();
    }

    pub fn move_download(&mut self, id: u64, delta: isize) {
        if let Some(pos) = self.downloads.iter().position(|d| d.id == id) {
            let new_pos = (pos as isize + delta)
                .clamp(0, self.downloads.len().saturating_sub(1) as isize)
                as usize;
            if new_pos != pos {
                self.downloads.swap(pos, new_pos);
            }
        }
    }

    pub fn push_toast_for_game(&mut self, appid: u32, message: impl Into<String>, is_error: bool) {
        if !is_error
            && self
                .settings
                .game_overrides
                .get(&appid)
                .is_some_and(|c| c.mute_notifications)
        {
            return;
        }
        self.push_toast(message, is_error);
    }

    pub fn switch_to_saved_account(&mut self, steam_id: u64) {
        if let Some(session) = self
            .saved_accounts
            .iter()
            .find(|a| a.steam_id == steam_id)
            .cloned()
        {
            self.show_account_menu = false;
            self.owned_games.clear();
            self.friends.clear();
            self.active_chat_friend = None;
            self.backend
                .send(BackendCommand::ResumeSavedSession { session });
        }
    }

    pub fn remove_saved_account(&mut self, steam_id: u64) {
        let _ = config::remove_saved_account(steam_id);
        self.saved_accounts = config::load_saved_accounts();
    }

    pub fn set_theme_preset(&mut self, ctx: &egui::Context, preset: ThemePreset) {
        self.settings.theme_preset = preset;
        self.apply_active_theme(ctx);
        self.save_settings();
    }

    pub fn add_non_steam_shortcut(&mut self, name: String, exe_path: PathBuf, args: String) {
        let next_id = self
            .settings
            .shortcuts
            .iter()
            .map(|s| s.id)
            .max()
            .unwrap_or(0)
            + 1;
        let working_dir = exe_path.parent().map(PathBuf::from);
        let sc = NonSteamShortcut {
            id: next_id,
            name: name.clone(),
            exe_path,
            args,
            working_dir,
        };
        let appid = sc.synthetic_appid();
        self.settings.shortcuts.push(sc);
        self.save_settings();
        self.merge_library();
        self.push_toast(format!("Added shortcut '{name}' (#{appid})"), false);
    }

    pub fn remove_non_steam_shortcut(&mut self, appid: u32) {
        self.settings
            .shortcuts
            .retain(|s| s.synthetic_appid() != appid);
        self.save_settings();
        self.merge_library();
    }

    pub fn add_collection(&mut self, name: &str) {
        let trimmed = name.trim();
        if !trimmed.is_empty()
            && !self
                .settings
                .collections
                .iter()
                .any(|c| c.eq_ignore_ascii_case(trimmed))
        {
            self.settings.collections.push(trimmed.to_string());
            self.save_settings();
        }
    }

    pub fn toggle_game_collection(&mut self, appid: u32, collection: &str) {
        let cfg = self.settings.game_overrides.entry(appid).or_default();
        if let Some(pos) = cfg.collections.iter().position(|c| c == collection) {
            cfg.collections.remove(pos);
        } else {
            cfg.collections.push(collection.to_string());
        }
        self.save_settings();
    }

    pub fn game_custom_config(&self, appid: u32) -> GameCustomConfig {
        self.settings
            .game_overrides
            .get(&appid)
            .cloned()
            .unwrap_or_default()
    }

    pub fn request_storage_scan(&mut self) {
        let libs = self.local_info.library_paths.clone();
        self.backend
            .send(BackendCommand::ScanStorage { libraries: libs });
    }

    pub fn save_server_config(&mut self, mut cfg: DedicatedServerConfig) {
        if cfg.id == 0 {
            cfg.id = self
                .settings
                .servers
                .iter()
                .map(|s| s.id)
                .max()
                .unwrap_or(0)
                + 1;
            self.settings.servers.push(cfg);
        } else if let Some(slot) = self.settings.servers.iter_mut().find(|s| s.id == cfg.id) {
            *slot = cfg;
        }
        self.save_settings();
    }

    pub fn start_server(&mut self, config_id: u64) {
        let Some(cfg) = self
            .settings
            .servers
            .iter()
            .find(|s| s.id == config_id)
            .cloned()
        else {
            return;
        };
        match self.process_mgr.spawn_server(&cfg) {
            Ok(pid_id) => {
                self.active_console_proc = Some(pid_id);
                self.process_snapshots = self.process_mgr.poll_snapshots();
                self.push_toast(format!("Started server '{}'", cfg.name), false);
            }
            Err(e) => self.push_toast(e, true),
        }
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
        if appid < 0xF000_0000 && !self.store_details.contains_key(&appid) {
            self.backend.send(BackendCommand::LoadAppDetails {
                appid,
                country: self.settings.store_country.clone(),
                language: self.settings.store_language.clone(),
            });
        }
        if appid < 0xF000_0000
            && self.is_builtin_plugin_enabled("protondb")
            && !self.protondb_requested.contains(&appid)
        {
            self.protondb_requested.insert(appid);
            self.backend.send(BackendCommand::LoadProtonDb { appid });
        }
        if appid < 0xF000_0000 && !self.achievements_requested.contains(&appid) {
            self.achievements_requested.insert(appid);
            self.backend
                .send(BackendCommand::LoadAchievements { appid });
        }
        if let Some(root) = &self.local_info.steam_root
            && !self.local_screenshots_cache.contains_key(&appid)
        {
            let shots = local_steam::scan_local_screenshots(root, appid);
            self.local_screenshots_cache.insert(appid, shots);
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
        let is_shortcut = appid >= 0xF000_0000;
        let custom = self.game_custom_config(appid);
        let direct_candidate = is_shortcut
            || (self.settings.launch_mode == LaunchMode::DirectWhenPossible
                && game
                    .executable_hint
                    .as_ref()
                    .is_some_and(|e| e.extension().is_some_and(|x| x == "sh" || x == "x86_64")));

        if direct_candidate && let Some(exe) = game.executable_hint.as_ref() {
            let mut wrappers: Vec<PathBuf> = Vec::new();
            let mut extra_args: Vec<String> = Vec::new();
            let mut env_vars: Vec<(String, String)> = Vec::new();

            if self.is_builtin_plugin_enabled("launch-tools") {
                if custom.use_gamemode
                    && let Some(gm) = &self.gaming_tools.gamemoderun
                {
                    wrappers.push(gm.clone());
                }
                if custom.use_gamescope
                    && let Some(gs) = &self.gaming_tools.gamescope
                {
                    wrappers.push(gs.clone());
                    if custom.gamescope_width > 0 && custom.gamescope_height > 0 {
                        wrappers.push(PathBuf::from("-w"));
                        wrappers.push(PathBuf::from(custom.gamescope_width.to_string()));
                        wrappers.push(PathBuf::from("-h"));
                        wrappers.push(PathBuf::from(custom.gamescope_height.to_string()));
                    }
                    if custom.gamescope_fps > 0 {
                        wrappers.push(PathBuf::from("-r"));
                        wrappers.push(PathBuf::from(custom.gamescope_fps.to_string()));
                    }
                    if custom.gamescope_fsr {
                        wrappers.push(PathBuf::from("-F"));
                        wrappers.push(PathBuf::from("fsr"));
                    }
                    if custom.gamescope_fullscreen {
                        wrappers.push(PathBuf::from("-f"));
                    }
                    wrappers.push(PathBuf::from("--"));
                }
                if custom.use_mangohud
                    && let Some(mh) = &self.gaming_tools.mangohud
                {
                    wrappers.push(mh.clone());
                }
                if custom.use_proton_log {
                    env_vars.push(("PROTON_LOG".to_string(), "1".to_string()));
                }
                if custom.enable_hdr {
                    env_vars.push(("ENABLE_HDR_WSI".to_string(), "1".to_string()));
                    env_vars.push(("DXVK_HDR".to_string(), "1".to_string()));
                }
            }

            for plugin in &self.external_plugins {
                if self.is_external_plugin_enabled(&plugin.manifest.id) {
                    extra_args.extend(plugin.manifest.launch_args_prefix.clone());
                    env_vars.extend(plugin.manifest.launch_env.clone());
                }
            }
            if !custom.launch_args.trim().is_empty() {
                extra_args.extend(split_args_simple(&custom.launch_args));
            }
            for pair in custom.env_vars.split_whitespace() {
                if let Some((k, v)) = pair.split_once('=') {
                    env_vars.push((k.to_string(), v.to_string()));
                }
            }

            let work_dir = self
                .settings
                .shortcuts
                .iter()
                .find(|s| s.synthetic_appid() == appid)
                .and_then(|s| s.working_dir.clone());

            match self.process_mgr.spawn_game(
                appid,
                &game.name,
                exe,
                work_dir.as_deref(),
                &wrappers,
                &extra_args,
                &env_vars,
            ) {
                Ok(_proc_id) => {
                    self.process_snapshots = self.process_mgr.poll_snapshots();
                    self.push_toast(format!("Launched {} (tracked)", game.name), false);
                }
                Err(e) => self.push_toast(e, true),
            }
            return;
        }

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

    pub fn push_toast(&mut self, message: impl Into<String>, is_error: bool) {
        let message = message.into();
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
            let ov = self.settings.game_overrides.get(&g.appid);
            let is_hidden = ov.is_some_and(|c| c.hidden);
            match self.smart_collection {
                SmartCollection::Hidden => {
                    if !is_hidden {
                        continue;
                    }
                }
                SmartCollection::None => {
                    if is_hidden {
                        continue;
                    }
                }
                SmartCollection::ProtonPlatinum => {
                    if is_hidden {
                        continue;
                    }
                    let ok = self
                        .protondb_cache
                        .get(&g.appid)
                        .and_then(|x| x.as_ref())
                        .is_some_and(|p| {
                            matches!(p.tier.to_lowercase().as_str(), "platinum" | "native")
                        });
                    if !ok {
                        continue;
                    }
                }
                SmartCollection::OverTenHours => {
                    if is_hidden || g.playtime_forever_mins < 600 {
                        continue;
                    }
                }
                SmartCollection::Unplayed => {
                    if is_hidden || g.playtime_forever_mins > 0 {
                        continue;
                    }
                }
                SmartCollection::LargeOver10Gb => {
                    if is_hidden || g.size_on_disk < 10 * 1024 * 1024 * 1024 {
                        continue;
                    }
                }
                SmartCollection::RecentlyUpdated => {
                    let cutoff = chrono::Utc::now().timestamp() - 14 * 86_400;
                    if is_hidden || g.last_updated.unwrap_or(0) < cutoff {
                        continue;
                    }
                }
            }
            if self.is_builtin_plugin_enabled("collections-notes")
                && let Some(col_filter) = &self.selected_collection_filter
            {
                let in_col = self
                    .settings
                    .game_overrides
                    .get(&g.appid)
                    .is_some_and(|c| c.collections.iter().any(|x| x == col_filter));
                if !in_col {
                    continue;
                }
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
        for sc in &self.settings.shortcuts {
            let appid = sc.synthetic_appid();
            map.insert(
                appid,
                GameEntry {
                    appid,
                    name: sc.name.clone(),
                    installed: sc.exe_path.exists(),
                    owned_via_account: true,
                    executable_hint: Some(sc.exe_path.clone()),
                    ..Default::default()
                },
            );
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
                        self.owned_games = games;
                        self.merge_library();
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
                    if let Some(st) = status {
                        self.self_status = st;
                    }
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
                BackendEvent::ProtonDbLoaded(appid, res) => match res {
                    Ok(summary) => {
                        self.protondb_cache.insert(appid, summary);
                    }
                    Err(_) => {
                        self.protondb_cache.insert(appid, None);
                    }
                },
                BackendEvent::AchievementsLoaded(appid, res) => {
                    self.achievements_cache
                        .insert(appid, res.unwrap_or_default());
                }
                BackendEvent::SteamGridResultsLoaded(appid, res) => match res {
                    Ok(items) => {
                        let n = items.len();
                        self.steamgrid_cache.insert(appid, items);
                        self.push_toast(format!("Loaded {n} SteamGridDB covers"), false);
                    }
                    Err(e) => self.push_toast(e, true),
                },
                BackendEvent::StorageScanned(rows) => {
                    self.storage_breakdown = rows;
                }
                BackendEvent::SavedAccountsUpdated(list) => {
                    self.saved_accounts = list;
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
        if self.last_proc_poll.elapsed() >= Duration::from_millis(1200) {
            if !self.process_snapshots.is_empty() || self.process_mgr.running_count() > 0 {
                self.process_snapshots = self.process_mgr.poll_snapshots();
            }
            self.last_proc_poll = Instant::now();
        }
        if self.last_mem_poll.elapsed() >= Duration::from_secs(3) {
            let (rss, pss) = read_self_memory();
            self.self_rss_bytes = rss;
            self.self_pss_bytes = pss;
            self.last_mem_poll = Instant::now();
        }
        while let Ok(track) = self.media_poll_rx.try_recv() {
            self.media_track = track;
        }
        if self.settings.show_media_player
            && self.last_media_poll.elapsed() >= Duration::from_secs(3)
        {
            self.last_media_poll = Instant::now();
            let tx = self.media_poll_tx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(mpris::poll_active_player());
            });
        }
    }
}

impl eframe::App for OxideSteamApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_events();
        self.images.poll();
        self.render_ui_body(ui);
    }
}

impl OxideSteamApp {
    /// Renders one complete UI frame without polling live network events (used by both
    /// `eframe::App::ui` and headless UI tests).
    pub fn render_ui_body(&mut self, ui: &mut egui::Ui) {
        // Global keyboard & mouse shortcuts: Ctrl+K/P palette, Ctrl+1..6 tabs, Ctrl+F or '/' search, Alt+Left/Right & Mouse 4/5 history
        let wants_kb = ui.ctx().egui_wants_keyboard_input();
        let (open_palette, tab_shortcut, nav_back, nav_fwd, focus_search) = ui.input(|i| {
            let ctrl = i.modifiers.ctrl;
            let alt = i.modifiers.alt;
            let pal = ctrl && (i.key_pressed(egui::Key::K) || i.key_pressed(egui::Key::P));
            let tab = if ctrl {
                if i.key_pressed(egui::Key::Num1) {
                    Some(NavTab::Store)
                } else if i.key_pressed(egui::Key::Num2) {
                    Some(NavTab::Library)
                } else if i.key_pressed(egui::Key::Num3) {
                    Some(NavTab::News)
                } else if i.key_pressed(egui::Key::Num4) {
                    Some(NavTab::Downloads)
                } else if i.key_pressed(egui::Key::Num5) {
                    Some(NavTab::Plugins)
                } else if i.key_pressed(egui::Key::Num6) {
                    Some(NavTab::Servers)
                } else {
                    None
                }
            } else {
                None
            };
            let back = (alt && i.key_pressed(egui::Key::ArrowLeft))
                || i.pointer.button_pressed(egui::PointerButton::Extra1);
            let fwd = (alt && i.key_pressed(egui::Key::ArrowRight))
                || i.pointer.button_pressed(egui::PointerButton::Extra2);
            let fsearch = (ctrl && i.key_pressed(egui::Key::F))
                || (!wants_kb && i.key_pressed(egui::Key::Slash));
            (pal, tab, back, fwd, fsearch)
        });
        if open_palette {
            self.show_command_palette = !self.show_command_palette;
            if self.show_command_palette {
                self.palette_query.clear();
                self.palette_selected = 0;
            }
        }
        if let Some(t) = tab_shortcut {
            self.switch_tab(t);
        }
        if nav_back && self.can_go_back() {
            self.go_back();
        }
        if nav_fwd && self.can_go_forward() {
            self.go_forward();
        }
        if focus_search && !self.show_command_palette {
            match self.active_tab {
                NavTab::Library => self.focus_library_search = true,
                NavTab::Store => self.focus_store_search = true,
                _ => {}
            }
        }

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
            NavTab::Plugins => ui::plugins::draw(self, ui),
            NavTab::Servers => ui::servers::draw(self, ui),
            NavTab::Settings => ui::settings::draw(self, ui),
        }

        let ctx = ui.ctx().clone();
        ui::login::draw_modal(self, &ctx);
        ui::draw_add_game_modal(self, &ctx);
        ui::draw_account_menu_popup(self, &ctx);
        ui::draw_notifications_popup(self, &ctx);
        ui::palette::draw_modal(self, &ctx);
        ui::draw_toasts(self, &ctx);
    }

    #[cfg(test)]
    pub(crate) fn new_for_test(ctx: &egui::Context, rt: tokio::runtime::Handle) -> Self {
        theme::apply_theme(ctx);
        let settings = AppSettings::default();
        let settings_dl_dir_buf = settings.default_download_dir.display().to_string();
        let (cmd_tx, _cmd_rx) = mpsc::unbounded_channel();
        let (_evt_tx, event_rx) = mpsc::unbounded_channel();
        let backend = BackendHandle::from_sender(cmd_tx);
        let images = ImageCache::new(rt, ctx.clone());
        let (media_poll_tx, media_poll_rx) = std::sync::mpsc::channel();
        let initial_loc = NavLocation {
            tab: NavTab::Library,
            library_mode: LibraryViewMode::Grid,
            selected_game: None,
            selected_store: None,
        };
        Self {
            backend,
            event_rx,
            images,
            brand_logo: None,
            brand_logo_lg: None,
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
            group_cloud_open: true,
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
            dl_appid_input: String::new(),
            dl_depot_input: String::new(),
            dl_branch_input: "public".to_string(),
            inspected_depots: HashMap::new(),
            downloads: Vec::new(),
            bandwidth_history: vec![0.0; 12],
            peak_bps: 0.0,
            show_depot_inspector: false,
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
            show_account_menu: false,
            saved_accounts: Vec::new(),
            show_notifications_popup: false,
            show_add_game_modal: false,
            add_game_appid_buf: String::new(),
            add_shortcut_name_buf: String::new(),
            add_shortcut_exe_buf: String::new(),
            add_shortcut_args_buf: String::new(),
            notification_log: Vec::new(),
            unread_notifications: 0,
            toasts: Vec::new(),
            news_preloaded: false,
            external_plugins: Vec::new(),
            plugin_errors: Vec::new(),
            plugins_tab: 0,
            plugin_draft_id: String::new(),
            plugin_draft_name: String::new(),
            plugin_draft_desc: String::new(),
            plugin_draft_action_label: "Open Wiki".to_string(),
            plugin_draft_action_url: "https://www.pcgamingwiki.com/api/appid.php?appid={appid}"
                .to_string(),
            protondb_cache: HashMap::new(),
            protondb_requested: HashSet::new(),
            storage_breakdown: Vec::new(),
            collection_draft: String::new(),
            selected_collection_filter: None,
            smart_collection: SmartCollection::None,
            achievements_cache: HashMap::new(),
            achievements_requested: HashSet::new(),
            steamgrid_cache: HashMap::new(),
            local_screenshots_cache: HashMap::new(),
            store_show_wishlist: false,
            media_track: None,
            media_poll_rx,
            media_poll_tx,
            last_media_poll: Instant::now(),
            gaming_tools: DetectedGamingTools::default(),
            process_mgr: ProcessManager::new(),
            process_snapshots: Vec::new(),
            servers_tab: 0,
            active_console_proc: None,
            server_console_input: String::new(),
            server_draft_name: "Test Server".to_string(),
            server_draft_preset: ServerPreset::Tf2Dedicated,
            server_draft_exe: String::new(),
            server_draft_map: "pl_upward".to_string(),
            server_draft_max_players: 24,
            server_draft_port: 27015,
            server_draft_lan: true,
            server_draft_bots: 4,
            server_draft_extra: String::new(),
            last_proc_poll: Instant::now(),
            show_command_palette: false,
            palette_query: String::new(),
            palette_selected: 0,
            focus_library_search: false,
            focus_store_search: false,
            confirm_delete_server: None,
            confirm_delete_plugin: None,
            self_rss_bytes: 0,
            self_pss_bytes: 0,
            last_mem_poll: Instant::now(),
        }
    }
}
