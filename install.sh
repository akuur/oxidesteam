#!/usr/bin/env bash
set -euo pipefail

REPO="akuur/oxidesteam"
APP_NAME="oxidesteam"
BIN_DIR="${HOME}/.local/bin"
APP_DIR="${HOME}/.local/share/applications"
ICON_ROOT="${HOME}/.local/share/icons/hicolor"
INSTALL_PATH="${BIN_DIR}/${APP_NAME}"

if [[ "${1:-}" == "--uninstall" ]]; then
  echo "Removing OxideSteam binary, desktop entry, and icons..."
  rm -f "$INSTALL_PATH" \
        "${APP_DIR}/oxidesteam.desktop" \
        "${ICON_ROOT}/scalable/apps/oxidesteam.svg" \
        "${ICON_ROOT}/64x64/apps/oxidesteam.png" \
        "${ICON_ROOT}/256x256/apps/oxidesteam.png" \
        "${ICON_ROOT}/512x512/apps/oxidesteam.png"
  command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "$ICON_ROOT" >/dev/null 2>&1 || true
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
  command -v kbuildsycoca6 >/dev/null 2>&1 && kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
  echo "Done. User config in ~/.config/oxidesteam was left untouched."
  exit 0
fi

ARCH="$(uname -m)"
if [[ "$ARCH" != "x86_64" ]]; then
  echo "Prebuilt AppImages are currently published for x86_64 (detected: ${ARCH})." >&2
  echo "Please build from source with: cargo build --release --locked" >&2
  exit 1
fi

mkdir -p "$BIN_DIR" "$APP_DIR" \
         "${ICON_ROOT}/scalable/apps" \
         "${ICON_ROOT}/64x64/apps" \
         "${ICON_ROOT}/256x256/apps" \
         "${ICON_ROOT}/512x512/apps"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

if [[ -f "${SCRIPT_DIR}/oxidesteam" && -d "${SCRIPT_DIR}/assets" ]]; then
  echo "Installing OxideSteam from local directory..."
  install -m 755 "${SCRIPT_DIR}/oxidesteam" "$INSTALL_PATH"
  install -m 644 "${SCRIPT_DIR}/assets/logo.svg"     "${ICON_ROOT}/scalable/apps/oxidesteam.svg"
  install -m 644 "${SCRIPT_DIR}/assets/icon-64.png"  "${ICON_ROOT}/64x64/apps/oxidesteam.png"
  install -m 644 "${SCRIPT_DIR}/assets/icon-256.png" "${ICON_ROOT}/256x256/apps/oxidesteam.png"
  install -m 644 "${SCRIPT_DIR}/assets/logo.png"     "${ICON_ROOT}/512x512/apps/oxidesteam.png"
  DESKTOP_SRC="${SCRIPT_DIR}/assets/oxidesteam.desktop"
  sed "s|^Exec=oxidesteam$|Exec=${INSTALL_PATH}|" "$DESKTOP_SRC" > "${APP_DIR}/oxidesteam.desktop"
else
  echo "Fetching latest OxideSteam release from github.com/${REPO}..."
  APPIMAGE_URL="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" \
    | grep -oE 'https://github\.com/[^"]+-x86_64\.AppImage' \
    | head -n 1)"
  if [[ -z "$APPIMAGE_URL" ]]; then
    echo "Could not find an x86_64 AppImage in the latest release." >&2
    exit 1
  fi
  echo "Downloading ${APPIMAGE_URL}..."
  curl -fL --progress-bar -o "${INSTALL_PATH}.tmp" "$APPIMAGE_URL"
  chmod 755 "${INSTALL_PATH}.tmp"
  mv "${INSTALL_PATH}.tmp" "$INSTALL_PATH"

  RAW_BASE="https://raw.githubusercontent.com/${REPO}/main/assets"
  curl -fsSL -o "${ICON_ROOT}/scalable/apps/oxidesteam.svg" "${RAW_BASE}/logo.svg"
  curl -fsSL -o "${ICON_ROOT}/64x64/apps/oxidesteam.png"    "${RAW_BASE}/icon-64.png"
  curl -fsSL -o "${ICON_ROOT}/256x256/apps/oxidesteam.png"  "${RAW_BASE}/icon-256.png"
  curl -fsSL -o "${ICON_ROOT}/512x512/apps/oxidesteam.png"  "${RAW_BASE}/logo.png"
  curl -fsSL "${RAW_BASE}/oxidesteam.desktop" \
    | sed "s|^Exec=oxidesteam$|Exec=${INSTALL_PATH}|" > "${APP_DIR}/oxidesteam.desktop"
fi

chmod 644 "${APP_DIR}/oxidesteam.desktop"
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "$ICON_ROOT" >/dev/null 2>&1 || true
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
command -v kbuildsycoca6 >/dev/null 2>&1 && kbuildsycoca6 --noincremental >/dev/null 2>&1 || true

echo ""
echo "Installed OxideSteam to ${INSTALL_PATH}"
echo "Desktop entry & icons installed (search 'OxideSteam' in your app launcher)."
if [[ ":${PATH}:" != *":${BIN_DIR}:"* ]]; then
  echo "Note: add ${BIN_DIR} to your PATH to run 'oxidesteam' directly from a terminal."
fi
echo "To uninstall later: curl -fsSL https://raw.githubusercontent.com/${REPO}/main/install.sh | bash -s -- --uninstall"
