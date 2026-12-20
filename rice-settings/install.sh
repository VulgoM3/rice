#!/usr/bin/env bash
# Compila (release) e instala o Rice Settings e o Rice Wallpapers neste usuário.
# Uso: ./install.sh
set -euo pipefail

cd "$(dirname "$0")"

cargo build --release --locked

BIN_DIR="$HOME/.local/bin"
ICON_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"
APP_DIR="$HOME/.local/share/applications"
DESKTOP_DIR="$HOME/.local/share/applications"

install -Dm755 target/release/rice-settings "$BIN_DIR/rice-settings"
install -Dm755 target/release/rice-wallpaper "$BIN_DIR/rice-wallpaper"

install -Dm644 assets/rice-settings.svg "$ICON_DIR/rice-settings.svg"
install -Dm644 assets/rice-wallpaper.svg "$ICON_DIR/rice-wallpaper.svg"

install -Dm644 assets/rice-settings.desktop "$DESKTOP_DIR/rice-settings.desktop"
install -Dm644 assets/rice-wallpaper.desktop "$DESKTOP_DIR/rice-wallpaper.desktop"

# Ajusta o Exec dos .desktop para o HOME atual (os assets usam __HOME__).
esc_home="${HOME//\\/\\\\}"
esc_home="${esc_home//&/\\&}"
esc_home="${esc_home//|/\\|}"
sed -i "s|__HOME__|$esc_home|g" "$DESKTOP_DIR/rice-settings.desktop" "$DESKTOP_DIR/rice-wallpaper.desktop"

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t "$HOME/.local/share/icons/hicolor" >/dev/null 2>&1 || true

echo "Instalado:"
echo "  $BIN_DIR/rice-settings"
echo "  $BIN_DIR/rice-wallpaper"
echo "  $DESKTOP_DIR/rice-settings.desktop"
echo "  $DESKTOP_DIR/rice-wallpaper.desktop"
