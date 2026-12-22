use oxidesteam::app::OxideSteamApp;
use oxidesteam::backend::{local_steam, steam_cm, web_api::SteamWebApi};

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,oxidesteam=debug")),
        )
        .init();

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--smoke-test") {
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        rt.block_on(run_smoke_test());
        return Ok(());
    }

    let start_view = args
        .windows(2)
        .find(|w| w[0] == "--start-view")
        .map(|w| w[1].clone());

    let rt = tokio::runtime::Runtime::new().expect("Failed to initialize Tokio runtime");
    let handle = rt.handle().clone();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("OxideSteam")
            .with_inner_size([1360.0, 840.0])
            .with_min_inner_size([920.0, 580.0])
            .with_icon(build_app_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "OxideSteam",
        options,
        Box::new(move |cc| {
            let mut app = OxideSteamApp::new(cc, handle);
            if let Some(view) = start_view {
                match view.as_str() {
                    "store" => app.switch_tab(oxidesteam::models::NavTab::Store),
                    "downloads" => app.switch_tab(oxidesteam::models::NavTab::Downloads),
                    "community" => app.switch_tab(oxidesteam::models::NavTab::News),
                    "profile" => app.switch_tab(oxidesteam::models::NavTab::Profile),
                    v if v.starts_with("game:") => {
                        if let Ok(id) = v[5..].parse::<u32>() {
                            app.select_library_game(id);
                        }
                    }
                    _ => {}
                }
            }
            Ok(Box::new(app))
        }),
    )
}

fn build_app_icon() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    let center = (size as f32 - 1.0) * 0.5;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = (y * size + x) * 4;
            if dist <= 30.0 {
                // Dark Steam blue gradient circle
                let t = ((y as f32) / (size as f32)).clamp(0.0, 1.0);
                let mut r = (0x17 as f32 * (1.0 - t) + 0x13 as f32 * t) as u8;
                let mut g = (0x1a as f32 * (1.0 - t) + 0x87 as f32 * t) as u8;
                let mut b = (0x21 as f32 * (1.0 - t) + 0xb8 as f32 * t) as u8;

                let d_top = ((dx - 9.0).powi(2) + (dy + 7.5).powi(2)).sqrt();
                let d_bot = ((dx + 10.0).powi(2) + (dy - 8.5).powi(2)).sqrt();
                let arm_dist = {
                    let ax = 9.0_f32;
                    let ay = -7.5_f32;
                    let bx = -10.0_f32;
                    let by = 8.5_f32;
                    let abx = bx - ax;
                    let aby = by - ay;
                    let proj = (((dx - ax) * abx + (dy - ay) * aby) / (abx * abx + aby * aby))
                        .clamp(0.0, 1.0);
                    ((dx - (ax + abx * proj)).powi(2) + (dy - (ay + aby * proj)).powi(2)).sqrt()
                };
                if ((5.0..=10.5).contains(&d_top))
                    || ((3.5..=7.5).contains(&d_bot))
                    || arm_dist <= 4.2
                {
                    r = 255;
                    g = 255;
                    b = 255;
                }
                rgba[idx] = r;
                rgba[idx + 1] = g;
                rgba[idx + 2] = b;
                rgba[idx + 3] = 255;
            }
        }
    }
    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

async fn run_smoke_test() {
    println!("=== OxideSteam Live Backend Smoke Test ===");

    // 1. Local Steam scan
    let local = local_steam::scan_local_steam(None, &[]);
    println!(
        "[1/4] Local Steam: root={:?} libs={} binary={:?} games={} runtimes={}",
        local.steam_root,
        local.library_paths.len(),
        local.steam_binary,
        local.games.iter().filter(|g| !g.is_tool_or_runtime).count(),
        local.proton_versions.len()
    );
    for g in local.games.iter().filter(|g| !g.is_tool_or_runtime).take(5) {
        println!(
            "  - {} ({}) size={}MB header={} capsule={}",
            g.name,
            g.appid,
            g.size_on_disk / (1024 * 1024),
            g.local_header.is_some(),
            g.local_capsule.is_some()
        );
    }

    // 2. Steam Store Web API
    let api = SteamWebApi::new().expect("web api client");
    match api.fetch_featured("US", "english", true).await {
        Ok(f) => println!(
            "[2/4] Store Featured: specials={} top_sellers={} new={} coming={}",
            f.specials.len(),
            f.top_sellers.len(),
            f.new_releases.len(),
            f.coming_soon.len()
        ),
        Err(e) => eprintln!("[2/4] Store Featured FAILED: {e}"),
    }
    match api.search_store("Terraria", "US", "english").await {
        Ok(res) => println!(
            "[2/4] Store Search 'Terraria': {} results (top: {:?})",
            res.len(),
            res.first().map(|r| (&r.name, r.appid))
        ),
        Err(e) => eprintln!("[2/4] Store Search FAILED: {e}"),
    }
    match api.fetch_app_details(105600, "US", "english").await {
        Ok(d) => println!(
            "[2/4] AppDetails 105600: '{}' players={:?} reviews={:?} screenshots={}",
            d.name,
            d.current_players,
            d.review_summary,
            d.screenshots.len()
        ),
        Err(e) => eprintln!("[2/4] AppDetails FAILED: {e}"),
    }
    match api.fetch_app_news(105600, "Terraria", 3).await {
        Ok(n) => println!(
            "[2/4] News 105600: {} items (latest: {:?})",
            n.len(),
            n.first().map(|x| &x.title)
        ),
        Err(e) => eprintln!("[2/4] News FAILED: {e}"),
    }

    // 3. Anonymous Steam CM connection (steamroom + steam-vent)
    match steam_cm::connect_anonymous().await {
        Ok((server_count, steam_id, room_client, _vent_conn)) => {
            println!("[3/4] Anonymous Steam CM OK: servers={server_count} steam_id={steam_id}");

            // 4. Live PICS product info / depot inspection for Spacewar (480) and Terraria (105600)
            for appid in [480u32, 105600u32] {
                match steam_cm::inspect_app_depots(room_client.clone(), appid).await {
                    Ok(info) => println!(
                        "[4/4] PICS App {appid}: '{}' build={:?} branches={} depots={}",
                        info.name,
                        info.latest_public_build_id,
                        info.branches.len(),
                        info.depots.len()
                    ),
                    Err(e) => eprintln!("[4/4] PICS App {appid} FAILED: {e}"),
                }
            }
        }
        Err(e) => eprintln!("[3/4] Anonymous Steam CM FAILED: {e}"),
    }

    // 5. Verify live Steam QR auth session generation & QR matrix rendering (no scan needed)
    match steam_cm::start_qr_login().await {
        Ok(flow) => {
            let url = flow.challenge_url();
            let img = oxidesteam::backend::images::qr_to_color_image(url, 4);
            println!(
                "[5/5] QR Login Challenge OK: url_prefix={} qr_rendered={} ({:?})",
                &url[..url.len().min(32)],
                img.is_some(),
                img.map(|i| i.resolution())
            );
        }
        Err(e) => eprintln!("[5/5] QR Login Challenge FAILED: {e}"),
    }
}
