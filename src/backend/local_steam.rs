use crate::models::{GameEntry, InstalledDepotInfo, LaunchMode, LocalSteamInfo};
use keyvalues_parser::{Obj, Value, Vdf};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Locate Steam root installation on Linux without reading any credential files.
pub fn find_steam_root(override_path: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = override_path
        && p.join("steamapps").is_dir()
    {
        return Some(p.to_path_buf());
    }
    let home = directories::BaseDirs::new()?.home_dir().to_path_buf();
    let candidates = [
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        home.join(".steam/root"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ];
    candidates
        .into_iter()
        .find(|p| p.join("steamapps").is_dir())
}

/// Locate the Steam launcher binary (respects custom wrappers on PATH like `~/.local/bin/steam`).
pub fn find_steam_binary() -> Option<PathBuf> {
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join("steam");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let fallbacks = ["/usr/bin/steam", "/usr/games/steam"];
    fallbacks
        .into_iter()
        .map(PathBuf::from)
        .find(|p| p.is_file())
}

/// Scan local Steam library folders, app manifests, Proton runtimes, compatdata, and local artwork.
/// Never touches `loginusers.vdf`, `config.vdf`, or any credential files.
pub fn scan_local_steam(
    override_root: Option<&Path>,
    extra_libraries: &[PathBuf],
) -> LocalSteamInfo {
    let steam_root = find_steam_root(override_root);
    let steam_binary = find_steam_binary();

    let mut lib_set: Vec<PathBuf> = Vec::new();
    let mut seen_canonical: HashSet<PathBuf> = HashSet::new();

    let mut push_lib = |p: PathBuf| {
        if !p.join("steamapps").is_dir() {
            return;
        }
        let canon = std::fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        if seen_canonical.insert(canon) {
            lib_set.push(p);
        }
    };

    if let Some(root) = &steam_root {
        push_lib(root.clone());
        let vdf_path = root.join("steamapps/libraryfolders.vdf");
        if let Ok(content) = std::fs::read_to_string(&vdf_path) {
            for lib_path in parse_libraryfolders_vdf(&content) {
                push_lib(lib_path);
            }
        }
    }
    for extra in extra_libraries {
        push_lib(extra.clone());
    }

    let mut games: Vec<GameEntry> = Vec::new();
    let mut seen_appids: HashSet<u32> = HashSet::new();
    let mut proton_versions: Vec<String> = Vec::new();

    let librarycache_root = steam_root.as_ref().map(|r| r.join("appcache/librarycache"));

    for lib in &lib_set {
        let steamapps = lib.join("steamapps");
        let common_dir = steamapps.join("common");
        if let Ok(entries) = std::fs::read_dir(&common_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("Proton") || name.starts_with("SteamLinuxRuntime") {
                    proton_versions.push(name);
                }
            }
        }

        let Ok(entries) = std::fs::read_dir(&steamapps) else {
            continue;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name().to_string_lossy().to_string();
            if !(file_name.starts_with("appmanifest_") && file_name.ends_with(".acf")) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            let Ok(mut game) = parse_appmanifest_acf(&text, lib) else {
                continue;
            };
            if !seen_appids.insert(game.appid) {
                continue;
            }

            let compat_dir = steamapps.join("compatdata").join(game.appid.to_string());
            if compat_dir.join("pfx/drive_c").is_dir() || compat_dir.join("version").is_file() {
                game.has_compatdata = true;
                game.compat_tool_hint = detect_compat_hint(&compat_dir);
                game.compat_path = Some(compat_dir);
            }

            if let Some(install_path) = game.full_install_path() {
                game.executable_hint = find_executable_hint(&install_path);
            }

            if let Some(cache_root) = &librarycache_root {
                resolve_local_artwork(&mut game, cache_root);
            }

            games.push(game);
        }
    }

    proton_versions.sort();
    proton_versions.dedup();
    games.sort_by_key(|a| a.name.to_lowercase());

    LocalSteamInfo {
        steam_root,
        library_paths: lib_set,
        steam_binary,
        proton_versions,
        games,
    }
}

/// Parses `libraryfolders.vdf` (both modern `"0" { "path" "..." }` and legacy `"1" "/path"` formats).
pub fn parse_libraryfolders_vdf(input: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let Ok(vdf) = keyvalues_parser::parse(input).map(Vdf::from) else {
        return paths;
    };
    let Some(obj) = vdf.value.get_obj() else {
        return paths;
    };
    for (key, vals) in obj.iter() {
        if !key.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        for val in vals {
            match val {
                Value::Str(s) => paths.push(PathBuf::from(s.as_ref())),
                Value::Obj(inner) => {
                    if let Some(p) = get_str(inner, "path") {
                        paths.push(PathBuf::from(p));
                    }
                }
            }
        }
    }
    paths
}

/// Parses a Steam `appmanifest_<appid>.acf` file into a `GameEntry`.
pub fn parse_appmanifest_acf(input: &str, library_path: &Path) -> Result<GameEntry, String> {
    let vdf = keyvalues_parser::parse(input)
        .map(Vdf::from)
        .map_err(|e| format!("ACF parse error: {e}"))?;
    let obj = vdf
        .value
        .get_obj()
        .ok_or_else(|| "ACF root is not an object".to_string())?;

    let appid = get_u32(obj, "appid").ok_or_else(|| "Missing appid".to_string())?;
    let name = get_str(obj, "name").unwrap_or_else(|| format!("App {appid}"));
    let install_dir = get_str(obj, "installdir");
    let state_flags = get_u32(obj, "StateFlags").unwrap_or(0);
    let size_on_disk = get_u64(obj, "SizeOnDisk").unwrap_or(0);
    let staging_size = get_u64(obj, "StagingSize").unwrap_or(0);
    let bytes_to_download = get_u64(obj, "BytesToDownload").unwrap_or(0);
    let bytes_downloaded = get_u64(obj, "BytesDownloaded").unwrap_or(0);
    let build_id = get_u32(obj, "buildid");
    let target_build_id = get_u32(obj, "TargetBuildID");
    let last_played = get_i64(obj, "LastPlayed").filter(|&v| v > 0);
    let last_updated = get_i64(obj, "LastUpdated").filter(|&v| v > 0);

    let mut installed_depots = Vec::new();
    if let Some(depots_obj) = obj
        .get("InstalledDepots")
        .and_then(|v| v.first())
        .and_then(|v| v.get_obj())
    {
        for (depot_key, depot_vals) in depots_obj.iter() {
            let Ok(depot_id) = depot_key.parse::<u32>() else {
                continue;
            };
            if let Some(d_obj) = depot_vals.first().and_then(|v| v.get_obj()) {
                installed_depots.push(InstalledDepotInfo {
                    depot_id,
                    manifest_id: get_u64(d_obj, "manifest").unwrap_or(0),
                    size: get_u64(d_obj, "size").unwrap_or(0),
                });
            }
        }
        installed_depots.sort_by_key(|d| d.depot_id);
    }

    let is_tool_or_runtime = is_runtime_or_tool(appid, &name);

    Ok(GameEntry {
        appid,
        name,
        installed: true,
        owned_via_account: false,
        is_tool_or_runtime,
        install_dir,
        library_path: Some(library_path.to_path_buf()),
        size_on_disk,
        staging_size,
        bytes_to_download,
        bytes_downloaded,
        build_id,
        target_build_id,
        last_played,
        last_updated,
        state_flags,
        installed_depots,
        ..Default::default()
    })
}

pub fn is_runtime_or_tool(appid: u32, name: &str) -> bool {
    let known_tools = [
        228980,  // Steamworks Common Redistributables
        1070560, // Steam Linux Runtime 1.0 (scout)
        1391110, // Steam Linux Runtime 2.0 (soldier)
        1628350, // Steam Linux Runtime 3.0 (sniper)
        4183110, // Steam Linux Runtime 4.0
        1493710, // Proton Experimental
        2180100, // Proton Hotfix
        2805730, // Proton 9.0
        3146520, // Steam/Proton tool
        2348590, // Proton 8.0
        1887720, // Proton 7.0
    ];
    if known_tools.contains(&appid) {
        return true;
    }
    let lower = name.to_lowercase();
    lower.starts_with("proton ")
        || lower.starts_with("proton -")
        || lower.contains("steam linux runtime")
        || lower.contains("steamworks common redistributables")
}

fn detect_compat_hint(compat_dir: &Path) -> Option<String> {
    let ver_file = compat_dir.join("version");
    if let Ok(text) = std::fs::read_to_string(ver_file) {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return Some(format!("Proton {trimmed}"));
        }
    }
    let cfg_file = compat_dir.join("config_info");
    if let Ok(text) = std::fs::read_to_string(cfg_file)
        && let Some(first_line) = text.lines().next()
    {
        let trimmed = first_line.trim();
        if !trimmed.is_empty() {
            return Some(format!("Proton ({trimmed})"));
        }
    }
    Some("Proton prefix".to_string())
}

fn find_executable_hint(install_dir: &Path) -> Option<PathBuf> {
    let Ok(entries) = std::fs::read_dir(install_dir) else {
        return None;
    };
    let mut best: Option<PathBuf> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let lower = name.to_lowercase();
        if lower.ends_with(".sh") || lower.ends_with(".x86_64") || lower.ends_with(".bin.x86_64") {
            return Some(path);
        }
        if lower.ends_with(".exe")
            && !lower.contains("unins")
            && !lower.contains("crash")
            && !lower.contains("setup")
            && !lower.contains("vc_redist")
        {
            best = Some(path);
        }
    }
    best
}

fn resolve_local_artwork(game: &mut GameEntry, cache_root: &Path) {
    let app_dir = cache_root.join(game.appid.to_string());
    if app_dir.is_dir() {
        let mut search_dirs = vec![app_dir.clone()];
        // Newer Steam clients store updated assets inside SHA-1 hash subdirectories.
        if let Ok(entries) = std::fs::read_dir(&app_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    search_dirs.push(p);
                }
            }
        }
        for dir in &search_dirs {
            if game.local_header.is_none() {
                for name in ["header.jpg", "library_header.jpg"] {
                    let p = dir.join(name);
                    if p.is_file() {
                        game.local_header = Some(p);
                        break;
                    }
                }
            }
            if game.local_capsule.is_none() {
                for name in ["library_600x900.jpg", "library_capsule.jpg"] {
                    let p = dir.join(name);
                    if p.is_file() {
                        game.local_capsule = Some(p);
                        break;
                    }
                }
            }
            if game.local_hero.is_none() {
                let p = dir.join("library_hero.jpg");
                if p.is_file() {
                    game.local_hero = Some(p);
                }
            }
            if game.local_logo.is_none() {
                let p = dir.join("logo.png");
                if p.is_file() {
                    game.local_logo = Some(p);
                }
            }
            if game.local_icon.is_none()
                && let Ok(files) = std::fs::read_dir(dir)
            {
                for f in files.flatten() {
                    let path = f.path();
                    if !path.is_file() {
                        continue;
                    }
                    let fname = f.file_name().to_string_lossy().to_string();
                    // Steam stores each app's 32x32 sidebar icon as `<40-hex-sha1>.jpg`
                    if fname.len() == 44
                        && fname.ends_with(".jpg")
                        && fname[..40].chars().all(|c| c.is_ascii_hexdigit())
                    {
                        game.local_icon = Some(path);
                        break;
                    }
                }
            }
        }
    } else {
        // Legacy flat naming fallback
        let id = game.appid;
        let header = cache_root.join(format!("{id}_header.jpg"));
        if header.is_file() {
            game.local_header = Some(header);
        }
        let capsule = cache_root.join(format!("{id}_library_600x900.jpg"));
        if capsule.is_file() {
            game.local_capsule = Some(capsule);
        }
        let hero = cache_root.join(format!("{id}_library_hero.jpg"));
        if hero.is_file() {
            game.local_hero = Some(hero);
        }
        let logo = cache_root.join(format!("{id}_logo.png"));
        if logo.is_file() {
            game.local_logo = Some(logo);
        }
    }
}

/// Launch a game using hybrid Steam protocol (`steam steam://rungameid/<appid>`)
/// or direct executable fallback when requested and available.
pub fn launch_game(
    game: &GameEntry,
    steam_binary: Option<&Path>,
    mode: LaunchMode,
) -> Result<String, String> {
    if mode == LaunchMode::DirectWhenPossible
        && let Some(exe) = &game.executable_hint
        && exe.extension().is_some_and(|e| e == "sh" || e == "x86_64")
    {
        let mut cmd = Command::new(exe);
        if let Some(parent) = exe.parent() {
            cmd.current_dir(parent);
        }
        cmd.env("SteamAppId", game.appid.to_string())
            .env("SteamGameId", game.appid.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to launch {}: {e}", exe.display()))?;
        return Ok(format!("Launched {} directly", game.name));
    }

    let uri = format!("steam://rungameid/{}", game.appid);
    spawn_steam_uri(&uri, steam_binary)?;
    Ok(format!("Launching {} via Steam", game.name))
}

pub fn spawn_steam_uri(uri: &str, steam_binary: Option<&Path>) -> Result<(), String> {
    let bin = steam_binary
        .map(Path::to_path_buf)
        .or_else(find_steam_binary);
    if let Some(steam) = bin {
        Command::new(steam)
            .arg(uri)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to invoke steam wrapper: {e}"))?;
        Ok(())
    } else {
        open::that(uri).map_err(|e| format!("No steam binary found and URI open failed: {e}"))
    }
}

/// Write a Steam-compatible `appmanifest_<appid>.acf` for a depot downloaded by OxideSteam.
pub fn write_appmanifest_acf(
    library_dir: &Path,
    appid: u32,
    name: &str,
    install_dir_name: &str,
    build_id: u32,
    depots: &[(u32, u64, u64)],
) -> Result<PathBuf, String> {
    let steamapps = library_dir.join("steamapps");
    std::fs::create_dir_all(&steamapps)
        .map_err(|e| format!("Failed to create steamapps dir: {e}"))?;
    let total_size: u64 = depots.iter().map(|(_, _, sz)| *sz).sum();
    let now = chrono::Utc::now().timestamp();
    let escaped_name = name.replace('"', "'");
    let escaped_dir = install_dir_name.replace('"', "'");

    let mut depot_block = String::new();
    for (depot_id, manifest_id, size) in depots {
        depot_block.push_str(&format!(
            "\t\t\"{depot_id}\"\n\t\t{{\n\t\t\t\"manifest\"\t\t\"{manifest_id}\"\n\t\t\t\"size\"\t\t\"{size}\"\n\t\t}}\n"
        ));
    }

    let content = format!(
        "\"AppState\"\n{{\n\
         \t\"appid\"\t\t\"{appid}\"\n\
         \t\"Universe\"\t\t\"1\"\n\
         \t\"name\"\t\t\"{escaped_name}\"\n\
         \t\"StateFlags\"\t\t\"4\"\n\
         \t\"installdir\"\t\t\"{escaped_dir}\"\n\
         \t\"LastUpdated\"\t\t\"{now}\"\n\
         \t\"SizeOnDisk\"\t\t\"{total_size}\"\n\
         \t\"StagingSize\"\t\t\"0\"\n\
         \t\"buildid\"\t\t\"{build_id}\"\n\
         \t\"InstalledDepots\"\n\t{{\n{depot_block}\t}}\n\
         }}\n"
    );

    let out_path = steamapps.join(format!("appmanifest_{appid}.acf"));
    let tmp_path = steamapps.join(format!("appmanifest_{appid}.acf.tmp"));
    std::fs::write(&tmp_path, content).map_err(|e| format!("Failed writing manifest: {e}"))?;
    std::fs::rename(&tmp_path, &out_path)
        .map_err(|e| format!("Failed finalizing manifest: {e}"))?;
    Ok(out_path)
}

/// Scans Steam's local screenshot folders (`userdata/<id>/760/remote/<appid>/screenshots/`)
/// strictly for image files (`.jpg`/`.jpeg`/`.png`) — never reading credentials or configs.
pub fn scan_local_screenshots(steam_root: &Path, appid: u32) -> Vec<PathBuf> {
    let mut shots = Vec::new();
    let userdata = steam_root.join("userdata");
    let Ok(users) = std::fs::read_dir(&userdata) else {
        return shots;
    };
    for user in users.flatten() {
        let dir = user
            .path()
            .join("760")
            .join("remote")
            .join(appid.to_string())
            .join("screenshots");
        let Ok(files) = std::fs::read_dir(&dir) else {
            continue;
        };
        for f in files.flatten() {
            let p = f.path();
            if p.is_file()
                && p.extension().is_some_and(|e| {
                    let s = e.to_string_lossy().to_ascii_lowercase();
                    s == "jpg" || s == "jpeg" || s == "png"
                })
            {
                shots.push(p);
            }
        }
    }
    shots.sort();
    shots.reverse();
    shots.truncate(24);
    shots
}

fn get_str(obj: &Obj<'_>, key: &str) -> Option<String> {
    obj.get(key)
        .and_then(|v| v.first())
        .and_then(|v| v.get_str())
        .map(|s| s.to_string())
}

fn get_u32(obj: &Obj<'_>, key: &str) -> Option<u32> {
    get_str(obj, key)?.parse().ok()
}

fn get_u64(obj: &Obj<'_>, key: &str) -> Option<u64> {
    get_str(obj, key)?.parse().ok()
}

fn get_i64(obj: &Obj<'_>, key: &str) -> Option<i64> {
    get_str(obj, key)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modern_libraryfolders_vdf() {
        let vdf = r#"
"libraryfolders"
{
    "0"
    {
        "path"      "/home/test/.local/share/Steam"
        "label"     ""
        "apps"
        {
            "440"   "32000000000"
        }
    }
    "1"
    {
        "path"      "/mnt/games/SteamLibrary"
    }
}
"#;
        let libs = parse_libraryfolders_vdf(vdf);
        assert_eq!(libs.len(), 2);
        assert_eq!(libs[0], PathBuf::from("/home/test/.local/share/Steam"));
        assert_eq!(libs[1], PathBuf::from("/mnt/games/SteamLibrary"));
    }

    #[test]
    fn parses_appmanifest_acf_with_depots() {
        let acf = r#"
"AppState"
{
    "appid"         "105600"
    "name"          "Terraria"
    "StateFlags"    "4"
    "installdir"    "Terraria"
    "LastUpdated"   "1796999709"
    "LastPlayed"    "1795879899"
    "SizeOnDisk"    "840040963"
    "buildid"       "27049944"
    "TargetBuildID" "27049944"
    "InstalledDepots"
    {
        "105602"
        {
            "manifest"  "1029489656982406569"
            "size"      "840040963"
        }
    }
}
"#;
        let entry = parse_appmanifest_acf(acf, Path::new("/steam")).unwrap();
        assert_eq!(entry.appid, 105600);
        assert_eq!(entry.name, "Terraria");
        assert_eq!(entry.size_on_disk, 840_040_963);
        assert_eq!(entry.build_id, Some(27_049_944));
        assert!(!entry.needs_update());
        assert_eq!(entry.installed_depots.len(), 1);
        assert_eq!(entry.installed_depots[0].depot_id, 105602);
        assert_eq!(
            entry.installed_depots[0].manifest_id,
            1_029_489_656_982_406_569
        );
    }

    #[test]
    fn detects_update_flag_and_build_mismatch() {
        let acf = r#"
"AppState"
{
    "appid"         "730"
    "name"          "Counter-Strike 2"
    "StateFlags"    "6"
    "installdir"    "Counter-Strike Global Offensive"
    "buildid"       "100"
    "TargetBuildID" "101"
}
"#;
        let entry = parse_appmanifest_acf(acf, Path::new("/steam")).unwrap();
        assert!(entry.needs_update());
        assert!(entry.state_description().contains("Update Required"));
    }

    #[test]
    fn classifies_proton_and_runtime_tools() {
        assert!(is_runtime_or_tool(1493710, "Proton Experimental"));
        assert!(is_runtime_or_tool(9999999, "Proton 10.0 (Beta)"));
        assert!(is_runtime_or_tool(9999998, "Steam Linux Runtime 3.0"));
        assert!(!is_runtime_or_tool(105600, "Terraria"));
    }
}
