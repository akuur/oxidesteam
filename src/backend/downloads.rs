use crate::backend::{local_steam, steam_cm};
use crate::models::{DownloadStatus, DownloadTask};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use steamroom::cdn::{CdnClient, CdnServerPool};
use steamroom::client::{LoggedIn, SteamClient};
use steamroom::depot::manifest::DepotManifest;
use steamroom::depot::{AppId, CellId, DepotId, ManifestId};
use steamroom_client::download::{CdnChunkFetcher, DepotJob};
use steamroom_client::event::DownloadEvent;
use tokio::sync::{Mutex, mpsc};

#[derive(Debug, Clone)]
pub struct DownloadRequest {
    pub id: u64,
    pub appid: u32,
    pub name: String,
    pub depot_id: u32,
    pub branch: String,
    pub manifest_id: Option<u64>,
    pub output_dir: PathBuf,
    pub write_steam_manifest: bool,
}

#[derive(Debug, Clone)]
pub struct DownloadUpdate {
    pub id: u64,
    pub status: DownloadStatus,
    pub bytes_downloaded: u64,
    pub total_bytes: u64,
    pub files_completed: u64,
    pub total_files: u64,
    pub speed_bps: f64,
    pub current_file: String,
    pub error: Option<String>,
    pub manifest_id: Option<u64>,
}

/// Runs a real Steam depot download using `steamroom` + `steamroom-client`.
/// Supports cancellation via `cancel_flag`.
pub async fn run_depot_download(
    client: Arc<Mutex<SteamClient<LoggedIn>>>,
    req: DownloadRequest,
    cancel_flag: Arc<AtomicBool>,
    on_update: impl Fn(DownloadUpdate) + Send + Sync + 'static,
) {
    let emit = |status: DownloadStatus,
                bytes_downloaded: u64,
                total_bytes: u64,
                files_completed: u64,
                total_files: u64,
                speed_bps: f64,
                current_file: String,
                error: Option<String>,
                manifest_id: Option<u64>| {
        on_update(DownloadUpdate {
            id: req.id,
            status,
            bytes_downloaded,
            total_bytes,
            files_completed,
            total_files,
            speed_bps,
            current_file,
            error,
            manifest_id,
        });
    };

    emit(
        DownloadStatus::Resolving,
        0,
        0,
        0,
        0,
        0.0,
        "Inspecting PICS product info…".to_string(),
        None,
        req.manifest_id,
    );

    // 1. Resolve manifest ID and app name from PICS if not supplied
    let mut resolved_name = req.name.clone();
    let mut resolved_build_id = 0u32;
    let manifest_id = if let Some(mid) = req.manifest_id.filter(|&v| v > 0) {
        mid
    } else {
        match steam_cm::inspect_app_depots(client.clone(), req.appid).await {
            Ok(info) => {
                if !info.name.is_empty()
                    && (resolved_name.is_empty() || resolved_name.starts_with("App "))
                {
                    resolved_name = info.name.clone();
                }
                resolved_build_id = info
                    .branches
                    .iter()
                    .find(|b| b.name == req.branch)
                    .and_then(|b| b.build_id)
                    .or(info.latest_public_build_id)
                    .unwrap_or(0);
                let found = info
                    .depots
                    .iter()
                    .find(|d| d.depot_id == req.depot_id)
                    .and_then(|d| {
                        d.branch_manifests
                            .iter()
                            .find(|(b, _)| b == &req.branch)
                            .map(|(_, gid)| *gid)
                            .or(d.public_manifest_id)
                    });
                let Some(mid) = found else {
                    emit(
                        DownloadStatus::Failed("Manifest not found".to_string()),
                        0,
                        0,
                        0,
                        0,
                        0.0,
                        String::new(),
                        Some(format!(
                            "Could not find manifest for depot {} on branch '{}'",
                            req.depot_id, req.branch
                        )),
                        None,
                    );
                    return;
                };
                mid
            }
            Err(e) => {
                emit(
                    DownloadStatus::Failed(e.clone()),
                    0,
                    0,
                    0,
                    0,
                    0.0,
                    String::new(),
                    Some(e),
                    None,
                );
                return;
            }
        }
    };

    if cancel_flag.load(Ordering::Relaxed) {
        emit(
            DownloadStatus::Cancelled,
            0,
            0,
            0,
            0,
            0.0,
            String::new(),
            None,
            Some(manifest_id),
        );
        return;
    }

    // 2. Request depot key, CDN servers, and manifest request code via CM
    let (depot_key, cdn_servers, req_code, cdn_auth_token) = {
        let guard = client.lock().await;
        let depot_key = match guard
            .get_depot_decryption_key(DepotId(req.depot_id), AppId(req.appid))
            .await
        {
            Ok(k) => k,
            Err(e) => {
                let msg = format!(
                    "Depot key denied for app {} / depot {} (make sure your account owns this app): {e}",
                    req.appid, req.depot_id
                );
                emit(
                    DownloadStatus::Failed(msg.clone()),
                    0,
                    0,
                    0,
                    0,
                    0.0,
                    String::new(),
                    Some(msg),
                    Some(manifest_id),
                );
                return;
            }
        };

        let servers = match guard.get_cdn_servers(CellId(0), Some(16)).await {
            Ok(s) if !s.is_empty() => s,
            Ok(_) => {
                let msg = "Steam returned an empty CDN server list".to_string();
                emit(
                    DownloadStatus::Failed(msg.clone()),
                    0,
                    0,
                    0,
                    0,
                    0.0,
                    String::new(),
                    Some(msg),
                    Some(manifest_id),
                );
                return;
            }
            Err(e) => {
                let msg = format!("Failed fetching CDN servers: {e}");
                emit(
                    DownloadStatus::Failed(msg.clone()),
                    0,
                    0,
                    0,
                    0,
                    0.0,
                    String::new(),
                    Some(msg),
                    Some(manifest_id),
                );
                return;
            }
        };

        // Filter out internal valve.org hosts that don't resolve publicly
        let public_servers: Vec<_> = servers
            .iter()
            .filter(|s| !s.host.ends_with(".valve.org"))
            .cloned()
            .collect();
        let chosen_servers = if public_servers.is_empty() {
            servers
        } else {
            public_servers
        };

        let req_code = match guard
            .get_manifest_request_code(
                AppId(req.appid),
                DepotId(req.depot_id),
                ManifestId(manifest_id),
                Some(req.branch.as_str()),
                None,
            )
            .await
        {
            Ok(Some(code)) => code,
            Ok(None) => 0,
            Err(e) => {
                let msg = format!("Failed getting manifest request code: {e}");
                emit(
                    DownloadStatus::Failed(msg.clone()),
                    0,
                    0,
                    0,
                    0,
                    0.0,
                    String::new(),
                    Some(msg),
                    Some(manifest_id),
                );
                return;
            }
        };

        (depot_key, chosen_servers, req_code, None::<String>)
    };

    // Fetch CDN auth token if the chosen server requires one (best effort)
    let cdn_token = if cdn_auth_token.is_some() {
        cdn_auth_token
    } else if let Some(first) = cdn_servers.first() {
        let guard = client.lock().await;
        guard
            .get_cdn_auth_token(AppId(req.appid), DepotId(req.depot_id), &first.host)
            .await
            .ok()
            .and_then(|t| t.token)
            .filter(|s| !s.is_empty())
    } else {
        None
    };

    // 3. Download and decrypt depot manifest
    let cdn = match CdnClient::new() {
        Ok(c) => c,
        Err(e) => {
            let msg = format!("Failed initializing CDN client: {e}");
            emit(
                DownloadStatus::Failed(msg.clone()),
                0,
                0,
                0,
                0,
                0.0,
                String::new(),
                Some(msg),
                Some(manifest_id),
            );
            return;
        }
    };
    let pool = CdnServerPool::new(cdn_servers);

    emit(
        DownloadStatus::Resolving,
        0,
        0,
        0,
        0,
        0.0,
        format!("Fetching manifest {manifest_id}…"),
        None,
        Some(manifest_id),
    );

    let raw_manifest = match cdn
        .download_manifest_pooled(
            &pool,
            DepotId(req.depot_id),
            ManifestId(manifest_id),
            req_code,
            cdn_token.as_deref(),
        )
        .await
    {
        Ok(bytes) => bytes,
        Err(e) => {
            let msg = format!("Manifest download failed: {e}");
            emit(
                DownloadStatus::Failed(msg.clone()),
                0,
                0,
                0,
                0,
                0.0,
                String::new(),
                Some(msg),
                Some(manifest_id),
            );
            return;
        }
    };

    let mut manifest = match DepotManifest::parse(&raw_manifest) {
        Ok(m) => m,
        Err(e) => {
            let msg = format!("Manifest parse failed: {e}");
            emit(
                DownloadStatus::Failed(msg.clone()),
                0,
                0,
                0,
                0,
                0.0,
                String::new(),
                Some(msg),
                Some(manifest_id),
            );
            return;
        }
    };

    if let Err(e) = manifest.decrypt_filenames(&depot_key) {
        let msg = format!("Manifest filename decryption failed: {e}");
        emit(
            DownloadStatus::Failed(msg.clone()),
            0,
            0,
            0,
            0,
            0.0,
            String::new(),
            Some(msg),
            Some(manifest_id),
        );
        return;
    }

    let safe_dir_name = sanitize_dir_name(&resolved_name, req.appid);
    let install_dir = if req.write_steam_manifest {
        req.output_dir.join("steamapps/common").join(&safe_dir_name)
    } else {
        req.output_dir.join(&safe_dir_name)
    };
    if let Err(e) = tokio::fs::create_dir_all(&install_dir).await {
        let msg = format!("Failed creating install dir {}: {e}", install_dir.display());
        emit(
            DownloadStatus::Failed(msg.clone()),
            0,
            0,
            0,
            0,
            0.0,
            String::new(),
            Some(msg),
            Some(manifest_id),
        );
        return;
    }

    // 4. Execute pipelined chunk download via `steamroom-client`
    let (evt_tx, mut evt_rx) = mpsc::unbounded_channel();
    let job = match DepotJob::builder()
        .depot_id(DepotId(req.depot_id))
        .depot_key(depot_key)
        .install_dir(install_dir.clone())
        .max_downloads(8)
        .verify(true)
        .event_sender(evt_tx)
        .build()
    {
        Ok(j) => j,
        Err(e) => {
            let msg = format!("Download job setup failed: {e}");
            emit(
                DownloadStatus::Failed(msg.clone()),
                0,
                0,
                0,
                0,
                0.0,
                String::new(),
                Some(msg),
                Some(manifest_id),
            );
            return;
        }
    };

    let fetcher = Arc::new(CdnChunkFetcher::new(cdn, pool, cdn_token));
    let cancel_for_events = cancel_flag.clone();
    let req_id = req.id;
    let on_evt_emit = Arc::new(on_update);
    let on_evt_clone = on_evt_emit.clone();

    let progress_task = tokio::spawn(async move {
        let mut total_bytes = 0u64;
        let mut total_files = 0u64;
        let mut bytes_done = 0u64;
        let mut files_done = 0u64;
        let mut current_file = String::new();
        let started = Instant::now();
        let mut last_emit = Instant::now();

        while let Some(ev) = evt_rx.recv().await {
            match ev {
                DownloadEvent::DownloadStarted {
                    total_bytes: tb,
                    total_files: tf,
                } => {
                    total_bytes = tb;
                    total_files = tf;
                }
                DownloadEvent::FileStarted { filename } => {
                    current_file = filename;
                }
                DownloadEvent::FileCompleted { filename } => {
                    files_done += 1;
                    current_file = filename;
                }
                DownloadEvent::FileSkipped { .. } => {
                    files_done += 1;
                }
                DownloadEvent::ChunkCompleted { bytes } => {
                    bytes_done = bytes_done.saturating_add(bytes);
                }
                DownloadEvent::DepotProgress {
                    completed_bytes,
                    total_bytes: tb,
                } => {
                    bytes_done = completed_bytes;
                    total_bytes = tb;
                }
                _ => {}
            }

            if last_emit.elapsed().as_millis() >= 120 {
                let elapsed = started.elapsed().as_secs_f64().max(0.05);
                let speed = bytes_done as f64 / elapsed;
                let st = if cancel_for_events.load(Ordering::Relaxed) {
                    DownloadStatus::Cancelled
                } else {
                    DownloadStatus::Downloading
                };
                on_evt_clone(DownloadUpdate {
                    id: req_id,
                    status: st,
                    bytes_downloaded: bytes_done,
                    total_bytes,
                    files_completed: files_done,
                    total_files,
                    speed_bps: speed,
                    current_file: current_file.clone(),
                    error: None,
                    manifest_id: Some(manifest_id),
                });
                last_emit = Instant::now();
            }
        }
        (bytes_done, total_bytes, files_done, total_files)
    });

    let dl_future = job.download(&manifest, fetcher);
    let cancel_poll = async {
        while !cancel_flag.load(Ordering::Relaxed) {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        }
    };

    let result = tokio::select! {
        res = dl_future => Some(res),
        _ = cancel_poll => None,
    };

    let (bytes_done, total_bytes, files_done, total_files) =
        progress_task.await.unwrap_or((0, 0, 0, 0));

    match result {
        None => {
            on_evt_emit(DownloadUpdate {
                id: req.id,
                status: DownloadStatus::Cancelled,
                bytes_downloaded: bytes_done,
                total_bytes,
                files_completed: files_done,
                total_files,
                speed_bps: 0.0,
                current_file: "Cancelled by user".to_string(),
                error: None,
                manifest_id: Some(manifest_id),
            });
        }
        Some(Ok(stats)) => {
            if req.write_steam_manifest {
                let _ = local_steam::write_appmanifest_acf(
                    &req.output_dir,
                    req.appid,
                    &resolved_name,
                    &safe_dir_name,
                    resolved_build_id,
                    &[(req.depot_id, manifest_id, total_bytes.max(bytes_done))],
                );
            }
            let _ = stats;
            on_evt_emit(DownloadUpdate {
                id: req.id,
                status: DownloadStatus::Completed,
                bytes_downloaded: total_bytes.max(bytes_done),
                total_bytes: total_bytes.max(bytes_done),
                files_completed: total_files.max(files_done),
                total_files: total_files.max(files_done),
                speed_bps: 0.0,
                current_file: format!("Installed to {}", install_dir.display()),
                error: None,
                manifest_id: Some(manifest_id),
            });
        }
        Some(Err(e)) => {
            let msg = format!("{e}");
            on_evt_emit(DownloadUpdate {
                id: req.id,
                status: DownloadStatus::Failed(msg.clone()),
                bytes_downloaded: bytes_done,
                total_bytes,
                files_completed: files_done,
                total_files,
                speed_bps: 0.0,
                current_file: String::new(),
                error: Some(msg),
                manifest_id: Some(manifest_id),
            });
        }
    }
}

pub fn make_task(req: &DownloadRequest) -> DownloadTask {
    DownloadTask {
        id: req.id,
        appid: req.appid,
        name: req.name.clone(),
        depot_id: req.depot_id,
        branch: req.branch.clone(),
        manifest_id: req.manifest_id,
        target_dir: req.output_dir.clone(),
        status: DownloadStatus::Queued,
        bytes_downloaded: 0,
        total_bytes: 0,
        files_completed: 0,
        total_files: 0,
        speed_bps: 0.0,
        current_file: "Queued".to_string(),
        speed_history: Vec::new(),
        error: None,
    }
}

fn sanitize_dir_name(name: &str, appid: u32) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        format!("app_{appid}")
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_install_dir_names() {
        assert_eq!(
            sanitize_dir_name("Half-Life: Alyx?", 546560),
            "Half-Life_ Alyx_"
        );
        assert_eq!(sanitize_dir_name("...", 480), "app_480");
    }
}
