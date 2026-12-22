# Changelog

All notable changes to OxideSteam are documented in this file.

## [0.2.0] - 2026-12-23

### Changed
- Overhauled the entire UI to match Valve's real Steam desktop client 1:1 across all core views and extra pages (`Plugins & Extensions`, `Processes & Dedicated Servers`, `Command Palette`, `Settings`, `Profile`, `Community`, `Friends & Chat`, `Login`, and popups): flat matte `#171d25` chrome, `0px`–`2px` corners, `#323a46` flat buttons, underline sub-tabs, muted tag chips, gradient sidebar headers with inline `(count)`, sharp `0px` game capsules and `WHAT'S NEW` cards, classic `#1b2838` Steam Store backdrop, flush search bar + button, and flush `#4c6b22` / `#344654` discount/price blocks.
- Refreshed all 6 README screenshots in `assets/screenshots/`.
- Added spacing before standalone BBCode patch-note subheadings in Game Detail activity posts.

### Fixed
- Fixed the top-right account switcher pill stretching across Row 1 (`right_r`); it is now snugly content-measured with a 2px status accent stripe on the left edge of the avatar, guarded by a regression test in `src/ui_tests.rs`.
- Fixed the Store ribbon search icon button appearing on the left of the input inside the right-aligned layout.

## [0.1.0] - 2026-12-22

### Added
- Native Rust desktop Steam client built with `eframe`/`egui 0.38.1` (`glow`, Wayland/X11) and pure `rustls`.
- Local Steam library scanner supporting `libraryfolders.vdf`, `appmanifest_*.acf`, hashed `appcache/librarycache/<appid>/<hash>/` artwork, 32×32 sidebar game icons, Linux runtimes, and accurate Proton detection (`pfx/drive_c` / `version`).
- Hybrid game launcher (`steam://rungameid/<appid>` via detected `steam` wrapper, or optional direct native executable launch).
- Modern Steam-style desktop UI featuring:
  - Two-row top chrome (`Steam | View | Friends | Games | Help`, megaphone, notification popover, account pill, `← →` history stack, `STORE | LIBRARY | COMMUNITY | PROFILE`).
  - Bottom bar (`+ Add a Game`, centered `Manage Downloads` with live progress, `Friends & Chat`).
  - Library Home (`WHAT'S NEW` news strip, `RECENT GAMES` lead banner + capsule shelf, `ALL GAMES` grid) and Game Detail page (hero vignette, `logo.png`, gradient `PLAY` bar, Activity Feed, right-rail player count/reviews/screenshots/depots).
  - Steam Store browser (sub-nav ribbon, search, Featured & Recommended carousel with live 2×2 screenshots, discount cards, and full app pages).
  - Downloads manager with live bandwidth bar graph, collapsible Steam CM Depot Inspector & Downloader (`steamroom` + `steamroom-client`), and installed manifest rows.
  - Toggleable Friends & Chat drawer (`steam-vent`), filterable Community news feed, Profile summary, and Settings/Diagnostics.
- Direct Steam authentication (`QR Code`, `Password` with RSA encryption and Steam Guard device/email/mobile confirmation, optional `chmod 0600` refresh token resume, and anonymous CM connection).
- Live reviews integration using Valve's `IUserReviewsService/GetAppReviews/v1/` API.
- CLI flags: `--smoke-test` (live non-interactive backend check) and `--start-view <home|store|downloads|community|profile|game:APPID>`.
- GitHub Actions CI workflow, MIT license, contributing guide, and issue templates.
