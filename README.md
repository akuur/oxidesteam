<p align="center">
  <img src="assets/logo.png" width="112" alt="OxideSteam Logo" />
</p>

<h1 align="center">OxideSteam</h1>

<p align="center">
  A fast, lightweight native desktop Steam client written in Rust — built with <code>eframe</code>/<code>egui</code> (<code>glow</code>, Wayland/X11) and pure <code>rustls</code>.<br />
  No Electron/CEF. No OpenSSL dependency. ~51–87 MB PSS idle RAM in a single native process.
</p>

<p align="center">
  <a href=".github/workflows/ci.yml"><img src="https://img.shields.io/badge/CI-GitHub%20Actions-2088FF?logo=githubactions&logoColor=white" alt="CI" /></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-1.95%2B%20%282024%29-orange?logo=rust&logoColor=white" alt="Rust" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-green.svg" alt="License: MIT" /></a>
</p>

> **Disclaimer**: OxideSteam is an independent, unofficial open-source project and is not affiliated with, endorsed by, or sponsored by Valve Corporation. Steam is a trademark of Valve Corporation.

![OxideSteam Library Home](assets/screenshots/library-home.png)

## Screenshots

| Game Detail (ProtonDB, Stats & News) | Store & Spotlight |
| :---: | :---: |
| ![Game Detail](assets/screenshots/game-detail.png) | ![Store](assets/screenshots/store.png) |

| Downloads & Depot Inspector | Plugins & Extensions Hub |
| :---: | :---: |
| ![Downloads](assets/screenshots/downloads.png) | ![Plugins](assets/screenshots/plugins.png) |

| Processes & Dedicated Servers |
| :---: |
| ![Servers & Running](assets/screenshots/servers.png) |

## Resource Footprint

Measured on Arch Linux (KDE Plasma Wayland) against the official Steam client (`18` processes including `steamwebhelper` / `steamrt64`):

| Metric | OxideSteam | Regular Steam |
| :--- | ---: | ---: |
| **RAM (PSS — proportional share)** | **~51–87 MiB** *(50.8 MiB fresh idle)* | **748.0 MiB** |
| **RAM (RSS — summed)** | **117.6–175.8 MiB** | 1,587.2 MiB |
| **Processes** | **1** | 18 |
| **Threads** | **17** | 189 |
| **Release binary / Client dirs** | **43 MiB** | 1,515 MiB *(2,029 MiB w/ `package` cache)* |

*Regular Steam was measured signed in with its Chromium `steamwebhelper` stack active; OxideSteam was measured signed out / idle without active depot downloads. Launching Steamworks/DRM games via `steam://` still invokes official Steam.*

## Features

### Core Steam Client
- **1:1 Steam Desktop UI**: Flat matte `#171d25` two-row header (`Steam · View · Friends · Games · Help`, Megaphone, Notifications bell, snug multi-account switcher pill with 2px status accent stripe, `← →` history, `STORE · LIBRARY · COMMUNITY · <IGN>`), `0px`–`2px` sharp corners across cards/art/controls, `#323a46` flat buttons, `#1a9fff` accents across every core view and extra OxideSteam page, and a 3-column non-overlapping bottom bar (`Add a Game`, `Servers & Running`, live PSS RAM readout, `Manage Downloads`, MPRIS mini-player, `Friends & Chat`).
- **Direct Steam CM Authentication & Account Switcher**:
  - **QR Code** sign-in via `steamroom-client` with live rendered `qrcode` matrix
  - **Username & Password** login (RSA-encrypted directly to Valve CM servers) with Steam Guard mobile/email code and mobile confirmation support
  - **Multi-Account Switcher** displaying your Steam **IGN (`persona_name`)** and real avatar, quick presence switcher (`Online` / `Away` / `Busy` / `Invisible`), saved sessions in `~/.config/oxidesteam/accounts.json` (`chmod 0600`), and one-click **Anonymous CM** mode
- **Local Library & Launcher**: Scans `libraryfolders.vdf`, `appmanifest_*.acf`, hashed `appcache/librarycache/<appid>/<hash>/` artwork, 32×32 sidebar game icons, Proton prefixes (`pfx/drive_c` / `version`), and Steam Linux Runtimes. Supports both hybrid (`steam://rungameid/<appid>`) and tracked **Direct** native Linux launches, plus **Non-Steam shortcuts**.
- **Store, Reviews, Hardware Badges & Local Wishlist**: Classic `#1b2838` Steam Store theme with sharp blue ribbon, flush search bar & button, **Hide DLC / Soundtrack / Demo** clutter filter, Featured carousel with live 2×2 screenshots, flush `#4c6b22` / `#344654` discount cards, full app pages with hardware/feature badges (`Linux Native`, `VR`, `Controller`, `Co-op`, `HDR`, `Ultrawide`), live player counts, reviews via `IUserReviewsService/GetAppReviews/v1/`, and a persistent **Wishlist** with custom categories and target discount alerts.
- **Friends & Live Chat**: Right-side drawer with collapsible `IN-GAME` / `ONLINE` / `OFFLINE` groups, avatars, recent message history, and live send/receive over `steam-vent`.
- **Downloads & Depot Inspector**: Live PICS branch/build/manifest/depot inspection over Steam CM, real-time bandwidth area graph, and pipelined depot downloading/decryption/verification writing Steam-compatible `appmanifest_<appid>.acf` files.

### Plugins & Power-User Extensions
- **Plugins Hub (`Plugins & Extensions`)** with **6 built-in plugins**:
  1. **ProtonDB Compatibility** — live tier badges (`Native`, `Platinum`, `Gold`, `Silver`, `Bronze`, `Borked`) on Game Detail pages
  2. **SteamDB & PCGamingWiki Links** — quick external buttons on Game Detail and Store pages
  3. **MangoHud & GameMode** — auto-detects `mangohud`, `gamemoderun`, `gamescope`, and `steamcmd` on `PATH`, with per-game **Gamescope** (`w`/`h`/`fps`/`FSR`/`FS`), **HDR** (`ENABLE_HDR_WSI=1 DXVK_HDR=1`), and `PROTON_LOG=1` toggles
  4. **Steam Storage Analyzer** — scans `shadercache`, `compatdata`, `downloading`, and `workshop` disk usage per library
  5. **Collections, Notes & Launch Args** — custom tags, smart filter dropdown (`All`, `Platinum+`, `10h+`, `Unplayed`, `>10 GB`, `Updated`, `Hidden`), per-game **Hide from Library**, **Mute Alerts**, personal notes, editable **HowLongToBeat** times, launch flags, and `KEY=VAL` env vars
  6. **Theme Studio & Compact Mode** — 5 live presets (`Steam Classic`, `Oxide Ember`, `Midnight Violet`, `Emerald Deck`, `High Contrast`), custom `#rrggbb` accent override, and compact sidebar rows
- **External Declarative Plugins** (`~/.config/oxidesteam/plugins/<id>/plugin.json`): supports `game_actions` (`url`, `open_path`, `command`), `store_links`, `quick_links`, `launch_env`, `launch_args_prefix`, and `theme_accent` overrides with `{appid}`, `{name}`, `{install_dir}`, `{compat_dir}`, and `{steam_root}` templates. URL actions enforce `http://`/`https://`; `command` actions invoke binaries directly without a shell and stay disabled until explicitly trusted (`exec`). Includes a one-click **Create Example** button and an in-app **Create Plugin** builder.
- **Global Achievements, Local Screenshots & Custom Artwork**: zero-auth global achievement percentages (`ISteamUserStats/GetGlobalAchievementPercentagesForApp/v2/`), local Steam screenshot galleries (`userdata/<id>/760/remote/<appid>/screenshots/`), custom cover/hero URL or file overrides, and optional **SteamGridDB** search using your own API key.
- **Multi-Game Process Manager & Dedicated Servers**: run multiple Direct-mode games, shortcuts, or headless dedicated servers (`TF2 Dedicated 232250`, `Valheim Dedicated 896660`, or Custom) with live PID, uptime, RSS RAM, **`Pause`/`Resume` (`SIGSTOP`/`SIGCONT`)**, `Stop` (`SIGTERM`), `Kill` (`SIGKILL`), stdout/stderr console viewer, and interactive `stdin` input.
- **MPRIS Media Mini-Player**: lightweight background `busctl --user` integration on Linux for controlling active Spotify/Firefox/VLC/mpv playback directly from the bottom bar.
- **Command Palette & Shortcuts**:
  - `Ctrl+K` / `Ctrl+P`: fuzzy jump to games, launches, tabs, wishlist, themes, and actions (`Up`/`Down` + `Enter` + `Esc`)
  - `Ctrl+1`–`6`: switch between Store, Library, Community, Downloads, Plugins, and Servers
  - `Ctrl+F` or `/`: focus Library / Store search
  - `Alt+Left` / `Alt+Right` or Mouse Back/Forward (`Extra1` / `Extra2`): history navigation

## Install (Linux x86_64)

### Option 1: One-Line Installer (AppImage + desktop icon)

```bash
curl -fsSL https://raw.githubusercontent.com/akuur/oxidesteam/main/install.sh | bash
```

This downloads the latest `OxideSteam-*-x86_64.AppImage` to `~/.local/bin/oxidesteam` and installs the `.desktop` entry + hicolor icons so it appears in your app launcher with the proper Wayland/KDE/GNOME icon.

To uninstall later:
```bash
curl -fsSL https://raw.githubusercontent.com/akuur/oxidesteam/main/install.sh | bash -s -- --uninstall
```

### Option 2: Download AppImage Manually

Download `OxideSteam-*-x86_64.AppImage` (or the `.tar.gz` archive + `SHA256SUMS.txt`) from the **[Latest Release](https://github.com/akuur/oxidesteam/releases/latest)**:

```bash
chmod +x OxideSteam-*-x86_64.AppImage
./OxideSteam-*-x86_64.AppImage
```

*(Note: on minimal systems without FUSE, run with `APPIMAGE_EXTRACT_AND_RUN=1 ./OxideSteam-*.AppImage`.)*

## Build from Source (Linux)

- Rust `1.95` or newer (Edition `2024`)
- System libraries:
  - **Arch Linux**:
    ```bash
    sudo pacman -S pkgconf wayland libxkbcommon fontconfig mesa
    ```
  - **Debian / Ubuntu**:
    ```bash
    sudo apt-get install pkg-config libwayland-dev libxkbcommon-dev libfontconfig1-dev \
      libx11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
      libgl1-mesa-dev libegl1-mesa-dev
    ```
  - **Fedora**:
    ```bash
    sudo dnf install pkgconf-pkg-config wayland-devel libxkbcommon-devel fontconfig-devel \
      libX11-devel libxcb-devel mesa-libGL-devel mesa-libEGL-devel
    ```

## Build & Run

```bash
git clone https://github.com/akuur/oxidesteam.git
cd oxidesteam

cargo build --release --locked
./target/release/oxidesteam
```

### Linux Desktop Entry & Wayland Icon

OxideSteam sets Wayland `app_id` to `oxidesteam` so compositors like KDE Plasma and GNOME match the installed icon instead of falling back to a generic Wayland icon:

```bash
install -Dm644 assets/logo.svg     ~/.local/share/icons/hicolor/scalable/apps/oxidesteam.svg
install -Dm644 assets/icon-64.png  ~/.local/share/icons/hicolor/64x64/apps/oxidesteam.png
install -Dm644 assets/icon-256.png ~/.local/share/icons/hicolor/256x256/apps/oxidesteam.png
install -Dm644 assets/logo.png     ~/.local/share/icons/hicolor/512x512/apps/oxidesteam.png
sed "s|^Exec=oxidesteam$|Exec=$(pwd)/target/release/oxidesteam|" assets/oxidesteam.desktop \
  > ~/.local/share/applications/oxidesteam.desktop
gtk-update-icon-cache -f -t ~/.local/share/icons/hicolor 2>/dev/null || true
update-desktop-database ~/.local/share/applications 2>/dev/null || true
```

### CLI Flags

```bash
# Non-interactive live check (local Steam, Store API, anonymous CM, PICS, QR challenge)
./target/release/oxidesteam --smoke-test

# Launch directly into a specific view
./target/release/oxidesteam --start-view home        # store, downloads, community, profile, plugins, servers
./target/release/oxidesteam --start-view game:730    # open a specific App ID detail page
```

## Architecture

```text
assets/
├── logo.svg                # Minimalist flat vector icon source (SVG <mask>)
├── logo.png / icon-*.png   # Transparent 512 / 256 / 64 RGBA PNG exports
├── oxidesteam.desktop      # Freedesktop desktop entry template
└── screenshots/            # Verified screenshots shown above
src/
├── main.rs                 # Entry point, CLI flags, Wayland app_id, window icon
├── lib.rs                  # Crate exports
├── app.rs                  # App state, history stack, shortcuts, event polling
├── models.rs               # Domain types, AppSettings, SavedSession, formatters
├── plugins.rs              # Built-in registry & safe JSON plugin manifest engine
├── theme.rs                # Theme Studio presets, gradients, fonts, styled controls
├── ui_tests.rs             # Headless egui UI tests (all views, alignments, overlaps)
├── backend/
│   ├── mod.rs              # Async backend coordinator (mpsc command/event channels)
│   ├── config.rs           # chmod-0600 settings/session/accounts persistence & cache
│   ├── local_steam.rs      # VDF/ACF scanner, Proton/screenshot scan, launcher
│   ├── web_api.rs          # Store, reviews, news, ProtonDB, achievements, SteamGridDB
│   ├── images.rs           # Non-blocking local/HTTP image decoder + QR renderer
│   ├── steam_cm.rs         # steamroom auth/PICS + steam-vent profile/games/friends/chat
│   ├── downloads.rs        # steamroom-client depot downloader & appmanifest writer
│   ├── processes.rs        # Multi-game/server manager, SIGSTOP/SIGCONT, /proc metrics
│   └── mpris.rs            # Lightweight D-Bus media player control via busctl
└── ui/
    ├── mod.rs              # Steam-style top chrome, account switcher, bottom bar, modals
    ├── icons.rs            # Vector painter icons
    ├── library.rs          # Sidebar tree, Filter dropdown, Home shelves, Game Detail
    ├── store.rs            # Store ribbon, spotlight, offers, app pages, Wishlist
    ├── downloads.rs        # Bandwidth graph, depot inspector/downloader, installed rows
    ├── plugins.rs          # Built-in/external plugin hub, creator, Theme & Storage
    ├── servers.rs          # Running processes & dedicated server console manager
    ├── palette.rs          # Ctrl+K / Ctrl+P keyboard-navigable Command Palette
    ├── friends.rs          # Friends & live chat drawer
    ├── news.rs             # Filterable Community / News feed
    ├── profile.rs          # Profile header, stats, and recent activity
    ├── login.rs            # QR / Password + Steam Guard / Anonymous CM modal
    └── settings.rs         # Launch mode, API keys, shortcuts, cache, diagnostics
```

## Privacy & Security

- **No local credential scraping**: OxideSteam never reads `loginusers.vdf`, `config.vdf`, or auth tokens from your official Steam installation.
- **No stored passwords**: Password logins are RSA-encrypted directly to Valve's Steam CM servers and cleared immediately after submission.
- **Private local storage**: `settings.json` (which can hold optional user-provided API keys), `session.json`, and `accounts.json` are all written with `chmod 0600` on Unix.
- **Opt-in plugin execution**: External plugins are declarative JSON manifests; `command` actions invoke binaries directly without a shell and require explicit per-plugin `exec` trust.
- **Pure `rustls`**: All HTTPS and WebSocket TLS traffic uses `rustls`.

## Verification Status

| Area | Status |
| --- | --- |
| Unit & headless UI tests (`cargo test --all-targets`) | **22/22 passing** (VDF/ACF, update flags, runtimes, PICS, HTML/BBCode, plugins, processes, MPRIS, startup defaults, every UI view/modal/empty state at `1360×840` & `920×580`, Play Bar alignment, snug account pill width, and top/bottom bar non-overlap checks) |
| Formatting & lint | `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -D warnings` clean |
| Release build | `cargo build --release --locked` passing (`43 MiB` binary) |
| Live `--smoke-test` | Passing: local library/artwork/Proton scan, Store Featured/Search/Details/Reviews/Players/News, anonymous CM, PICS Apps `480` & `105600`, live QR challenge |
| Authenticated end-to-end flows | **Requires user sign-in** — owned-games sync, live friends/chat, multi-account switching, and owned/encrypted depot downloads target official `steam-vent`/`steamroom` APIs and weren't run with real credentials in CI |

## Known Limitations

- Games relying on Steamworks DRM or VAC still launch through your official Steam client/wrapper (`steam://rungameid/<appid>`).
- `bandwidth_limit_kbps` and `steam_web_api_key` settings are persisted in config as placeholders and are not yet enforced in depot throttling / personal achievement unlock fetching.
- Primary target and testing environment is Linux (Wayland & X11).

## Contributing & License

Contributions are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md) and [CHANGELOG.md](CHANGELOG.md). Licensed under the [MIT License](LICENSE).
