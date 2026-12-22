use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavTab {
    Store,
    #[default]
    Library,
    News,
    Profile,
    Downloads,
    Plugins,
    Servers,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemePreset {
    #[default]
    SteamClassic,
    OxideEmber,
    MidnightViolet,
    EmeraldDeck,
    HighContrast,
}

impl ThemePreset {
    pub const ALL: &[Self] = &[
        Self::SteamClassic,
        Self::OxideEmber,
        Self::MidnightViolet,
        Self::EmeraldDeck,
        Self::HighContrast,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::SteamClassic => "Steam Classic",
            Self::OxideEmber => "Oxide Ember",
            Self::MidnightViolet => "Midnight Violet",
            Self::EmeraldDeck => "Emerald Deck",
            Self::HighContrast => "High Contrast",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct GameCustomConfig {
    #[serde(default)]
    pub launch_args: String,
    #[serde(default)]
    pub env_vars: String,
    #[serde(default)]
    pub use_mangohud: bool,
    #[serde(default)]
    pub use_gamemode: bool,
    #[serde(default)]
    pub use_proton_log: bool,
    #[serde(default)]
    pub use_gamescope: bool,
    #[serde(default = "default_gs_w")]
    pub gamescope_width: u32,
    #[serde(default = "default_gs_h")]
    pub gamescope_height: u32,
    #[serde(default)]
    pub gamescope_fps: u32,
    #[serde(default)]
    pub gamescope_fsr: bool,
    #[serde(default)]
    pub gamescope_fullscreen: bool,
    #[serde(default)]
    pub enable_hdr: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub mute_notifications: bool,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub collections: Vec<String>,
    #[serde(default)]
    pub custom_capsule: String,
    #[serde(default)]
    pub custom_header: String,
    #[serde(default)]
    pub custom_hero: String,
    #[serde(default)]
    pub hltb_main_hrs: Option<u32>,
    #[serde(default)]
    pub hltb_extras_hrs: Option<u32>,
    #[serde(default)]
    pub hltb_complete_hrs: Option<u32>,
}

fn default_gs_w() -> u32 {
    1280
}

fn default_gs_h() -> u32 {
    720
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WishlistEntry {
    pub appid: u32,
    pub name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub target_discount_pct: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SmartCollection {
    #[default]
    None,
    ProtonPlatinum,
    OverTenHours,
    Unplayed,
    LargeOver10Gb,
    RecentlyUpdated,
    Hidden,
}

impl SmartCollection {
    pub const ALL: &[Self] = &[
        Self::None,
        Self::ProtonPlatinum,
        Self::OverTenHours,
        Self::Unplayed,
        Self::LargeOver10Gb,
        Self::RecentlyUpdated,
        Self::Hidden,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "All",
            Self::ProtonPlatinum => "Platinum+",
            Self::OverTenHours => "10h+",
            Self::Unplayed => "Unplayed",
            Self::LargeOver10Gb => ">10 GB",
            Self::RecentlyUpdated => "Updated",
            Self::Hidden => "Hidden",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AchievementStat {
    pub name: String,
    pub global_percent: f32,
}

#[derive(Debug, Clone)]
pub struct SteamGridResult {
    pub id: u64,
    pub url: String,
    pub thumb: String,
    pub width: u32,
    pub height: u32,
    pub style: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NonSteamShortcut {
    pub id: u32,
    pub name: String,
    pub exe_path: PathBuf,
    #[serde(default)]
    pub args: String,
    #[serde(default)]
    pub working_dir: Option<PathBuf>,
}

impl NonSteamShortcut {
    /// Synthetic AppID space above Steam's real IDs to avoid collisions.
    pub fn synthetic_appid(&self) -> u32 {
        0xF000_0000_u32.saturating_add(self.id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ServerPreset {
    #[default]
    Tf2Dedicated,
    ValheimDedicated,
    Custom,
}

impl ServerPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Tf2Dedicated => "TF2 Dedicated (232250)",
            Self::ValheimDedicated => "Valheim Dedicated (896660)",
            Self::Custom => "Custom Server",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DedicatedServerConfig {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub preset: ServerPreset,
    pub executable: PathBuf,
    pub working_dir: PathBuf,
    #[serde(default)]
    pub map: String,
    #[serde(default = "default_max_players")]
    pub max_players: u32,
    #[serde(default = "default_server_port")]
    pub port: u16,
    #[serde(default = "default_true")]
    pub lan_only: bool,
    #[serde(default)]
    pub bot_quota: u32,
    #[serde(default)]
    pub extra_args: String,
}

fn default_max_players() -> u32 {
    24
}

fn default_server_port() -> u16 {
    27015
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Default)]
pub struct StorageBreakdown {
    pub library_path: PathBuf,
    pub shadercache_bytes: u64,
    pub compatdata_bytes: u64,
    pub downloading_bytes: u64,
    pub workshop_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct ProtonDbSummary {
    pub appid: u32,
    pub tier: String,
    pub confidence: String,
    pub trending_tier: String,
    pub total: u64,
    pub score: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibraryFilter {
    #[default]
    All,
    Installed,
    OwnedNotInstalled,
    Updates,
    Tools,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibrarySort {
    #[default]
    RecentlyPlayed,
    Name,
    SizeOnDisk,
    LastUpdated,
    Playtime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibraryViewMode {
    #[default]
    Grid,
    Detail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LaunchMode {
    #[default]
    SteamProtocol,
    DirectWhenPossible,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub steam_root_override: Option<PathBuf>,
    pub extra_library_paths: Vec<PathBuf>,
    pub default_download_dir: PathBuf,
    pub launch_mode: LaunchMode,
    pub store_country: String,
    pub store_language: String,
    pub hide_tools_by_default: bool,
    pub remember_login: bool,
    pub show_friends_drawer: bool,
    #[serde(default)]
    pub favorites: Vec<u32>,
    #[serde(default)]
    pub theme_preset: ThemePreset,
    #[serde(default)]
    pub compact_library_rows: bool,
    #[serde(default)]
    pub disabled_builtin_plugins: Vec<String>,
    #[serde(default)]
    pub enabled_external_plugins: Vec<String>,
    #[serde(default)]
    pub trusted_exec_plugins: Vec<String>,
    #[serde(default)]
    pub game_overrides: std::collections::BTreeMap<u32, GameCustomConfig>,
    #[serde(default)]
    pub collections: Vec<String>,
    #[serde(default)]
    pub shortcuts: Vec<NonSteamShortcut>,
    #[serde(default)]
    pub servers: Vec<DedicatedServerConfig>,
    #[serde(default)]
    pub custom_accent_hex: String,
    #[serde(default)]
    pub show_media_player: bool,
    #[serde(default)]
    pub hide_store_clutter: bool,
    #[serde(default)]
    pub steam_web_api_key: String,
    #[serde(default)]
    pub steamgriddb_api_key: String,
    #[serde(default)]
    pub wishlist: Vec<WishlistEntry>,
    #[serde(default)]
    pub hidden_news_apps: Vec<u32>,
    #[serde(default)]
    pub bandwidth_limit_kbps: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        let default_dl = directories::UserDirs::new()
            .and_then(|u| u.home_dir().join("Games").join("OxideSteam").into())
            .unwrap_or_else(|| PathBuf::from("./downloads"));
        Self {
            steam_root_override: None,
            extra_library_paths: Vec::new(),
            default_download_dir: default_dl,
            launch_mode: LaunchMode::SteamProtocol,
            store_country: "US".to_string(),
            store_language: "english".to_string(),
            hide_tools_by_default: true,
            remember_login: true,
            show_friends_drawer: false,
            favorites: Vec::new(),
            theme_preset: ThemePreset::SteamClassic,
            compact_library_rows: false,
            disabled_builtin_plugins: Vec::new(),
            enabled_external_plugins: Vec::new(),
            trusted_exec_plugins: Vec::new(),
            game_overrides: std::collections::BTreeMap::new(),
            collections: vec![
                "Backlog".to_string(),
                "Co-op".to_string(),
                "Replayable".to_string(),
            ],
            shortcuts: Vec::new(),
            servers: Vec::new(),
            custom_accent_hex: String::new(),
            show_media_player: true,
            hide_store_clutter: true,
            steam_web_api_key: String::new(),
            steamgriddb_api_key: String::new(),
            wishlist: Vec::new(),
            hidden_news_apps: Vec::new(),
            bandwidth_limit_kbps: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedSession {
    pub account_name: String,
    pub refresh_token: String,
    pub steam_id: u64,
    #[serde(default)]
    pub persona_name: Option<String>,
    #[serde(default)]
    pub avatar_hash: Option<String>,
}

impl SavedSession {
    pub fn display_name(&self) -> &str {
        self.persona_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.account_name)
    }
}

#[derive(Debug, Clone, Default)]
pub struct InstalledDepotInfo {
    pub depot_id: u32,
    pub manifest_id: u64,
    pub size: u64,
}

#[derive(Debug, Clone, Default)]
pub struct GameEntry {
    pub appid: u32,
    pub name: String,
    pub installed: bool,
    pub owned_via_account: bool,
    pub is_tool_or_runtime: bool,
    pub install_dir: Option<String>,
    pub library_path: Option<PathBuf>,
    pub size_on_disk: u64,
    pub staging_size: u64,
    pub bytes_to_download: u64,
    pub bytes_downloaded: u64,
    pub build_id: Option<u32>,
    pub target_build_id: Option<u32>,
    pub last_played: Option<i64>,
    pub last_updated: Option<i64>,
    pub state_flags: u32,
    pub playtime_forever_mins: u32,
    pub playtime_2weeks_mins: u32,
    pub has_compatdata: bool,
    pub compat_path: Option<PathBuf>,
    pub compat_tool_hint: Option<String>,
    pub installed_depots: Vec<InstalledDepotInfo>,
    pub local_header: Option<PathBuf>,
    pub local_capsule: Option<PathBuf>,
    pub local_hero: Option<PathBuf>,
    pub local_logo: Option<PathBuf>,
    pub local_icon: Option<PathBuf>,
    pub icon_url_hash: Option<String>,
    pub executable_hint: Option<PathBuf>,
}

impl GameEntry {
    pub fn full_install_path(&self) -> Option<PathBuf> {
        Some(
            self.library_path
                .as_ref()?
                .join("steamapps")
                .join("common")
                .join(self.install_dir.as_ref()?),
        )
    }

    pub fn needs_update(&self) -> bool {
        if !self.installed {
            return false;
        }
        // Steam AppStateFlags: 2 = UpdateRequired, 1024 = UpdateStarted, 2048 = UpdatePaused, etc.
        let update_flag = (self.state_flags & 2) != 0 || (self.state_flags & 1024) != 0;
        let build_mismatch = matches!(
            (self.build_id, self.target_build_id),
            (Some(b), Some(t)) if t > 0 && b != t
        );
        update_flag || build_mismatch
    }

    pub fn is_downloading_in_steam(&self) -> bool {
        self.installed
            && self.bytes_to_download > 0
            && self.bytes_downloaded < self.bytes_to_download
    }

    pub fn header_source(&self) -> String {
        if let Some(p) = &self.local_header {
            format!("file://{}", p.display())
        } else {
            format!(
                "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{}/header.jpg",
                self.appid
            )
        }
    }

    pub fn capsule_source(&self) -> String {
        if let Some(p) = &self.local_capsule {
            format!("file://{}", p.display())
        } else {
            format!(
                "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{}/library_600x900.jpg",
                self.appid
            )
        }
    }

    pub fn hero_source(&self) -> String {
        if let Some(p) = &self.local_hero {
            format!("file://{}", p.display())
        } else {
            format!(
                "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{}/library_hero.jpg",
                self.appid
            )
        }
    }

    pub fn logo_source(&self) -> Option<String> {
        self.local_logo
            .as_ref()
            .map(|p| format!("file://{}", p.display()))
    }

    pub fn icon_source(&self) -> Option<String> {
        if let Some(p) = &self.local_icon {
            return Some(format!("file://{}", p.display()));
        }
        if let Some(hash) = self.icon_url_hash.as_deref().filter(|h| !h.is_empty()) {
            return Some(format!(
                "https://media.steampowered.com/steamcommunity/public/images/apps/{}/{hash}.jpg",
                self.appid
            ));
        }
        self.local_header
            .as_ref()
            .map(|p| format!("file://{}", p.display()))
    }

    pub fn state_description(&self) -> String {
        if !self.installed {
            return if self.owned_via_account {
                "Not Installed".to_string()
            } else {
                "Unknown".to_string()
            };
        }
        decode_state_flags(self.state_flags)
    }
}

/// Decodes Steam `appmanifest_*.acf` `StateFlags` bitmask into readable labels.
pub fn decode_state_flags(flags: u32) -> String {
    if flags == 0 {
        return "Uninstalled".to_string();
    }
    let mut parts = Vec::new();
    if flags & 4 != 0 {
        parts.push("Installed");
    }
    if flags & 2 != 0 {
        parts.push("Update Required");
    }
    if flags & 1 != 0 {
        parts.push("Invalid");
    }
    if flags & 8 != 0 {
        parts.push("Encrypted");
    }
    if flags & 16 != 0 {
        parts.push("Locked");
    }
    if flags & 32 != 0 {
        parts.push("Files Missing");
    }
    if flags & 64 != 0 {
        parts.push("App Running");
    }
    if flags & 128 != 0 {
        parts.push("Files Corrupt");
    }
    if flags & 256 != 0 {
        parts.push("Update Running");
    }
    if flags & 512 != 0 {
        parts.push("Update Paused");
    }
    if flags & 1024 != 0 {
        parts.push("Update Started");
    }
    if flags & 2048 != 0 {
        parts.push("Uninstalling");
    }
    if flags & 4096 != 0 {
        parts.push("Backup Running");
    }
    if flags & 65536 != 0 {
        parts.push("Reconfiguring");
    }
    if flags & 131072 != 0 {
        parts.push("Validating");
    }
    if flags & 262144 != 0 {
        parts.push("Adding Files");
    }
    if flags & 524288 != 0 {
        parts.push("Preallocating");
    }
    if flags & 1048576 != 0 {
        parts.push("Downloading");
    }
    if flags & 2097152 != 0 {
        parts.push("Staging");
    }
    if flags & 4194304 != 0 {
        parts.push("Committing");
    }
    if flags & 8388608 != 0 {
        parts.push("Update Stopping");
    }
    if parts.is_empty() {
        format!("Flags ({flags})")
    } else {
        parts.join(" · ")
    }
}

#[derive(Debug, Clone, Default)]
pub struct LocalSteamInfo {
    pub steam_root: Option<PathBuf>,
    pub library_paths: Vec<PathBuf>,
    pub steam_binary: Option<PathBuf>,
    pub proton_versions: Vec<String>,
    pub games: Vec<GameEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PersonaStatus {
    #[default]
    Offline,
    Online,
    Busy,
    Away,
    Snooze,
    LookingToTrade,
    LookingToPlay,
    Invisible,
}

impl PersonaStatus {
    pub fn from_steam_u32(v: u32) -> Self {
        match v {
            1 => Self::Online,
            2 => Self::Busy,
            3 => Self::Away,
            4 => Self::Snooze,
            5 => Self::LookingToTrade,
            6 => Self::LookingToPlay,
            7 => Self::Invisible,
            _ => Self::Offline,
        }
    }

    pub fn to_steam_i32(self) -> i32 {
        match self {
            Self::Offline => 0,
            Self::Online => 1,
            Self::Busy => 2,
            Self::Away => 3,
            Self::Snooze => 4,
            Self::LookingToTrade => 5,
            Self::LookingToPlay => 6,
            Self::Invisible => 7,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Offline => "Offline",
            Self::Online => "Online",
            Self::Busy => "Busy",
            Self::Away => "Away",
            Self::Snooze => "Snooze",
            Self::LookingToTrade => "Looking to Trade",
            Self::LookingToPlay => "Looking to Play",
            Self::Invisible => "Invisible",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FriendEntry {
    pub steam_id: u64,
    pub persona_name: String,
    pub avatar_hash: Option<String>,
    pub status: PersonaStatus,
    pub game_id: u32,
    pub game_name: Option<String>,
    pub rich_presence: Option<String>,
    pub last_seen_online: Option<i64>,
    pub unread_count: u32,
}

impl FriendEntry {
    pub fn is_in_game(&self) -> bool {
        self.game_id != 0 || self.game_name.as_ref().is_some_and(|g| !g.is_empty())
    }

    pub fn avatar_url(&self) -> Option<String> {
        let hash = self.avatar_hash.as_deref()?;
        if hash.is_empty() || hash.chars().all(|c| c == '0') {
            return None;
        }
        Some(format!("https://avatars.steamstatic.com/{hash}_medium.jpg"))
    }
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub from_steam_id: u64,
    pub sender_name: String,
    pub text: String,
    pub timestamp: i64,
    pub is_outgoing: bool,
}

#[derive(Debug, Clone, Default)]
pub enum CmConnectionState {
    #[default]
    Disconnected,
    Connecting,
    Anonymous {
        server_count: usize,
        steam_id: u64,
    },
    SignedIn {
        server_count: usize,
        steam_id: u64,
        account_name: String,
        persona_name: String,
        avatar_hash: Option<String>,
    },
    Error(String),
}

impl CmConnectionState {
    pub fn is_signed_in(&self) -> bool {
        matches!(self, Self::SignedIn { .. })
    }

    pub fn is_connected(&self) -> bool {
        matches!(self, Self::Anonymous { .. } | Self::SignedIn { .. })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardKind {
    DeviceCode,
    EmailCode,
    DeviceConfirmation,
}

#[derive(Debug, Clone, Default)]
pub enum LoginFlowState {
    #[default]
    Idle,
    Working(String),
    QrReady {
        url: String,
        status: String,
    },
    NeedsGuardCode {
        kind: Option<GuardKind>,
        allow_device: bool,
        allow_email: bool,
        message: String,
    },
    NeedsMobileConfirm {
        message: String,
    },
    Success {
        account_name: String,
        steam_id: u64,
    },
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct StoreAppSummary {
    pub appid: u32,
    pub name: String,
    pub header_image: String,
    pub discounted: bool,
    pub discount_percent: u32,
    pub final_price_cents: Option<u64>,
    pub original_price_cents: Option<u64>,
    pub currency: String,
    pub windows: bool,
    pub mac: bool,
    pub linux: bool,
}

impl StoreAppSummary {
    pub fn price_label(&self) -> String {
        match self.final_price_cents {
            Some(0) => "Free".to_string(),
            Some(cents) => format_price(cents, &self.currency),
            None => "View".to_string(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct StoreFeatured {
    pub specials: Vec<StoreAppSummary>,
    pub top_sellers: Vec<StoreAppSummary>,
    pub new_releases: Vec<StoreAppSummary>,
    pub coming_soon: Vec<StoreAppSummary>,
}

#[derive(Debug, Clone)]
pub struct StoreScreenshot {
    pub thumbnail_url: String,
    pub full_url: String,
}

#[derive(Debug, Clone)]
pub struct StoreReviewSnippet {
    pub author_playtime_hrs: f32,
    pub voted_up: bool,
    pub text: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Default)]
pub struct StoreAppDetails {
    pub appid: u32,
    pub name: String,
    pub app_type: String,
    pub short_description: String,
    pub about_text: String,
    pub header_image: String,
    pub background_image: String,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub release_date: String,
    pub price_formatted: Option<String>,
    pub discount_percent: u32,
    pub is_free: bool,
    pub genres: Vec<String>,
    pub categories: Vec<String>,
    pub screenshots: Vec<StoreScreenshot>,
    pub metacritic_score: Option<u32>,
    pub windows: bool,
    pub mac: bool,
    pub linux: bool,
    pub website: Option<String>,
    pub review_summary: Option<String>,
    pub total_positive: u64,
    pub total_negative: u64,
    pub reviews: Vec<StoreReviewSnippet>,
    pub current_players: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct NewsItem {
    pub gid: String,
    pub appid: u32,
    pub app_name: String,
    pub title: String,
    pub url: String,
    pub author: String,
    pub contents: String,
    pub feedlabel: String,
    pub date: i64,
}

#[derive(Debug, Clone)]
pub struct DepotMetadata {
    pub depot_id: u32,
    pub name: String,
    pub os_list: Option<String>,
    pub max_size: Option<u64>,
    pub public_manifest_id: Option<u64>,
    pub branch_manifests: Vec<(String, u64)>,
    pub is_dlc_or_shared: bool,
    pub shared_install: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct AppBranchInfo {
    pub name: String,
    pub build_id: Option<u32>,
    pub time_updated: Option<i64>,
    pub description: Option<String>,
    pub pwd_required: bool,
}

#[derive(Debug, Clone)]
pub struct AppDepotInspection {
    pub appid: u32,
    pub name: String,
    pub app_type: String,
    pub change_number: u32,
    pub latest_public_build_id: Option<u32>,
    pub branches: Vec<AppBranchInfo>,
    pub depots: Vec<DepotMetadata>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadStatus {
    Queued,
    Resolving,
    Downloading,
    Verifying,
    Completed,
    Failed(String),
    Cancelled,
}

impl DownloadStatus {
    pub fn label(&self) -> &str {
        match self {
            Self::Queued => "Queued",
            Self::Resolving => "Resolving Manifest & CDN",
            Self::Downloading => "Downloading",
            Self::Verifying => "Verifying",
            Self::Completed => "Completed",
            Self::Failed(_) => "Failed",
            Self::Cancelled => "Cancelled",
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self,
            Self::Queued | Self::Resolving | Self::Downloading | Self::Verifying
        )
    }
}

#[derive(Debug, Clone)]
pub struct DownloadTask {
    pub id: u64,
    pub appid: u32,
    pub name: String,
    pub depot_id: u32,
    pub branch: String,
    pub manifest_id: Option<u64>,
    pub target_dir: PathBuf,
    pub status: DownloadStatus,
    pub bytes_downloaded: u64,
    pub total_bytes: u64,
    pub files_completed: u64,
    pub total_files: u64,
    pub speed_bps: f64,
    pub current_file: String,
    pub speed_history: Vec<f32>,
    pub error: Option<String>,
}

impl DownloadTask {
    pub fn progress(&self) -> f32 {
        if self.total_bytes == 0 {
            if self.status == DownloadStatus::Completed {
                1.0
            } else {
                0.0
            }
        } else {
            (self.bytes_downloaded as f64 / self.total_bytes as f64).clamp(0.0, 1.0) as f32
        }
    }
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub message: String,
    pub is_error: bool,
    pub created_at: std::time::Instant,
}

// Formatting helpers

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;
    let b = bytes as f64;
    if b >= TB {
        format!("{:.2} TB", b / TB)
    } else if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn format_speed(bps: f64) -> String {
    if bps <= 0.0 {
        "0 B/s".to_string()
    } else {
        format!("{}/s", format_bytes(bps as u64))
    }
}

pub fn format_playtime(mins: u32) -> String {
    if mins == 0 {
        "Unplayed".to_string()
    } else if mins < 60 {
        format!("{mins} min")
    } else {
        let hrs = mins as f64 / 60.0;
        if hrs >= 100.0 {
            format!("{:.0} hrs", hrs)
        } else {
            format!("{:.1} hrs", hrs)
        }
    }
}

pub fn format_unix_date(ts: Option<i64>) -> String {
    let Some(t) = ts.filter(|&v| v > 0) else {
        return "Never".to_string();
    };
    chrono::DateTime::from_timestamp(t, 0)
        .map(|dt| dt.format("%b %d, %Y").to_string())
        .unwrap_or_else(|| "Unknown".to_string())
}

pub fn format_unix_time(ts: i64) -> String {
    chrono::DateTime::from_timestamp(ts, 0)
        .map(|dt| dt.with_timezone(&chrono::Local).format("%H:%M").to_string())
        .unwrap_or_default()
}

pub fn format_price(cents: u64, currency: &str) -> String {
    let symbol = match currency {
        "USD" => "$",
        "EUR" => "€",
        "GBP" => "£",
        "JPY" => "¥",
        _ => "",
    };
    if currency == "JPY" {
        return format!("{symbol}{}", cents / 100);
    }
    if symbol.is_empty() {
        format!("{:.2} {currency}", cents as f64 / 100.0)
    } else {
        format!("{symbol}{:.2}", cents as f64 / 100.0)
    }
}
