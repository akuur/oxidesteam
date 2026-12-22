<p align="center">
  <img src="assets/logo.png" width="128" alt="OxideSteam Logo" />
</p>

<h1 align="center">OxideSteam</h1>

<p align="center">
  <a href=".github/workflows/ci.yml"><img src="https://img.shields.io/badge/CI-GitHub%20Actions-2088FF?logo=githubactions&logoColor=white" alt="CI" /></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-1.95%2B%20%282024%29-orange?logo=rust&logoColor=white" alt="Rust" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-green.svg" alt="License: MIT" /></a>
</p>

A lightweight, native desktop Steam client written in Rust — built with `eframe`/`egui` (`glow`, Wayland/X11) and pure `rustls` (no Electron/CEF, no OpenSSL dependency). Connects directly to Valve's Steam CM servers for authentication, owned games, friends/chat, PICS metadata, and depot downloads while integrating smoothly with local Steam libraries and Proton/Linux runtimes.

> **Disclaimer**: OxideSteam is an independent, unofficial open-source project and is not affiliated with, endorsed by, or sponsored by Valve Corporation. Steam is a trademark of Valve Corporation.

![OxideSteam Library Home](assets/screenshots/library-home.png)

## Screenshots

| Game Detail | Store | Downloads & Depots |
| :---: | :---: | :---: |
| ![Game Detail](assets/screenshots/game-detail.png) | ![Store](assets/screenshots/store.png) | ![Downloads](assets/screenshots/downloads.png) |

## Features

- **Faithful Desktop Layout**: Two-row `#171a21` header (`Steam | View | Friends | Games | Help`, notification popover, account pill, `← →` history stack, `STORE | LIBRARY | COMMUNITY | PROFILE`) and bottom bar (`Add a Game`, `Manage Downloads`, `Friends & Chat`).
- **Local Library & Launcher**: Scans `libraryfolders.vdf`, `appmanifest_*.acf`, hashed `appcache/librarycache/<appid>/<hash>/` artwork, 32×32 sidebar game icons, Steam Linux Runtimes, and Proton prefixes (`pfx/drive_c` / `version`). Hybrid launching invokes `steam://rungameid/<appid>` via your `steam` binary/wrapper, with optional direct launch for native Linux executables.
- **Direct Steam Authentication**:
  - **QR Code** sign-in via `steamroom-client` with live rendered `qrcode` matrix
  - **Username & Password** login (RSA-encrypted directly to Valve CM servers) with Steam Guard mobile/email code and mobile app confirmation support
  - Optional saved refresh-token resume (`~/.config/oxidesteam/session.json`, written with mode `0600`)
  - One-click **Anonymous CM** connection for inspecting public app metadata, branches, and depots
- **Owned Games Sync**: Syncs cloud/owned titles via `steam-vent` (`IPlayerService/GetOwnedGames`) and merges them with local installs.
- **Friends & Live Chat**: Toggleable right-side drawer with collapsible `IN-GAME` / `ONLINE` / `OFFLINE` groups, persona status switcher, avatars, recent message history, and live send/receive over `steam-vent`.
- **Store, Reviews & News**: Blue gradient Store sub-nav ribbon, search, Featured & Recommended carousel with live 2×2 screenshots, discount offer cards, full app pages, live player counts, news feeds, and reviews powered by Valve's current `IUserReviewsService/GetAppReviews/v1/` endpoint.
- **Downloads & Depot Inspector**: Live PICS branch/build/manifest/depot inspection over Steam CM, real-time bandwidth bar graph, and pipelined depot downloading/decryption/verification via `steamroom` + `steamroom-client`. Writes Steam-compatible `appmanifest_<appid>.acf` files for downloaded apps.

## Requirements (Linux)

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
# Clone the repository (replace <your-username> with your GitHub handle)
git clone https://github.com/<your-username>/oxidesteam.git
cd oxidesteam

# Build optimized release binary
cargo build --release --locked

# Launch OxideSteam
./target/release/oxidesteam
```

### Useful CLI Flags

```bash
# Run a live non-interactive check (local Steam scan, Store API, anonymous CM, PICS, QR challenge)
./target/release/oxidesteam --smoke-test

# Open directly to a specific view (useful for testing/screenshots)
./target/release/oxidesteam --start-view home        # or: store, downloads, community, profile
./target/release/oxidesteam --start-view game:730    # open a specific App ID detail page
```

## Architecture

```text
src/
├── main.rs                 # Entry point, CLI flags (--smoke-test, --start-view), app icon
├── lib.rs                  # Library crate exports for tests
├── app.rs                  # Application state, history stack, event polling, eframe::App
├── models.rs               # Domain types, AppSettings, StateFlags decoder, formatters
├── theme.rs                # Steam-inspired dark palette, gradients, fonts, styled controls
├── backend/
│   ├── mod.rs              # Async backend coordinator (mpsc command/event channels)
│   ├── config.rs           # Settings & chmod-0600 session persistence, disk image cache
│   ├── local_steam.rs      # VDF/ACF scanner, Proton/runtime detection, game launcher
│   ├── web_api.rs          # Store featured/search/details, news, player counts, reviews
│   ├── images.rs           # Non-blocking local/HTTP image decoder + QR code renderer
│   ├── steam_cm.rs         # steamroom auth/PICS + steam-vent owned games/friends/chat
│   └── downloads.rs        # steamroom-client depot downloader & appmanifest writer
└── ui/
    ├── mod.rs              # Top 2-row chrome, menus, bottom bar, modals, toasts
    ├── icons.rs            # Crisp vector painter icons (zero font-glyph fallbacks)
    ├── library.rs          # Sidebar tree, Home shelves, and 2-column Game Detail page
    ├── store.rs            # Storefront ribbon, spotlight carousel, offers, app pages
    ├── downloads.rs        # Bandwidth graph, depot inspector/downloader, installed rows
    ├── friends.rs          # Toggleable Friends & Chat drawer
    ├── news.rs             # Filterable Community / News feed
    ├── profile.rs          # Account/profile header, stats, and recent activity
    ├── login.rs            # QR Code / Password + Steam Guard / Anonymous CM modal
    └── settings.rs         # Launch mode, download path, store region, cache, diagnostics
```

## Privacy & Security

- **No local credential scraping**: OxideSteam never reads `loginusers.vdf`, `config.vdf`, or any auth tokens/secrets from your official Steam installation.
- **No stored passwords**: Password logins are RSA-encrypted directly to Valve's Steam CM servers; passwords are cleared immediately after submission.
- **Explicit token opt-in**: Refresh tokens are only saved to `~/.config/oxidesteam/session.json` (`chmod 0600`) when **Remember session token** is enabled.
- **Pure `rustls`**: All HTTPS and WebSocket TLS traffic uses `rustls` (no OpenSSL/native-tls runtime quirks).

## Verification Status

| Area | Status |
| --- | --- |
| Unit tests (`cargo test --all-targets`) | 9/9 passing (VDF/ACF, update flags, runtime detection, PICS, HTML/BBCode stripping, query encoding, dir sanitization) |
| Lint & formatting | `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean |
| Live non-interactive `--smoke-test` | Verified: local library/artwork/Proton scanning, Store Featured/Search/Details/Reviews/Players/News, anonymous CM (`steamroom` + `steam-vent`), PICS inspection (Apps `480` & `105600`), live QR challenge generation |
| Authenticated end-to-end flows | **Requires user sign-in** — owned-games sync, live friends list & chat messaging, and encrypted/owned depot downloads are implemented against official `steam-vent`/`steamroom` APIs but were not exercised with real account credentials |

## Known Limitations

- Games relying on Steamworks DRM or VAC still launch through your official Steam client/wrapper (`steam://rungameid/<appid>`).
- Primary testing and packaging target Linux (Wayland & X11).
- Updating an existing `README` clone URL: replace `<your-username>` above once published to GitHub.

## Contributing & License

Contributions are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md) and [CHANGELOG.md](CHANGELOG.md). Licensed under the [MIT License](LICENSE).
