use crate::models::{AppSettings, GameEntry};
use egui::Color32;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltinPluginMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub author: &'static str,
    pub description: &'static str,
    pub permissions: &'static [&'static str],
    pub category: &'static str,
}

pub const BUILTIN_PLUGINS: &[BuiltinPluginMeta] = &[
    BuiltinPluginMeta {
        id: "protondb",
        name: "ProtonDB Compatibility",
        version: "1.0.0",
        author: "OxideSteam",
        description: "Fetches community ProtonDB compatibility tiers (Platinum–Borked) for games in your library and links directly to reports.",
        permissions: &["network", "library"],
        category: "Compatibility",
    },
    BuiltinPluginMeta {
        id: "quick-links",
        name: "SteamDB & PCGamingWiki",
        version: "1.0.0",
        author: "OxideSteam",
        description: "Adds one-click SteamDB, PCGamingWiki, and Steam Community Hub links on Game Detail and Store pages.",
        permissions: &["library"],
        category: "Discovery",
    },
    BuiltinPluginMeta {
        id: "launch-tools",
        name: "MangoHud & GameMode",
        version: "1.0.0",
        author: "OxideSteam",
        description: "Detects installed Linux gaming utilities (mangohud, gamemoderun, gamescope) and adds per-game toggle chips for direct launches.",
        permissions: &["launch_args"],
        category: "Performance",
    },
    BuiltinPluginMeta {
        id: "storage-analyzer",
        name: "Steam Storage Analyzer",
        version: "1.0.0",
        author: "OxideSteam",
        description: "Inspects shadercache, compatdata, downloading, and workshop disk usage across detected Steam libraries.",
        permissions: &["library"],
        category: "Maintenance",
    },
    BuiltinPluginMeta {
        id: "collections-notes",
        name: "Collections, Notes & Launch Args",
        version: "1.0.0",
        author: "OxideSteam",
        description: "Unlocks custom library collections, per-game personal notes, launch flags, and custom environment variables.",
        permissions: &["library", "launch_args"],
        category: "Organization",
    },
    BuiltinPluginMeta {
        id: "theme-studio",
        name: "Theme Studio & Compact Mode",
        version: "1.0.0",
        author: "OxideSteam",
        description: "Live accent palette presets (Steam Classic, Oxide Ember, Midnight Violet, Emerald Deck, High Contrast) and compact library rows.",
        permissions: &["theme"],
        category: "Appearance",
    },
];

pub fn is_builtin_enabled(settings: &AppSettings, id: &str) -> bool {
    !settings.disabled_builtin_plugins.iter().any(|d| d == id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PluginActionKind {
    #[default]
    Url,
    OpenPath,
    Command,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginAction {
    pub label: String,
    #[serde(default)]
    pub kind: PluginActionKind,
    pub target: String,
    #[serde(default)]
    pub args: Vec<String>,
    /// Optional AppID allowlist; empty means all games.
    #[serde(default)]
    pub appids: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginLink {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_author")]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub game_actions: Vec<PluginAction>,
    #[serde(default)]
    pub store_links: Vec<PluginLink>,
    #[serde(default)]
    pub quick_links: Vec<PluginLink>,
    #[serde(default)]
    pub launch_env: Vec<(String, String)>,
    #[serde(default)]
    pub launch_args_prefix: Vec<String>,
    #[serde(default)]
    pub theme_accent: Option<String>,
}

fn default_version() -> String {
    "0.1.0".to_string()
}

fn default_author() -> String {
    "Community".to_string()
}

#[derive(Debug, Clone)]
pub struct LoadedPlugin {
    pub manifest: PluginManifest,
    pub path: PathBuf,
}

impl LoadedPlugin {
    pub fn has_exec_permission(&self) -> bool {
        self.manifest
            .permissions
            .iter()
            .any(|p| p.eq_ignore_ascii_case("exec"))
            || self
                .manifest
                .game_actions
                .iter()
                .any(|a| a.kind == PluginActionKind::Command)
    }

    pub fn matches_game(&self, action: &PluginAction, appid: u32) -> bool {
        action.appids.is_empty() || action.appids.contains(&appid)
    }
}

pub fn plugins_dir() -> PathBuf {
    crate::backend::config::config_dir().join("plugins")
}

/// Scans `<config_dir>/plugins/*/plugin.json` and returns valid manifests sorted by name.
pub fn scan_external_plugins() -> (Vec<LoadedPlugin>, Vec<String>) {
    scan_external_plugins_in(&plugins_dir())
}

pub fn scan_external_plugins_in(dir: &Path) -> (Vec<LoadedPlugin>, Vec<String>) {
    let mut loaded = Vec::new();
    let mut errors = Vec::new();

    let Ok(entries) = std::fs::read_dir(dir) else {
        return (loaded, errors);
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        let manifest_path = p.join("plugin.json");
        if !manifest_path.is_file() {
            continue;
        }
        match std::fs::read_to_string(&manifest_path) {
            Ok(raw) => match serde_json::from_str::<PluginManifest>(&raw) {
                Ok(m) => {
                    if m.id.trim().is_empty() || m.name.trim().is_empty() {
                        errors.push(format!(
                            "{}: plugin 'id' and 'name' must not be empty",
                            manifest_path.display()
                        ));
                        continue;
                    }
                    loaded.push(LoadedPlugin {
                        manifest: m,
                        path: manifest_path,
                    });
                }
                Err(e) => errors.push(format!("{}: {e}", manifest_path.display())),
            },
            Err(e) => errors.push(format!("{}: {e}", manifest_path.display())),
        }
    }
    loaded.sort_by(|a, b| {
        a.manifest
            .name
            .to_lowercase()
            .cmp(&b.manifest.name.to_lowercase())
    });
    (loaded, errors)
}

pub fn write_plugin_manifest(manifest: &PluginManifest) -> Result<PathBuf, String> {
    let clean_id: String = manifest
        .id
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if clean_id.is_empty() {
        return Err("Plugin ID must contain letters, digits, '-' or '_'".to_string());
    }
    let dir = plugins_dir().join(&clean_id);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed creating plugin dir: {e}"))?;
    let mut normalized = manifest.clone();
    normalized.id = clean_id;
    let json = serde_json::to_string_pretty(&normalized)
        .map_err(|e| format!("Failed serializing plugin manifest: {e}"))?;
    let path = dir.join("plugin.json");
    std::fs::write(&path, json).map_err(|e| format!("Failed writing plugin.json: {e}"))?;
    Ok(path)
}

pub fn write_example_plugin() -> Result<PathBuf, String> {
    let manifest = PluginManifest {
        id: "pcgw-community".to_string(),
        name: "Wiki & Mod Hub".to_string(),
        version: "1.0.0".to_string(),
        author: "OxideSteam Example".to_string(),
        description: "Sample external plugin adding Nexus Mods search, ProtonDB, and install folder shortcuts to every game.".to_string(),
        permissions: vec!["library".to_string()],
        game_actions: vec![
            PluginAction {
                label: "Nexus Search".to_string(),
                kind: PluginActionKind::Url,
                target: "https://www.nexusmods.com/games?search={name}".to_string(),
                args: Vec::new(),
                appids: Vec::new(),
            },
            PluginAction {
                label: "Install Dir".to_string(),
                kind: PluginActionKind::OpenPath,
                target: "{install_dir}".to_string(),
                args: Vec::new(),
                appids: Vec::new(),
            },
        ],
        store_links: vec![PluginLink {
            label: "ProtonDB".to_string(),
            url: "https://www.protondb.com/app/{appid}".to_string(),
        }],
        quick_links: vec![PluginLink {
            label: "Steam Status".to_string(),
            url: "https://steamstat.us/".to_string(),
        }],
        launch_env: Vec::new(),
        launch_args_prefix: Vec::new(),
        theme_accent: None,
    };
    write_plugin_manifest(&manifest)
}

pub fn remove_external_plugin(manifest_path: &Path) -> Result<(), String> {
    let Some(parent) = manifest_path.parent() else {
        return Err("Invalid plugin path".to_string());
    };
    let root = plugins_dir();
    if !parent.starts_with(&root) || parent == root {
        return Err("Refusing to remove directory outside plugins folder".to_string());
    }
    std::fs::remove_dir_all(parent).map_err(|e| format!("Failed deleting plugin folder: {e}"))
}

pub fn is_safe_http_url(url: &str) -> bool {
    let trimmed = url.trim();
    trimmed.starts_with("https://") || trimmed.starts_with("http://")
}

pub fn expand_template(
    template: &str,
    appid: u32,
    name: &str,
    install_dir: Option<&Path>,
    compat_dir: Option<&Path>,
    steam_root: Option<&Path>,
    url_encode: bool,
) -> String {
    let enc = |s: &str| {
        if url_encode {
            percent_encode_basic(s)
        } else {
            s.to_string()
        }
    };
    template
        .replace("{appid}", &appid.to_string())
        .replace("{name}", &enc(name))
        .replace(
            "{install_dir}",
            &enc(&install_dir
                .map(|p| p.display().to_string())
                .unwrap_or_default()),
        )
        .replace(
            "{compat_dir}",
            &enc(&compat_dir
                .map(|p| p.display().to_string())
                .unwrap_or_default()),
        )
        .replace(
            "{steam_root}",
            &enc(&steam_root
                .map(|p| p.display().to_string())
                .unwrap_or_default()),
        )
}

fn percent_encode_basic(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn execute_plugin_action(
    plugin: &LoadedPlugin,
    action: &PluginAction,
    game: &GameEntry,
    steam_root: Option<&Path>,
    trusted_exec: bool,
) -> Result<String, String> {
    let install = game.full_install_path();
    match action.kind {
        PluginActionKind::Url => {
            let url = expand_template(
                &action.target,
                game.appid,
                &game.name,
                install.as_deref(),
                game.compat_path.as_deref(),
                steam_root,
                true,
            );
            if !is_safe_http_url(&url) {
                return Err(format!(
                    "Blocked unsafe URL scheme in plugin '{}': only http:// and https:// are allowed",
                    plugin.manifest.name
                ));
            }
            open::that(&url).map_err(|e| format!("Failed opening URL: {e}"))?;
            Ok(format!("Opened {}", action.label))
        }
        PluginActionKind::OpenPath => {
            let raw = expand_template(
                &action.target,
                game.appid,
                &game.name,
                install.as_deref(),
                game.compat_path.as_deref(),
                steam_root,
                false,
            );
            let path = PathBuf::from(raw.trim());
            if raw.trim().is_empty() || !path.exists() {
                return Err(format!("Path does not exist: {}", path.display()));
            }
            open::that(&path).map_err(|e| format!("Failed opening path: {e}"))?;
            Ok(format!("Opened {}", path.display()))
        }
        PluginActionKind::Command => {
            if !trusted_exec {
                return Err(format!(
                    "Plugin '{}' requires explicit 'exec' trust in the Plugins Hub before running commands",
                    plugin.manifest.name
                ));
            }
            let program = action.target.trim();
            if program.is_empty() {
                return Err("Plugin command target is empty".to_string());
            }
            let args: Vec<String> = action
                .args
                .iter()
                .map(|a| {
                    expand_template(
                        a,
                        game.appid,
                        &game.name,
                        install.as_deref(),
                        game.compat_path.as_deref(),
                        steam_root,
                        false,
                    )
                })
                .collect();
            let mut cmd = Command::new(program);
            cmd.args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if let Some(dir) = install.as_deref().filter(|d| d.is_dir()) {
                cmd.current_dir(dir);
            }
            cmd.spawn()
                .map_err(|e| format!("Failed spawning plugin command '{program}': {e}"))?;
            Ok(format!("Ran {} ({})", action.label, plugin.manifest.name))
        }
    }
}

pub fn parse_hex_color(hex: &str) -> Option<Color32> {
    let s = hex.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_templates_safely() {
        let url = expand_template(
            "https://example.com/search?app={appid}&q={name}",
            730,
            "Counter-Strike 2 & Co",
            Some(Path::new("/games/CS2")),
            None,
            None,
            true,
        );
        assert_eq!(
            url,
            "https://example.com/search?app=730&q=Counter-Strike+2+%26+Co"
        );

        let raw = expand_template(
            "{install_dir}/mods",
            440,
            "Team Fortress 2",
            Some(Path::new("/steam/Team Fortress 2")),
            None,
            None,
            false,
        );
        assert_eq!(raw, "/steam/Team Fortress 2/mods");
    }

    #[test]
    fn validates_http_urls_only() {
        assert!(is_safe_http_url("https://www.protondb.com/app/440"));
        assert!(is_safe_http_url("http://localhost:8080/status"));
        assert!(!is_safe_http_url("javascript:alert(1)"));
        assert!(!is_safe_http_url("file:///etc/passwd"));
        assert!(!is_safe_http_url("steam://run/440"));
    }

    #[test]
    fn parses_hex_colors() {
        assert_eq!(
            parse_hex_color("#ff7a3d"),
            Some(Color32::from_rgb(0xff, 0x7a, 0x3d))
        );
        assert_eq!(
            parse_hex_color("38bdf8"),
            Some(Color32::from_rgb(0x38, 0xbd, 0xf8))
        );
        assert_eq!(parse_hex_color("#xyz"), None);
    }

    #[test]
    fn blocks_untrusted_exec_actions() {
        let plugin = LoadedPlugin {
            manifest: PluginManifest {
                id: "test-exec".to_string(),
                name: "Test Exec".to_string(),
                version: "1.0.0".to_string(),
                author: "Test".to_string(),
                description: String::new(),
                permissions: vec!["exec".to_string()],
                game_actions: Vec::new(),
                store_links: Vec::new(),
                quick_links: Vec::new(),
                launch_env: Vec::new(),
                launch_args_prefix: Vec::new(),
                theme_accent: None,
            },
            path: PathBuf::from("/tmp/plugin.json"),
        };
        let action = PluginAction {
            label: "Run".to_string(),
            kind: PluginActionKind::Command,
            target: "echo".to_string(),
            args: vec!["hi".to_string()],
            appids: Vec::new(),
        };
        let game = GameEntry::default();
        let err = execute_plugin_action(&plugin, &action, &game, None, false).unwrap_err();
        assert!(err.contains("trust"));
    }

    #[test]
    fn parses_and_loads_plugin_manifest() {
        let tmp = std::env::temp_dir().join(format!("oxidesteam_plug_test_{}", std::process::id()));
        let sub = tmp.join("demo");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(
            sub.join("plugin.json"),
            r#"{
                "id": "demo",
                "name": "Demo Plugin",
                "version": "0.2.0",
                "author": "Tester",
                "description": "Adds demo link",
                "permissions": ["library"],
                "game_actions": [
                    { "label": "Lookup", "kind": "url", "target": "https://example.com/{appid}" }
                ]
            }"#,
        )
        .unwrap();
        let (loaded, errs) = scan_external_plugins_in(&tmp);
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(errs.is_empty());
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].manifest.id, "demo");
        assert!(!loaded[0].has_exec_permission());
    }
}
