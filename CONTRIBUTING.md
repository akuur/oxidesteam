# Contributing to OxideSteam

Thanks for your interest in contributing to OxideSteam!

## Development Setup

### Prerequisites
- Rust `1.95` or newer (Edition `2024`)
- Linux build dependencies:
  - **Arch Linux**: `pkgconf wayland libxkbcommon fontconfig mesa`
  - **Debian / Ubuntu**: `pkg-config libwayland-dev libxkbcommon-dev libfontconfig1-dev libx11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libgl1-mesa-dev libegl1-mesa-dev`
  - **Fedora**: `pkgconf-pkg-config wayland-devel libxkbcommon-devel fontconfig-devel libX11-devel libxcb-devel mesa-libGL-devel mesa-libEGL-devel`

### Checks Before Opening a Pull Request

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo run -- --smoke-test
```

## Security & Privacy Rules
- Never read or extract credentials from the user's official Steam installation (`loginusers.vdf`, `config.vdf`, `ssfn*`, etc.).
- Never commit tokens, `session.json`, `settings.json`, or personal Steam screenshots/logs.
- Use `rustls` (already configured via `reqwest`) rather than introducing `openssl-sys` or `native-tls`.

## Code Layout
- `src/app.rs`: Application state, navigation history, event polling, and `eframe::App` loop.
- `src/models.rs`: Domain structs, settings, and formatting helpers.
- `src/theme.rs`: Color palette, fonts, gradients, and reusable button/frame helpers.
- `src/backend/`: Local VDF/ACF scanner, Steam Web API client, async image cache, Steam CM (`steamroom` + `steam-vent`), and depot downloader.
- `src/ui/`: Desktop UI views (`library`, `store`, `downloads`, `friends`, `news`, `profile`, `settings`, `login`, and vector `icons`).
