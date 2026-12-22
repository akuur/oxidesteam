use crate::backend::config;
use egui::{Color32, ColorImage, TextureHandle, TextureOptions};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{Semaphore, mpsc};

#[derive(Debug)]
pub struct DecodedImage {
    pub key: String,
    pub size: [usize; 2],
    pub rgba: Vec<u8>,
}

/// Non-blocking image loader with disk caching for Steam CDN assets and direct local loading.
pub struct ImageCache {
    textures: HashMap<String, TextureHandle>,
    in_flight: HashSet<String>,
    failed: HashSet<String>,
    tx: mpsc::UnboundedSender<DecodedImage>,
    rx: mpsc::UnboundedReceiver<DecodedImage>,
    fail_tx: mpsc::UnboundedSender<String>,
    fail_rx: mpsc::UnboundedReceiver<String>,
    http: reqwest::Client,
    limiter: Arc<Semaphore>,
    cache_dir: PathBuf,
    rt: tokio::runtime::Handle,
    ctx: egui::Context,
}

impl ImageCache {
    pub fn new(rt: tokio::runtime::Handle, ctx: egui::Context) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let (fail_tx, fail_rx) = mpsc::unbounded_channel();
        let cache_dir = config::image_cache_dir();
        let _ = std::fs::create_dir_all(&cache_dir);
        let http = reqwest::Client::builder()
            .user_agent("OxideSteam/0.1")
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .unwrap_or_default();
        Self {
            textures: HashMap::new(),
            in_flight: HashSet::new(),
            failed: HashSet::new(),
            tx,
            rx,
            fail_tx,
            fail_rx,
            http,
            limiter: Arc::new(Semaphore::new(6)),
            cache_dir,
            rt,
            ctx,
        }
    }

    /// Drain newly decoded images into GPU textures; call once per frame.
    pub fn poll(&mut self) {
        let mut uploaded = 0usize;
        while uploaded < 8
            && let Ok(img) = self.rx.try_recv()
        {
            self.in_flight.remove(&img.key);
            if img.rgba.len() == img.size[0] * img.size[1] * 4 {
                let color_image = ColorImage::from_rgba_unmultiplied(img.size, &img.rgba);
                let tex =
                    self.ctx
                        .load_texture(img.key.clone(), color_image, TextureOptions::LINEAR);
                self.textures.insert(img.key, tex);
                uploaded += 1;
            }
        }
        while let Ok(key) = self.fail_rx.try_recv() {
            self.in_flight.remove(&key);
            self.failed.insert(key);
        }

        // Prevent unbounded GPU texture memory growth
        if self.textures.len() > 260 {
            let keys: Vec<String> = self.textures.keys().take(40).cloned().collect();
            for k in keys {
                self.textures.remove(&k);
            }
        }
    }

    /// Get a loaded texture handle, or kick off background load/download and return `None`.
    pub fn get_or_load(&mut self, source: &str) -> Option<&TextureHandle> {
        if source.is_empty() {
            return None;
        }
        if self.textures.contains_key(source) {
            return self.textures.get(source);
        }
        if !self.in_flight.contains(source) && !self.failed.contains(source) {
            self.in_flight.insert(source.to_string());
            let key = source.to_string();
            let tx = self.tx.clone();
            let fail_tx = self.fail_tx.clone();
            let http = self.http.clone();
            let limiter = self.limiter.clone();
            let cache_dir = self.cache_dir.clone();
            let ctx = self.ctx.clone();

            self.rt.spawn(async move {
                let Ok(_permit) = limiter.acquire().await else {
                    let _ = fail_tx.send(key);
                    return;
                };
                let bytes_opt = load_bytes(&key, &http, &cache_dir).await;
                let Some(bytes) = bytes_opt else {
                    let _ = fail_tx.send(key);
                    return;
                };
                let decoded = tokio::task::spawn_blocking(move || decode_image_bytes(&bytes)).await;
                if let Ok(Some((size, rgba))) = decoded {
                    let _ = tx.send(DecodedImage { key, size, rgba });
                    ctx.request_repaint();
                } else {
                    let _ = fail_tx.send(key);
                }
            });
        }
        None
    }

    pub fn get_or_load_fallback(
        &mut self,
        primary: &str,
        fallback: &str,
    ) -> Option<&TextureHandle> {
        if self.textures.contains_key(primary) {
            return self.textures.get(primary);
        }
        // Trigger background load of primary; fall back to secondary while loading or on failure
        let _ = self.get_or_load(primary);
        self.get_or_load(fallback)
    }

    pub fn clear_memory(&mut self) {
        self.textures.clear();
        self.failed.clear();
    }
}

async fn load_bytes(source: &str, http: &reqwest::Client, cache_dir: &Path) -> Option<Vec<u8>> {
    if let Some(path_str) = source.strip_prefix("file://") {
        return tokio::fs::read(path_str).await.ok();
    }
    if !(source.starts_with("https://") || source.starts_with("http://")) {
        return None;
    }

    let hash = Sha256::digest(source.as_bytes());
    let file_name = format!("{}.img", hex::encode(&hash[..16]));
    let cached_path = cache_dir.join(file_name);

    if let Ok(bytes) = tokio::fs::read(&cached_path).await
        && !bytes.is_empty()
    {
        return Some(bytes);
    }

    let resp = http.get(source).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let bytes = resp.bytes().await.ok()?;
    if bytes.is_empty() || bytes.len() > 8 * 1024 * 1024 {
        return None;
    }
    let _ = tokio::fs::write(&cached_path, &bytes).await;
    Some(bytes.to_vec())
}

fn decode_image_bytes(bytes: &[u8]) -> Option<([usize; 2], Vec<u8>)> {
    let img = image::load_from_memory(bytes).ok()?;
    let (w, h) = (img.width(), img.height());
    // Cap huge hero textures so software/low-end GPUs stay snappy
    let img = if w > 1280 || h > 1280 {
        img.thumbnail(1280, 1280)
    } else {
        img
    };
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some((size, rgba.into_raw()))
}

/// Renders a scannable QR code matrix into an egui `ColorImage` with quiet zone.
pub fn qr_to_color_image(url: &str, module_px: usize) -> Option<ColorImage> {
    let code = qrcode::QrCode::new(url.as_bytes()).ok()?;
    let width = code.width();
    let quiet = 4usize;
    let total_modules = width + quiet * 2;
    let px = total_modules * module_px;
    let mut pixels = vec![Color32::WHITE; px * px];

    for y in 0..width {
        for x in 0..width {
            if code[(x, y)] == qrcode::Color::Dark {
                for dy in 0..module_px {
                    for dx in 0..module_px {
                        let gx = (x + quiet) * module_px + dx;
                        let gy = (y + quiet) * module_px + dy;
                        pixels[gy * px + gx] = Color32::from_rgb(0x11, 0x15, 0x1b);
                    }
                }
            }
        }
    }
    Some(ColorImage::new([px, px], pixels))
}
