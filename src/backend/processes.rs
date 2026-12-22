use crate::models::{DedicatedServerConfig, ServerPreset, StorageBreakdown};
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const MAX_CONSOLE_LINES: usize = 350;

#[derive(Debug, Clone, Default)]
pub struct DetectedGamingTools {
    pub mangohud: Option<PathBuf>,
    pub gamemoderun: Option<PathBuf>,
    pub gamescope: Option<PathBuf>,
    pub steamcmd: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManagedKind {
    Game { appid: u32 },
    Server { config_id: u64 },
}

#[derive(Debug, Clone)]
pub struct ProcessSnapshot {
    pub id: u64,
    pub label: String,
    pub kind: ManagedKind,
    pub pid: u32,
    pub uptime_secs: u64,
    pub command_line: String,
    pub rss_bytes: u64,
    pub alive: bool,
    pub paused: bool,
    pub exit_code: Option<i32>,
    pub console_lines: Vec<String>,
}

struct ManagedEntry {
    id: u64,
    label: String,
    kind: ManagedKind,
    pid: u32,
    started_at: Instant,
    command_line: String,
    child: Child,
    stdin: Option<ChildStdin>,
    logs: Arc<Mutex<VecDeque<String>>>,
    alive: bool,
    paused: bool,
    exit_code: Option<i32>,
}

pub struct ProcessManager {
    next_id: u64,
    entries: HashMap<u64, ManagedEntry>,
}

impl Default for ProcessManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessManager {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            entries: HashMap::new(),
        }
    }

    pub fn running_count(&self) -> usize {
        self.entries.values().filter(|e| e.alive).count()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn_game(
        &mut self,
        appid: u32,
        name: &str,
        executable: &Path,
        working_dir: Option<&Path>,
        wrapper_prefix: &[PathBuf],
        extra_args: &[String],
        env_vars: &[(String, String)],
    ) -> Result<u64, String> {
        let mut cmd = if let Some(first_wrap) = wrapper_prefix.first() {
            let mut c = Command::new(first_wrap);
            for w in &wrapper_prefix[1..] {
                c.arg(w);
            }
            c.arg(executable);
            c
        } else {
            Command::new(executable)
        };

        cmd.args(extra_args);
        if let Some(dir) = working_dir {
            cmd.current_dir(dir);
        } else if let Some(parent) = executable.parent() {
            cmd.current_dir(parent);
        }
        cmd.env("SteamAppId", appid.to_string())
            .env("SteamGameId", appid.to_string());
        for (k, v) in env_vars {
            if !k.trim().is_empty() {
                cmd.env(k.trim(), v);
            }
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let cmd_desc = format!(
            "{}{}{}{}",
            wrapper_prefix
                .iter()
                .map(|p| format!("{} ", p.display()))
                .collect::<String>(),
            executable.display(),
            if extra_args.is_empty() { "" } else { " " },
            extra_args.join(" ")
        );

        let child = cmd
            .spawn()
            .map_err(|e| format!("Failed launching {}: {e}", executable.display()))?;
        let pid = child.id();
        let id = self.next_id;
        self.next_id += 1;

        self.entries.insert(
            id,
            ManagedEntry {
                id,
                label: name.to_string(),
                kind: ManagedKind::Game { appid },
                pid,
                started_at: Instant::now(),
                command_line: cmd_desc,
                child,
                stdin: None,
                logs: Arc::new(Mutex::new(VecDeque::new())),
                alive: true,
                paused: false,
                exit_code: None,
            },
        );
        Ok(id)
    }

    pub fn spawn_server(&mut self, cfg: &DedicatedServerConfig) -> Result<u64, String> {
        let exe = cfg.executable.as_path();
        if !exe.is_file() {
            return Err(format!("Server executable not found: {}", exe.display()));
        }
        let args = build_server_args(cfg);
        let mut cmd = Command::new(exe);
        cmd.args(&args);
        if cfg.working_dir.is_dir() {
            cmd.current_dir(&cfg.working_dir);
        } else if let Some(parent) = exe.parent() {
            cmd.current_dir(parent);
        }
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let cmd_desc = format!("{} {}", exe.display(), args.join(" "));
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed starting server '{}': {e}", cfg.name))?;
        let pid = child.id();
        let stdin = child.stdin.take();
        let logs = Arc::new(Mutex::new(VecDeque::with_capacity(MAX_CONSOLE_LINES)));

        if let Some(stdout) = child.stdout.take() {
            spawn_log_reader(stdout, Arc::clone(&logs), "");
        }
        if let Some(stderr) = child.stderr.take() {
            spawn_log_reader(stderr, Arc::clone(&logs), "[err] ");
        }

        let id = self.next_id;
        self.next_id += 1;
        push_log_line(&logs, format!("[oxidesteam] Started PID {pid}: {cmd_desc}"));

        self.entries.insert(
            id,
            ManagedEntry {
                id,
                label: cfg.name.clone(),
                kind: ManagedKind::Server { config_id: cfg.id },
                pid,
                started_at: Instant::now(),
                command_line: cmd_desc,
                child,
                stdin,
                logs,
                alive: true,
                paused: false,
                exit_code: None,
            },
        );
        Ok(id)
    }

    pub fn send_stdin(&mut self, id: u64, line: &str) -> Result<(), String> {
        let entry = self
            .entries
            .get_mut(&id)
            .ok_or_else(|| "Process not found".to_string())?;
        if !entry.alive {
            return Err("Process is not running".to_string());
        }
        let stdin = entry
            .stdin
            .as_mut()
            .ok_or_else(|| "Process does not have an interactive console".to_string())?;
        writeln!(stdin, "{line}").map_err(|e| format!("Failed sending command: {e}"))?;
        stdin
            .flush()
            .map_err(|e| format!("Failed flushing stdin: {e}"))?;
        push_log_line(&entry.logs, format!("> {line}"));
        Ok(())
    }

    pub fn toggle_pause(&mut self, id: u64) -> Result<bool, String> {
        let entry = self
            .entries
            .get_mut(&id)
            .ok_or_else(|| "Process not found".to_string())?;
        if !entry.alive {
            return Err("Process is not running".to_string());
        }
        #[cfg(unix)]
        {
            let target_paused = !entry.paused;
            let sig = if target_paused { "-STOP" } else { "-CONT" };
            let st = Command::new("kill")
                .arg(sig)
                .arg(entry.pid.to_string())
                .status()
                .map_err(|e| format!("Failed sending signal: {e}"))?;
            if !st.success() {
                return Err(format!("kill {sig} failed for PID {}", entry.pid));
            }
            entry.paused = target_paused;
            push_log_line(
                &entry.logs,
                if target_paused {
                    "[oxidesteam] Paused (SIGSTOP)"
                } else {
                    "[oxidesteam] Resumed (SIGCONT)"
                }
                .to_string(),
            );
            Ok(target_paused)
        }
        #[cfg(not(unix))]
        {
            let _ = entry;
            Err("Pause/Resume is supported on Unix systems only".to_string())
        }
    }

    pub fn stop(&mut self, id: u64, force: bool) -> Result<(), String> {
        let entry = self
            .entries
            .get_mut(&id)
            .ok_or_else(|| "Process not found".to_string())?;
        if !entry.alive {
            return Ok(());
        }
        #[cfg(unix)]
        {
            let sig = if force { "-KILL" } else { "-TERM" };
            let status = Command::new("kill")
                .arg(sig)
                .arg(entry.pid.to_string())
                .status();
            if status.is_err() && force {
                let _ = entry.child.kill();
            }
        }
        #[cfg(not(unix))]
        {
            let _ = force;
            let _ = entry.child.kill();
        }
        push_log_line(
            &entry.logs,
            if force {
                "[oxidesteam] Sent SIGKILL"
            } else {
                "[oxidesteam] Sent SIGTERM"
            }
            .to_string(),
        );
        Ok(())
    }

    pub fn remove_finished(&mut self, id: u64) {
        if self.entries.get(&id).is_some_and(|e| !e.alive) {
            self.entries.remove(&id);
        }
    }

    pub fn clear_finished(&mut self) {
        self.entries.retain(|_, e| e.alive);
    }

    pub fn poll_snapshots(&mut self) -> Vec<ProcessSnapshot> {
        let mut out = Vec::with_capacity(self.entries.len());
        for entry in self.entries.values_mut() {
            if entry.alive
                && let Ok(Some(st)) = entry.child.try_wait()
            {
                entry.alive = false;
                entry.exit_code = st.code();
                entry.stdin = None;
                push_log_line(
                    &entry.logs,
                    format!(
                        "[oxidesteam] Exited with status {}",
                        st.code()
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| "signal".to_string())
                    ),
                );
            }
            let rss_bytes = if entry.alive {
                read_proc_rss_bytes(entry.pid)
            } else {
                0
            };
            let console_lines = entry
                .logs
                .lock()
                .map(|q| q.iter().cloned().collect())
                .unwrap_or_default();
            out.push(ProcessSnapshot {
                id: entry.id,
                label: entry.label.clone(),
                kind: entry.kind.clone(),
                pid: entry.pid,
                uptime_secs: entry.started_at.elapsed().as_secs(),
                command_line: entry.command_line.clone(),
                rss_bytes,
                alive: entry.alive,
                paused: entry.paused,
                exit_code: entry.exit_code,
                console_lines,
            });
        }
        out.sort_by_key(|s| (!s.alive, std::cmp::Reverse(s.id)));
        out
    }
}

fn spawn_log_reader<R: std::io::Read + Send + 'static>(
    reader: R,
    logs: Arc<Mutex<VecDeque<String>>>,
    prefix: &'static str,
) {
    std::thread::spawn(move || {
        let buf = BufReader::new(reader);
        for line in buf.lines().map_while(Result::ok) {
            push_log_line(&logs, format!("{prefix}{line}"));
        }
    });
}

fn push_log_line(logs: &Arc<Mutex<VecDeque<String>>>, line: String) {
    if let Ok(mut q) = logs.lock() {
        if q.len() >= MAX_CONSOLE_LINES {
            q.pop_front();
        }
        q.push_back(line);
    }
}

pub fn build_server_args(cfg: &DedicatedServerConfig) -> Vec<String> {
    let mut args = Vec::new();
    match cfg.preset {
        ServerPreset::Tf2Dedicated => {
            args.extend([
                "-game".to_string(),
                "tf".to_string(),
                "-console".to_string(),
                "-usercon".to_string(),
                "-port".to_string(),
                cfg.port.to_string(),
                "+maxplayers".to_string(),
                cfg.max_players.clamp(2, 32).to_string(),
                "+sv_lan".to_string(),
                if cfg.lan_only { "1" } else { "0" }.to_string(),
                "+hostname".to_string(),
                cfg.name.clone(),
            ]);
            if !cfg.map.trim().is_empty() {
                args.push("+map".to_string());
                args.push(cfg.map.trim().to_string());
            }
            if cfg.bot_quota > 0 {
                args.push("+tf_bot_quota".to_string());
                args.push(cfg.bot_quota.min(24).to_string());
                args.push("+tf_bot_quota_mode".to_string());
                args.push("fill".to_string());
            }
        }
        ServerPreset::ValheimDedicated => {
            args.extend([
                "-name".to_string(),
                cfg.name.clone(),
                "-port".to_string(),
                cfg.port.to_string(),
                "-world".to_string(),
                if cfg.map.trim().is_empty() {
                    "Dedicated".to_string()
                } else {
                    cfg.map.trim().to_string()
                },
                "-public".to_string(),
                if cfg.lan_only { "0" } else { "1" }.to_string(),
            ]);
        }
        ServerPreset::Custom => {}
    }
    args.extend(split_args_simple(&cfg.extra_args));
    args
}

/// Quote-aware argument splitter (never invokes a shell).
pub fn split_args_simple(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) if c == '\\' => {
                if let Some(next) = chars.next() {
                    cur.push(next);
                }
            }
            Some(_) => cur.push(c),
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c.is_whitespace() => {
                if !cur.is_empty() {
                    args.push(std::mem::take(&mut cur));
                }
            }
            None if c == '\\' => {
                if let Some(next) = chars.next() {
                    cur.push(next);
                }
            }
            None => cur.push(c),
        }
    }
    if !cur.is_empty() {
        args.push(cur);
    }
    args
}

pub fn read_self_memory() -> (u64, u64) {
    #[cfg(target_os = "linux")]
    {
        let rss = std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| parse_kb_field(&s, "VmRSS:"))
            .unwrap_or(0);
        let pss = std::fs::read_to_string("/proc/self/smaps_rollup")
            .ok()
            .and_then(|s| parse_kb_field(&s, "Pss:"))
            .unwrap_or(rss);
        (rss, pss)
    }
    #[cfg(not(target_os = "linux"))]
    {
        (0, 0)
    }
}

pub fn read_proc_rss_bytes(pid: u32) -> u64 {
    #[cfg(target_os = "linux")]
    {
        std::fs::read_to_string(format!("/proc/{pid}/status"))
            .ok()
            .and_then(|s| parse_kb_field(&s, "VmRSS:"))
            .unwrap_or(0)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = pid;
        0
    }
}

pub fn parse_kb_field(text: &str, key: &str) -> Option<u64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb.saturating_mul(1024));
        }
    }
    None
}

pub fn detect_gaming_tools() -> DetectedGamingTools {
    DetectedGamingTools {
        mangohud: find_on_path("mangohud"),
        gamemoderun: find_on_path("gamemoderun"),
        gamescope: find_on_path("gamescope"),
        steamcmd: find_on_path("steamcmd"),
    }
}

fn find_on_path(bin: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(bin);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

pub fn scan_steam_storage(libraries: &[PathBuf]) -> Vec<StorageBreakdown> {
    let mut out = Vec::new();
    for lib in libraries {
        let steamapps = lib.join("steamapps");
        if !steamapps.is_dir() {
            continue;
        }
        out.push(StorageBreakdown {
            library_path: lib.clone(),
            shadercache_bytes: crate::backend::config::dir_size_bytes(
                &steamapps.join("shadercache"),
            ),
            compatdata_bytes: crate::backend::config::dir_size_bytes(&steamapps.join("compatdata")),
            downloading_bytes: crate::backend::config::dir_size_bytes(
                &steamapps.join("downloading"),
            ),
            workshop_bytes: crate::backend::config::dir_size_bytes(&steamapps.join("workshop")),
        });
    }
    out
}

pub fn format_uptime(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h}h {m:02}m {s:02}s")
    } else if m > 0 {
        format!("{m}m {s:02}s")
    } else {
        format!("{s}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_args_respecting_quotes() {
        assert_eq!(
            split_args_simple(r#"-novid -windowed +name "Oxide Server" +exec 'auto cfg'"#),
            vec![
                "-novid",
                "-windowed",
                "+name",
                "Oxide Server",
                "+exec",
                "auto cfg"
            ]
        );
    }

    #[test]
    fn builds_tf2_server_args_safely() {
        let cfg = DedicatedServerConfig {
            id: 1,
            name: "Local Practice".to_string(),
            preset: ServerPreset::Tf2Dedicated,
            executable: PathBuf::from("/srv/tf2/srcds_run"),
            working_dir: PathBuf::from("/srv/tf2"),
            map: "pl_upward".to_string(),
            max_players: 24,
            port: 27015,
            lan_only: true,
            bot_quota: 8,
            extra_args: "-insecure".to_string(),
        };
        let args = build_server_args(&cfg);
        assert!(args.contains(&"-game".to_string()));
        assert!(args.contains(&"tf".to_string()));
        assert!(args.contains(&"pl_upward".to_string()));
        assert!(args.contains(&"8".to_string()));
        assert!(args.contains(&"-insecure".to_string()));
        assert_eq!(
            args.iter()
                .position(|a| a == "+sv_lan")
                .map(|i| args[i + 1].as_str()),
            Some("1")
        );
    }

    #[test]
    fn parses_vmrss_and_pss_kb_fields() {
        let status = "Name:\toxidesteam\nVmRSS:\t  123456 kB\nThreads:\t12\n";
        assert_eq!(parse_kb_field(status, "VmRSS:"), Some(123456 * 1024));
        let smaps = "Rss:\t120000 kB\nPss:\t88000 kB\n";
        assert_eq!(parse_kb_field(smaps, "Pss:"), Some(88000 * 1024));
    }
}
