use crate::app::OxideSteamApp;
use crate::backend::mpris::MediaTrack;
use crate::backend::processes::{ManagedKind, ProcessSnapshot};
use crate::models::{
    AchievementStat, AppBranchInfo, AppDepotInspection, ChatMessage, CmConnectionState,
    DedicatedServerConfig, DepotMetadata, DownloadStatus, DownloadTask, FriendEntry, GameEntry,
    LibraryViewMode, LoginFlowState, NavTab, NewsItem, PersonaStatus, ProtonDbSummary,
    ServerPreset, SmartCollection, StorageBreakdown, StoreAppDetails, StoreAppSummary,
    StoreFeatured, StoreReviewSnippet, StoreScreenshot, ThemePreset, WishlistEntry,
};
use crate::plugins::{LoadedPlugin, PluginAction, PluginActionKind, PluginManifest};
use crate::ui::login::LoginTab;
use egui::{RawInput, Rect, Shape, pos2, vec2};
use std::path::PathBuf;

fn make_rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio test runtime")
}

fn populate_app(app: &mut OxideSteamApp) {
    app.cm_state = CmConnectionState::SignedIn {
        server_count: 74,
        steam_id: 76561198000000001,
        account_name: "login_user".to_string(),
        persona_name: "akuur".to_string(),
        avatar_hash: None,
    };
    app.games = vec![
        GameEntry {
            appid: 730,
            name: "Counter-Strike 2".to_string(),
            installed: true,
            owned_via_account: true,
            size_on_disk: 68 * 1024 * 1024 * 1024,
            playtime_forever_mins: 74_160,
            last_played: Some(1_766_000_000),
            last_updated: Some(1_766_100_000),
            state_flags: 4,
            build_id: Some(100),
            executable_hint: Some(PathBuf::from("/games/cs2.sh")),
            ..Default::default()
        },
        GameEntry {
            appid: 440,
            name: "Team Fortress 2".to_string(),
            installed: true,
            owned_via_account: true,
            size_on_disk: 24 * 1024 * 1024 * 1024,
            playtime_forever_mins: 1_500,
            state_flags: 6, // update required
            ..Default::default()
        },
        GameEntry {
            appid: 105600,
            name: "Terraria".to_string(),
            installed: false,
            owned_via_account: true,
            playtime_forever_mins: 0,
            ..Default::default()
        },
        GameEntry {
            appid: 1628350,
            name: "Steam Linux Runtime 3.0 (sniper)".to_string(),
            installed: true,
            is_tool_or_runtime: true,
            size_on_disk: 500 * 1024 * 1024,
            ..Default::default()
        },
    ];
    app.settings.favorites = vec![730];
    app.settings.wishlist.push(WishlistEntry {
        appid: 620,
        name: "Portal 2".to_string(),
        category: "Co-op".to_string(),
        target_discount_pct: 50,
    });
    app.protondb_cache.insert(
        730,
        Some(ProtonDbSummary {
            appid: 730,
            tier: "native".to_string(),
            confidence: "strong".to_string(),
            trending_tier: "native".to_string(),
            total: 1200,
            score: 0.9,
        }),
    );
    app.achievements_cache.insert(
        730,
        vec![AchievementStat {
            name: "WIN_MATCH".to_string(),
            global_percent: 62.5,
        }],
    );
    app.news_feed = vec![NewsItem {
        gid: "1".to_string(),
        appid: 730,
        app_name: "Counter-Strike 2".to_string(),
        title: "Patch Notes".to_string(),
        url: "https://store.steampowered.com/news".to_string(),
        author: "Valve".to_string(),
        contents: "• Fixed crash\n• Improved networking".to_string(),
        feedlabel: "Official".to_string(),
        date: 1_766_000_000,
    }];
    app.app_news.insert(730, app.news_feed.clone());
    app.store_featured = Some(StoreFeatured {
        specials: vec![StoreAppSummary {
            appid: 620,
            name: "Portal 2".to_string(),
            header_image: String::new(),
            discounted: true,
            discount_percent: 80,
            final_price_cents: Some(199),
            original_price_cents: Some(999),
            currency: "USD".to_string(),
            windows: true,
            mac: true,
            linux: true,
        }],
        top_sellers: vec![StoreAppSummary {
            appid: 730,
            name: "Counter-Strike 2".to_string(),
            header_image: String::new(),
            discounted: false,
            discount_percent: 0,
            final_price_cents: Some(0),
            original_price_cents: Some(0),
            currency: "USD".to_string(),
            windows: true,
            mac: false,
            linux: true,
        }],
        new_releases: Vec::new(),
        coming_soon: Vec::new(),
    });
    app.store_details.insert(
        620,
        StoreAppDetails {
            appid: 620,
            name: "Portal 2".to_string(),
            app_type: "game".to_string(),
            short_description: "Co-op puzzle game with HDR & controller support.".to_string(),
            about_text: "Full description".to_string(),
            developers: vec!["Valve".to_string()],
            publishers: vec!["Valve".to_string()],
            release_date: "Apr 18, 2011".to_string(),
            price_formatted: Some("$9.99".to_string()),
            discount_percent: 80,
            genres: vec!["Puzzle".to_string()],
            categories: vec!["Co-op".to_string(), "Full controller support".to_string()],
            screenshots: vec![StoreScreenshot {
                thumbnail_url: String::new(),
                full_url: "https://example.com/s.jpg".to_string(),
            }],
            windows: true,
            linux: true,
            total_positive: 9800,
            total_negative: 200,
            review_summary: Some("Overwhelmingly Positive".to_string()),
            reviews: vec![StoreReviewSnippet {
                author_playtime_hrs: 18.5,
                voted_up: true,
                text: "Great game!".to_string(),
                timestamp: 1_766_000_000,
            }],
            current_players: Some(12_345),
            ..Default::default()
        },
    );
    app.inspected_depots.insert(
        730,
        AppDepotInspection {
            appid: 730,
            name: "Counter-Strike 2".to_string(),
            app_type: "game".to_string(),
            change_number: 12345,
            latest_public_build_id: Some(100),
            branches: vec![AppBranchInfo {
                name: "public".to_string(),
                build_id: Some(100),
                time_updated: Some(1_766_000_000),
                description: None,
                pwd_required: false,
            }],
            depots: vec![DepotMetadata {
                depot_id: 731,
                name: "Content".to_string(),
                os_list: Some("linux".to_string()),
                max_size: Some(68 * 1024 * 1024 * 1024),
                public_manifest_id: Some(999),
                branch_manifests: vec![("public".to_string(), 999)],
                is_dlc_or_shared: false,
                shared_install: None,
            }],
        },
    );
    app.downloads.push(DownloadTask {
        id: 1,
        appid: 440,
        name: "Team Fortress 2".to_string(),
        depot_id: 441,
        branch: "public".to_string(),
        manifest_id: Some(111),
        target_dir: PathBuf::from("/tmp/tf2"),
        status: DownloadStatus::Downloading,
        bytes_downloaded: 500,
        total_bytes: 1000,
        files_completed: 2,
        total_files: 4,
        speed_bps: 1024.0 * 1024.0,
        current_file: "tf/pak01.vpk".to_string(),
        speed_history: vec![1.0, 2.0, 3.0],
        error: None,
    });
    app.friends = vec![
        FriendEntry {
            steam_id: 1,
            persona_name: "InGameFriend".to_string(),
            avatar_hash: None,
            status: PersonaStatus::Online,
            game_id: 730,
            game_name: Some("Counter-Strike 2".to_string()),
            rich_presence: Some("Match".to_string()),
            last_seen_online: None,
            unread_count: 1,
        },
        FriendEntry {
            steam_id: 2,
            persona_name: "OnlineFriend".to_string(),
            avatar_hash: None,
            status: PersonaStatus::Online,
            game_id: 0,
            game_name: None,
            rich_presence: None,
            last_seen_online: None,
            unread_count: 0,
        },
        FriendEntry {
            steam_id: 3,
            persona_name: "OfflineFriend".to_string(),
            avatar_hash: None,
            status: PersonaStatus::Offline,
            game_id: 0,
            game_name: None,
            rich_presence: None,
            last_seen_online: Some(1_765_000_000),
            unread_count: 0,
        },
    ];
    app.active_chat_friend = Some(1);
    app.chat_messages.insert(
        1,
        vec![ChatMessage {
            from_steam_id: 1,
            sender_name: "InGameFriend".to_string(),
            text: "gg!".to_string(),
            timestamp: 1_766_000_000,
            is_outgoing: false,
        }],
    );
    app.external_plugins.push(LoadedPlugin {
        manifest: PluginManifest {
            id: "demo-exec".to_string(),
            name: "Demo Exec".to_string(),
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            description: "Exec action plugin".to_string(),
            permissions: vec!["exec".to_string()],
            game_actions: vec![PluginAction {
                label: "Run Demo".to_string(),
                kind: PluginActionKind::Command,
                target: "echo".to_string(),
                args: vec!["hi".to_string()],
                appids: Vec::new(),
            }],
            store_links: Vec::new(),
            quick_links: Vec::new(),
            launch_env: Vec::new(),
            launch_args_prefix: Vec::new(),
            theme_accent: Some("#ff6b35".to_string()),
        },
        path: PathBuf::from("/tmp/demo-exec/plugin.json"),
    });
    app.plugin_errors
        .push("Sample bad manifest error".to_string());
    app.storage_breakdown.push(StorageBreakdown {
        library_path: PathBuf::from("/home/user/.local/share/Steam"),
        shadercache_bytes: 120 * 1024 * 1024,
        compatdata_bytes: 900 * 1024 * 1024,
        downloading_bytes: 0,
        workshop_bytes: 50 * 1024 * 1024,
    });
    app.settings.servers.push(DedicatedServerConfig {
        id: 1,
        name: "Local TF2 Practice".to_string(),
        preset: ServerPreset::Tf2Dedicated,
        executable: PathBuf::from("/srv/tf2/srcds_run"),
        working_dir: PathBuf::from("/srv/tf2"),
        map: "pl_upward".to_string(),
        max_players: 24,
        port: 27015,
        lan_only: true,
        bot_quota: 8,
        extra_args: String::new(),
    });
    app.process_snapshots.push(ProcessSnapshot {
        id: 1,
        label: "Local TF2 Practice".to_string(),
        kind: ManagedKind::Server { config_id: 1 },
        pid: 4242,
        uptime_secs: 95,
        command_line: "srcds_run -game tf".to_string(),
        rss_bytes: 180 * 1024 * 1024,
        alive: true,
        paused: true,
        exit_code: None,
        console_lines: vec!["Server listening on 27015".to_string()],
    });
    app.active_console_proc = Some(1);
    app.media_track = Some(MediaTrack {
        service: "org.mpris.MediaPlayer2.spotify".to_string(),
        player_name: "spotify".to_string(),
        title: "Midnight City".to_string(),
        artist: "M83".to_string(),
        playing: true,
    });
    app.self_pss_bytes = 87 * 1024 * 1024;
    app.self_rss_bytes = 175 * 1024 * 1024;
}

fn assert_shapes_finite(shapes: &[egui::epaint::ClippedShape], label: &str) {
    for cs in shapes {
        assert!(
            cs.clip_rect.min.is_finite() && cs.clip_rect.max.is_finite(),
            "{label}: non-finite clip_rect {:?}",
            cs.clip_rect
        );
        match &cs.shape {
            Shape::Rect(r) => {
                assert!(
                    r.rect.min.is_finite() && r.rect.max.is_finite(),
                    "{label}: non-finite rect {:?}",
                    r.rect
                );
            }
            Shape::Text(t) => {
                assert!(
                    t.pos.is_finite(),
                    "{label}: non-finite text pos {:?}",
                    t.pos
                );
            }
            Shape::Circle(c) => {
                assert!(
                    c.center.is_finite() && c.radius.is_finite(),
                    "{label}: non-finite circle {:?}",
                    c
                );
            }
            Shape::Mesh(m) => {
                for v in &m.vertices {
                    assert!(
                        v.pos.is_finite(),
                        "{label}: non-finite mesh vertex {:?}",
                        v.pos
                    );
                }
            }
            _ => {}
        }
    }
}

fn render_twice(
    ctx: &egui::Context,
    app: &mut OxideSteamApp,
    size: [f32; 2],
    label: &str,
) -> egui::FullOutput {
    let mut last = None;
    for _ in 0..2 {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(size[0], size[1]))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            app.render_ui_body(ui);
        });
        assert_shapes_finite(&out.shapes, label);
        out.textures_delta.clear();
        if let Some(mut prev) = last.replace(out) {
            prev.textures_delta.clear();
        }
    }
    last.expect("rendered output")
}

#[test]
fn startup_defaults_expand_uncategorized_and_keep_bell_clean() {
    let rt = make_rt();
    let ctx = egui::Context::default();
    let app = OxideSteamApp::new_for_test(&ctx, rt.handle().clone());
    assert!(
        app.group_cloud_open,
        "UNCATEGORIZED sidebar group should be expanded on startup"
    );
    assert!(app.notification_log.is_empty());
    assert_eq!(app.unread_notifications, 0);
}

#[test]
fn renders_every_ui_view_tab_and_modal_without_panics_or_nans() {
    let rt = make_rt();
    let ctx = egui::Context::default();
    let mut app = OxideSteamApp::new_for_test(&ctx, rt.handle().clone());
    populate_app(&mut app);

    for size in [[1360.0, 840.0], [920.0, 580.0]] {
        // Library Home & Detail
        app.active_tab = NavTab::Library;
        app.library_view_mode = LibraryViewMode::Grid;
        render_twice(&ctx, &mut app, size, "library_home");

        app.library_view_mode = LibraryViewMode::Detail;
        app.selected_game_appid = Some(730);
        let detail_out = render_twice(&ctx, &mut app, size, "library_detail_730");

        // Verify all 4 Play Bar stat headers share the exact same Y baseline
        let mut label_ys = std::collections::HashMap::new();
        for cs in &detail_out.shapes {
            if let Shape::Text(t) = &cs.shape {
                let txt = t.galley.job.text.as_str();
                if matches!(
                    txt,
                    "CLOUD STATUS" | "LAST PLAYED" | "PLAY TIME" | "DISK USAGE"
                ) {
                    label_ys.insert(txt.to_string(), t.pos.y);
                }
            }
        }
        assert_eq!(label_ys.len(), 4, "Expected all 4 Play Bar stat headers");
        let ys: Vec<f32> = label_ys.values().copied().collect();
        for y in &ys {
            assert!(
                (y - ys[0]).abs() < 0.5,
                "Play Bar headers misaligned: {label_ys:?}"
            );
        }

        // Verify all Play Bar stat VALUES share the exact same Y baseline too
        let mut val_ys = std::collections::HashMap::new();
        for cs in &detail_out.shapes {
            if let Shape::Text(t) = &cs.shape {
                let txt = t.galley.job.text.as_str();
                if matches!(txt, "Up to date" | "68.00 GB" | "1236 hrs") {
                    val_ys.insert(txt.to_string(), t.pos.y);
                }
            }
        }
        assert_eq!(val_ys.len(), 3, "Expected Play Bar stat values: {val_ys:?}");
        let vys: Vec<f32> = val_ys.values().copied().collect();
        for y in &vys {
            assert!(
                (y - vys[0]).abs() < 0.5,
                "Play Bar values misaligned: {val_ys:?}"
            );
        }

        // Verify bottom-bar text bounding boxes NEVER overlap each other at this viewport width
        let bottom_y_min = size[1] - 34.0;
        let mut bottom_texts: Vec<(String, Rect)> = Vec::new();
        for cs in &detail_out.shapes {
            if let Shape::Text(t) = &cs.shape
                && t.pos.y >= bottom_y_min
            {
                let r = Rect::from_min_size(t.pos, t.galley.size());
                let clipped = r.intersect(cs.clip_rect);
                if clipped.width() > 1.0 && clipped.height() > 1.0 {
                    bottom_texts.push((t.galley.job.text.clone(), clipped));
                }
            }
        }
        for i in 0..bottom_texts.len() {
            for j in (i + 1)..bottom_texts.len() {
                let (la, ra) = &bottom_texts[i];
                let (lb, rb) = &bottom_texts[j];
                let inter = ra.intersect(*rb);
                assert!(
                    inter.width() <= 1.0 || inter.height() <= 1.0,
                    "Bottom bar overlap at {size:?}: '{la}' {ra:?} overlaps '{lb}' {rb:?}"
                );
            }
        }

        // Verify top-bar Row 1 text bounding boxes NEVER overlap each other
        let mut top_texts: Vec<(String, Rect)> = Vec::new();
        for cs in &detail_out.shapes {
            if let Shape::Text(t) = &cs.shape
                && t.pos.y < 28.0
            {
                let r = Rect::from_min_size(t.pos, t.galley.size());
                let clipped = r.intersect(cs.clip_rect);
                if clipped.width() > 1.0 && clipped.height() > 1.0 {
                    top_texts.push((t.galley.job.text.clone(), clipped));
                }
            }
        }
        for i in 0..top_texts.len() {
            for j in (i + 1)..top_texts.len() {
                let (la, ra) = &top_texts[i];
                let (lb, rb) = &top_texts[j];
                let inter = ra.intersect(*rb);
                assert!(
                    inter.width() <= 1.0 || inter.height() <= 1.0,
                    "Top bar Row 1 overlap at {size:?}: '{la}' {ra:?} overlaps '{lb}' {rb:?}"
                );
            }
        }

        // Verify top-right Account Pill stays snug to its text (never stretches across Row 1)
        let acct_rect = detail_out.shapes.iter().find_map(|cs| {
            if let Shape::Rect(r) = &cs.shape
                && r.rect.top() >= 0.0
                && r.rect.bottom() <= 28.0
                && r.rect.left() > size[0] * 0.6
                && (r.rect.height() - 22.0).abs() < 1.0
                && r.rect.width() > 40.0
            {
                Some(r.rect)
            } else {
                None
            }
        });
        assert!(
            acct_rect.is_some_and(|r| r.width() < 180.0),
            "Top-right account pill should be snug (< 180px), got {acct_rect:?} at {size:?}"
        );

        // Store (Featured, Search, Wishlist, Detail)
        app.active_tab = NavTab::Store;
        app.selected_store_appid = None;
        app.store_show_wishlist = false;
        app.store_search_results.clear();
        render_twice(&ctx, &mut app, size, "store_featured");

        app.store_search_results = app.store_featured.as_ref().unwrap().specials.clone();
        render_twice(&ctx, &mut app, size, "store_search");
        app.store_search_results.clear();

        app.store_show_wishlist = true;
        render_twice(&ctx, &mut app, size, "store_wishlist");
        app.store_show_wishlist = false;

        app.selected_store_appid = Some(620);
        render_twice(&ctx, &mut app, size, "store_detail_620");

        // News / Community
        app.active_tab = NavTab::News;
        render_twice(&ctx, &mut app, size, "news");

        // Profile
        app.active_tab = NavTab::Profile;
        render_twice(&ctx, &mut app, size, "profile");

        // Downloads (with & without inspector)
        app.active_tab = NavTab::Downloads;
        app.show_depot_inspector = true;
        app.dl_appid_input = "730".to_string();
        render_twice(&ctx, &mut app, size, "downloads_inspector");

        // Plugins tabs 0..3
        app.active_tab = NavTab::Plugins;
        for tab in 0..=3 {
            app.plugins_tab = tab;
            render_twice(&ctx, &mut app, size, &format!("plugins_tab_{tab}"));
        }

        // Servers tabs 0..1
        app.active_tab = NavTab::Servers;
        for tab in 0..=1 {
            app.servers_tab = tab;
            render_twice(&ctx, &mut app, size, &format!("servers_tab_{tab}"));
        }

        // Settings
        app.active_tab = NavTab::Settings;
        render_twice(&ctx, &mut app, size, "settings");
    }

    // Overlays, Drawers, and Modals
    app.saved_accounts = vec![
        crate::models::SavedSession {
            account_name: "login_user".to_string(),
            refresh_token: "tok1".to_string(),
            steam_id: 76561198000000001,
            persona_name: Some("akuur".to_string()),
            avatar_hash: None,
        },
        crate::models::SavedSession {
            account_name: "alt_login".to_string(),
            refresh_token: "tok2".to_string(),
            steam_id: 76561198000000002,
            persona_name: Some("SecondAccount".to_string()),
            avatar_hash: None,
        },
    ];
    app.show_account_menu = true;
    let menu_out = render_twice(&ctx, &mut app, [1360.0, 840.0], "account_menu_open");
    let menu_texts: Vec<String> = menu_out
        .shapes
        .iter()
        .filter_map(|cs| match &cs.shape {
            Shape::Text(t) => Some(t.galley.job.text.clone()),
            _ => None,
        })
        .collect();
    assert!(
        menu_texts.iter().any(|t| t.contains("SecondAccount")),
        "Account switcher should display second saved account IGN: {menu_texts:?}"
    );
    assert!(
        menu_texts.iter().any(|t| t.contains("Sign Out")),
        "Account menu should include Sign Out option"
    );
    assert!(
        menu_texts.iter().all(|t| !t.contains("login_user")),
        "Account switcher should show IGN instead of login username"
    );
    app.show_account_menu = false;

    app.settings.show_friends_drawer = true;
    app.show_notifications_popup = true;
    app.show_add_game_modal = true;
    app.show_command_palette = true;
    app.palette_query = "cs".to_string();
    render_twice(&ctx, &mut app, [1360.0, 840.0], "overlays_all");
    app.show_command_palette = false;
    app.show_add_game_modal = false;

    app.show_login_modal = true;
    for ltab in [LoginTab::Qr, LoginTab::Credentials, LoginTab::Anonymous] {
        app.login_tab = ltab;
        app.login_state = LoginFlowState::Idle;
        render_twice(&ctx, &mut app, [1360.0, 840.0], "login_modal");
    }

    // Empty states across all 8 tabs
    let mut empty_app = OxideSteamApp::new_for_test(&ctx, rt.handle().clone());
    for tab in [
        NavTab::Library,
        NavTab::Store,
        NavTab::News,
        NavTab::Profile,
        NavTab::Downloads,
        NavTab::Plugins,
        NavTab::Servers,
        NavTab::Settings,
    ] {
        empty_app.active_tab = tab;
        render_twice(
            &ctx,
            &mut empty_app,
            [1360.0, 840.0],
            &format!("empty_{tab:?}"),
        );
    }

    // All 5 Theme presets render cleanly on Library Home
    app.active_tab = NavTab::Library;
    app.library_view_mode = LibraryViewMode::Grid;
    for &preset in ThemePreset::ALL {
        app.set_theme_preset(&ctx, preset);
        render_twice(&ctx, &mut app, [1360.0, 840.0], preset.label());
    }
}

#[test]
fn stateful_qol_and_filter_helpers_behave_correctly() {
    let rt = make_rt();
    let ctx = egui::Context::default();
    let mut app = OxideSteamApp::new_for_test(&ctx, rt.handle().clone());
    populate_app(&mut app);

    // Smart collections & uncategorized cloud group
    let (favs, installed, cloud, tools) = app.sidebar_groups();
    assert_eq!(favs, vec![730]);
    assert_eq!(installed, vec![730, 440]);
    assert_eq!(cloud, vec![105600]);
    assert_eq!(tools, vec![1628350]);

    app.smart_collection = SmartCollection::OverTenHours;
    let (_, inst_10h, _, _) = app.sidebar_groups();
    assert_eq!(inst_10h, vec![730, 440]);

    app.smart_collection = SmartCollection::ProtonPlatinum;
    let (_, inst_plat, _, _) = app.sidebar_groups();
    assert_eq!(inst_plat, vec![730]);
    app.smart_collection = SmartCollection::None;

    // History navigation
    app.go_library_home();
    app.select_library_game(730);
    app.switch_tab(NavTab::Plugins);
    assert!(app.can_go_back());
    app.go_back();
    assert_eq!(app.active_tab, NavTab::Library);
    assert_eq!(app.selected_game_appid, Some(730));
    app.go_forward();
    assert_eq!(app.active_tab, NavTab::Plugins);

    // Muted per-game non-error notification suppressed; errors still shown
    app.settings
        .game_overrides
        .entry(730)
        .or_default()
        .mute_notifications = true;
    app.push_toast_for_game(730, "noisy info", false);
    assert!(app.notification_log.is_empty());
    app.push_toast_for_game(730, "real failure", true);
    assert_eq!(app.notification_log.len(), 1);

    // Shortcuts & Wishlist
    app.add_non_steam_shortcut("DemoApp".into(), PathBuf::from("/bin/true"), String::new());
    let sc_id = app.settings.shortcuts[0].synthetic_appid();
    assert!(app.games.iter().any(|g| g.appid == sc_id));
    app.remove_non_steam_shortcut(sc_id);
    assert!(!app.games.iter().any(|g| g.appid == sc_id));

    assert!(app.is_wishlisted(620));
    app.toggle_wishlist(620, "Portal 2");
    assert!(!app.is_wishlisted(620));

    // All theme presets apply cleanly
    for &p in ThemePreset::ALL {
        app.set_theme_preset(&ctx, p);
    }
}
