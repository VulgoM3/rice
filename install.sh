#!/usr/bin/env bash
# =============================================================================
#  Instalador do rice — Hyprland 0.57 (Lua) + Quickshell + matugen
#  + Rice Settings / Rice Wallpapers (Rust)
#
#  Uso:
#    ./install.sh                 instala tudo (pacotes, configs, apps, tema)
#    ./install.sh --no-deps       não instala pacotes do sistema
#    ./install.sh --prebuilt      usa os binários prontos da release no GitHub
#    ./install.sh --skip-build    não compila/baixa os apps (mantém os atuais)
#    ./install.sh --no-backup     não faz backup das configurações atuais
#    ./install.sh --help
#
#  Também pode ser executado direto do GitHub:
#    bash <(curl -fsSL https://raw.githubusercontent.com/VulgoM3/rice/main/install.sh)
# =============================================================================
set -Eeuo pipefail

REPO_SLUG="${RICE_REPO:-VulgoM3/rice}"
RICE_VERSION="${RICE_VERSION:-v0.3.0}"
RICE_BRANCH="${RICE_BRANCH:-main}"

# ---------------------------------------------------------------------------
# Se o script foi executado via pipe/curl (sem o repositório local), clona o
# repositório em um diretório temporário e reexecuta o instalador de lá.
# ---------------------------------------------------------------------------
SELF="${BASH_SOURCE[0]:-}"
REPO_DIR=""
if [ -n "$SELF" ]; then
    REPO_DIR="$(cd -- "$(dirname -- "$SELF")" 2>/dev/null && pwd || true)"
fi
if [ -z "$REPO_DIR" ] || [ ! -f "$REPO_DIR/rice-settings/Cargo.toml" ] || [ ! -d "$REPO_DIR/config" ]; then
    printf '==> Baixando o repositório %s...\n' "$REPO_SLUG"
    if ! command -v git >/dev/null 2>&1; then
        printf 'erro: git é necessário para instalar via curl. Instale o git ou clone o repositório manualmente.\n' >&2
        exit 1
    fi
    TMP_CLONE="$(mktemp -d "${TMPDIR:-/tmp}/rice-install.XXXXXX")"
    if ! git clone --depth 1 --branch "$RICE_BRANCH" "https://github.com/$REPO_SLUG.git" "$TMP_CLONE/rice" >/dev/null 2>&1; then
        rm -rf "$TMP_CLONE"
        printf 'erro: não foi possível clonar https://github.com/%s.git\n' "$REPO_SLUG" >&2
        exit 1
    fi
    if bash "$TMP_CLONE/rice/install.sh" "$@"; then
        RC=0
    else
        RC=$?
    fi
    rm -rf "$TMP_CLONE"
    exit "$RC"
fi
unset RICE_BOOTSTRAP_TMP || true

TARGET_HOME="${HOME:?HOME não está definido}"
INSTALL_DEPS=1
BUILD_APP=1
PREBUILT=0
DO_BACKUP=1
BACKUP_FILE=""

# ---------------------------------------------------------------------------
# Saída
# ---------------------------------------------------------------------------
if [ -t 1 ]; then
    C_BLUE=$'\033[1;34m'; C_GREEN=$'\033[1;32m'; C_YELLOW=$'\033[1;33m'; C_RED=$'\033[1;31m'; C_RESET=$'\033[0m'
else
    C_BLUE=""; C_GREEN=""; C_YELLOW=""; C_RED=""; C_RESET=""
fi
log()  { printf '%s==>%s %s\n' "$C_BLUE" "$C_RESET" "$*"; }
ok()   { printf '%s  ✓%s %s\n' "$C_GREEN" "$C_RESET" "$*"; }
warn() { printf '%s  !%s %s\n' "$C_YELLOW" "$C_RESET" "$*" >&2; }
die()  { printf '%serro:%s %s\n' "$C_RED" "$C_RESET" "$*" >&2; exit 1; }

usage() {
    cat <<'EOF'
Instalador do rice (Hyprland + Quickshell + matugen + Rice Settings)

Uso: ./install.sh [opções]

Opções:
  --no-deps       não instala pacotes do sistema (Arch: pacman)
  --prebuilt      baixa os binários prontos (rice-settings/rice-wallpaper) da release
  --skip-build    não compila nem baixa os apps (mantém os binários já instalados)
  --no-backup     não faz backup das configurações atuais
  -h, --help      mostra esta ajuda

O que é instalado:
  ~/.config/hypr, ~/.config/quickshell/rice, ~/.config/matugen,
  ~/.config/kitty, ~/.config/gtk-3.0, ~/.config/gtk-4.0, ~/.config/qt6ct,
  ~/.config/fastfetch, ~/.config/btop, ~/.config/starship.toml, ~/.config/rice,
  ~/.config/waybar e ~/.config/wofi (waybar = barra alternativa; wofi = launcher padrão)
  ~/.local/bin/rice/*  (theme, app-theme, launcher, clipboard, notifications, powermenu, dashboard, screenshot)
  ~/.local/bin/rice-settings e ~/.local/bin/rice-wallpaper (+ .desktop e ícones)
  ~/Pictures/wallpaper.png (somente se ainda não existir)
  bloco "rice: shell" no ~/.bashrc (fastfetch, Starship, aliases, zoxide, fzf)
  tema inicial gerado com matugen (modo dark, esquema scheme-vibrant)

Instalação direta do GitHub:
  bash <(curl -fsSL https://raw.githubusercontent.com/VulgoM3/rice/main/install.sh)
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        -h|--help) usage; exit 0 ;;
        --no-deps) INSTALL_DEPS=0 ;;
        --prebuilt) PREBUILT=1 ;;
        --skip-build) BUILD_APP=0 ;;
        --no-backup) DO_BACKUP=0 ;;
        -y|--yes) : ;;
        *) die "opção desconhecida: $1 (use --help)" ;;
    esac
    shift
done

# ---------------------------------------------------------------------------
# Dependências (Arch Linux)
# ---------------------------------------------------------------------------
PACMAN_PKGS=(
    # Hyprland e utilitários
    hyprland hyprpaper hypridle hyprlock hyprpolkitagent hyprpicker
    xdg-desktop-portal-hyprland xdg-desktop-portal-gtk uwsm
    # Shell e tema
    quickshell matugen
    # Terminal e shell
    kitty fastfetch btop starship eza zoxide bat fzf fd
    # Launcher padrão (wofi) e barra alternativa (waybar; barra padrão = Quickshell)
    waybar wofi
    # Apps e visual
    dolphin qt6ct
    materia-gtk-theme papirus-icon-theme vimix-cursors
    inter-font ttf-jetbrains-mono-nerd ttf-nerd-fonts-symbols
    # Utilitários do rice
    cliphist wl-clipboard grim slurp swappy
    brightnessctl playerctl
    pipewire pipewire-pulse wireplumber polkit
    networkmanager bluez bluez-utils
    # Base
    python curl lua
)

install_dependencies() {
    local missing=()
    local pkg

    if ! command -v pacman >/dev/null 2>&1; then
        warn "pacman não encontrado (não-Arch). Instale manualmente as dependências descritas no README."
        return 0
    fi

    for pkg in "${PACMAN_PKGS[@]}"; do
        pacman -Qq "$pkg" >/dev/null 2>&1 || missing+=("$pkg")
    done

    if [ "$BUILD_APP" = 1 ] && [ "$PREBUILT" = 0 ]; then
        if ! command -v cargo >/dev/null 2>&1 && [ ! -x "$TARGET_HOME/.cargo/bin/cargo" ]; then
            missing+=("rust")
        fi
        if ! command -v cc >/dev/null 2>&1 && ! command -v gcc >/dev/null 2>&1 && ! command -v clang >/dev/null 2>&1; then
            missing+=("base-devel")
        fi
    fi

    if [ "${#missing[@]}" -eq 0 ]; then
        ok "Dependências do sistema já instaladas."
        return 0
    fi

    if [ "$INSTALL_DEPS" = 0 ]; then
        warn "Pacotes ausentes (ignorados por --no-deps): ${missing[*]}"
        return 0
    fi

    log "Instalando pacotes ausentes: ${missing[*]}"
    if [ "$(id -u)" -eq 0 ]; then
        pacman -S --needed --noconfirm "${missing[@]}" || die "falha ao instalar pacotes com pacman (rode 'pacman -Syu' e tente de novo)."
    elif command -v sudo >/dev/null 2>&1; then
        sudo pacman -S --needed --noconfirm "${missing[@]}" || die "falha ao instalar pacotes com pacman (rode 'sudo pacman -Syu' e tente de novo)."
    else
        die "sem sudo para instalar: ${missing[*]}. Rode como root, instale os pacotes manualmente ou use --no-deps."
    fi
    ok "Pacotes instalados."
}

# ---------------------------------------------------------------------------
# Backup das configurações atuais
# ---------------------------------------------------------------------------
backup_current_configs() {
    [ "$DO_BACKUP" = 1 ] || { log "Backup ignorado (--no-backup)."; return 0; }

    local state_dir="${XDG_STATE_HOME:-$TARGET_HOME/.local/state}"
    local backup_dir="$state_dir/rice/backups"
    local stamp backup rel
    local existing=()
    local rels=(
        .config/hypr
        .config/quickshell/rice
        .config/matugen
        .config/kitty
        .config/gtk-3.0
        .config/gtk-4.0
        .config/qt6ct
        .config/fastfetch
        .config/btop
        .config/waybar
        .config/wofi
        .config/starship.toml
        .config/rice
        .bashrc
        .zshrc
        .local/bin/rice
        .local/bin/rice-settings
        .local/bin/rice-wallpaper
        .local/share/applications/rice-settings.desktop
        .local/share/applications/rice-wallpaper.desktop
        .local/share/icons/hicolor/scalable/apps/rice-settings.svg
        .local/share/icons/hicolor/scalable/apps/rice-wallpaper.svg
    )

    for rel in "${rels[@]}"; do
        if [ -e "$TARGET_HOME/$rel" ] || [ -L "$TARGET_HOME/$rel" ]; then
            existing+=("$rel")
        fi
    done
    if [ "${#existing[@]}" -eq 0 ]; then
        log "Nada para fazer backup (instalação limpa)."
        return 0
    fi

    mkdir -p "$backup_dir"
    stamp="$(date +%Y%m%d-%H%M%S)"
    backup="$backup_dir/pre-install-$stamp.tar.gz"
    local tar_err="$backup_dir/.tar-$stamp.err"
    if tar --ignore-failed-read -czf "$backup" -C "$TARGET_HOME" "${existing[@]}" 2>"$tar_err"; then
        if [ -s "$tar_err" ]; then
            warn "backup criado com avisos (alguns arquivos podem estar faltando):"
            sed 's/^/    /' "$tar_err" | head -5 >&2 || true
        fi
        rm -f "$tar_err"
        BACKUP_FILE="$backup"
        ok "Backup salvo em $backup"
    else
        rm -f "$backup"
        if [ -s "$tar_err" ]; then
            warn "não foi possível criar o backup completo; continuando mesmo assim:"
            sed 's/^/    /' "$tar_err" | head -5 >&2 || true
        else
            warn "não foi possível criar o backup das configurações atuais; continuando mesmo assim."
        fi
        rm -f "$tar_err"
    fi
}

# ---------------------------------------------------------------------------
# Configurações e scripts
# ---------------------------------------------------------------------------
subst_home() {
    local file="$1"
    local esc="${TARGET_HOME//\\/\\\\}"
    esc="${esc//&/\\&}"
    esc="${esc//|/\\|}"
    sed -i "s|__HOME__|$esc|g" "$file"
}

subst_home_in_dir() {
    local dir="$1"
    local f
    while IFS= read -r f; do
        [ -n "$f" ] && subst_home "$f"
    done < <(grep -rlI -- '__HOME__' "$dir" 2>/dev/null || true)
}

install_configs() {
    log "Instalando configurações em $TARGET_HOME/.config..."
    local dir
    mkdir -p "$TARGET_HOME/.config"
    for dir in hypr quickshell/rice matugen kitty gtk-3.0 gtk-4.0 qt6ct \
               fastfetch btop waybar wofi rice; do
        mkdir -p "$TARGET_HOME/.config/$dir"
        cp -a "$REPO_DIR/config/$dir/." "$TARGET_HOME/.config/$dir/"
    done
    if [ -f "$REPO_DIR/config/starship.toml" ]; then
        install -m644 "$REPO_DIR/config/starship.toml" "$TARGET_HOME/.config/starship.toml"
    fi
    # Substitui __HOME__ pelo HOME real do usuário apenas nos arquivos instalados
    for dir in hypr matugen qt6ct waybar; do
        subst_home_in_dir "$TARGET_HOME/.config/$dir"
    done
    ok "Configurações instaladas."
}

install_scripts() {
    log "Instalando scripts do rice em $TARGET_HOME/.local/bin/rice..."
    local f rc
    install -d -m755 "$TARGET_HOME/.local/bin/rice"
    for f in "$REPO_DIR"/local/bin/rice/*; do
        [ -f "$f" ] || continue
        install -m755 "$f" "$TARGET_HOME/.local/bin/rice/$(basename "$f")"
    done

    # Garante ~/.local/bin no PATH do shell
    if [ ! -e "$TARGET_HOME/.bashrc" ]; then
        printf '# rice: binários do usuário\nexport PATH="$HOME/.local/bin:$PATH"\n' > "$TARGET_HOME/.bashrc"
    fi
    for rc in "$TARGET_HOME/.bashrc" "$TARGET_HOME/.zshrc"; do
        [ -f "$rc" ] || continue
        if ! grep -q '\.local/bin' "$rc"; then
            printf '\n# rice: binários do usuário\nexport PATH="$HOME/.local/bin:$PATH"\n' >> "$rc"
            log "PATH atualizado em $rc"
        fi
    done

    # Carrega o shell do rice (fastfetch, Starship, aliases, zoxide, fzf)
    # Obs.: shell.sh usa recursos de bash (shopt, starship init bash); zsh recebe só o PATH.
    local bashrc="$TARGET_HOME/.bashrc"
    if [ -f "$bashrc" ] && ! grep -q '>>> rice: shell >>>' "$bashrc"; then
        cat >> "$bashrc" <<'EOF'

# >>> rice: shell >>>
# Prompt Starship, fastfetch, aliases, zoxide e fzf (edite em ~/.config/rice/shell.sh)
if [ -f "$HOME/.config/rice/shell.sh" ]; then
    . "$HOME/.config/rice/shell.sh"
fi
# <<< rice: shell <<<
EOF
        log "Shell do rice (fastfetch, Starship, aliases) adicionado em ~/.bashrc"
    fi
    ok "Scripts instalados."
}

prepare_wallpaper() {
    local wp="$TARGET_HOME/Pictures/wallpaper.png"
    mkdir -p "$TARGET_HOME/Pictures"
    if [ ! -f "$wp" ]; then
        install -m644 "$REPO_DIR/assets/wallpaper.png" "$wp"
        ok "Wallpaper padrão instalado em $wp"
    else
        ok "Mantendo o wallpaper existente em $wp"
    fi
}

apply_initial_theme() {
    local theme="$TARGET_HOME/.local/bin/rice/theme"
    [ -x "$theme" ] || return 0
    if ! command -v matugen >/dev/null 2>&1; then
        warn "matugen não encontrado — tema inicial não gerado (rode depois: ~/.local/bin/rice/theme <wallpaper>)."
        return 0
    fi
    log "Gerando paleta Material You e tema inicial (matugen)..."
    if "$theme" "$TARGET_HOME/Pictures/wallpaper.png" dark scheme-vibrant; then
        ok "Tema inicial aplicado."
    else
        warn "não foi possível gerar o tema inicial agora; aplique depois com: ~/.local/bin/rice/theme <wallpaper>"
    fi
}

# ---------------------------------------------------------------------------
# Apps (Rust)
# ---------------------------------------------------------------------------
install_app_assets() {
    local icon_dir="$TARGET_HOME/.local/share/icons/hicolor/scalable/apps"
    local app_dir="$TARGET_HOME/.local/share/applications"
    local name
    install -d "$icon_dir" "$app_dir"
    install -m644 "$REPO_DIR/rice-settings/assets/rice-settings.svg" "$icon_dir/rice-settings.svg"
    install -m644 "$REPO_DIR/rice-settings/assets/rice-wallpaper.svg" "$icon_dir/rice-wallpaper.svg"
    for name in rice-settings rice-wallpaper; do
        install -m644 "$REPO_DIR/rice-settings/assets/$name.desktop" "$app_dir/$name.desktop"
        subst_home "$app_dir/$name.desktop"
    done
}

install_app_from_source() {
    log "Compilando e instalando rice-settings + rice-wallpaper (release)..."
    (
        cd "$REPO_DIR/rice-settings"
        bash ./install.sh
    )
}

install_app_prebuilt() {
    command -v curl >/dev/null 2>&1 || die "curl não encontrado para baixar os binários prontos."
    local tmp base
    tmp="$(mktemp -d "${TMPDIR:-/tmp}/rice-prebuilt.XXXXXX")"
    base="https://github.com/$REPO_SLUG/releases/download/$RICE_VERSION"
    log "Baixando binários prontos ($RICE_VERSION) de $REPO_SLUG..."
    if ! curl -fL --retry 3 --connect-timeout 20 -o "$tmp/rice-settings" "$base/rice-settings" \
        || ! curl -fL --retry 3 --connect-timeout 20 -o "$tmp/rice-wallpaper" "$base/rice-wallpaper"; then
        rm -rf "$tmp"
        die "falha ao baixar os binários de $base — compile com cargo (instale rust + base-devel) ou verifique a release."
    fi
    if ! curl -fL --retry 3 --connect-timeout 20 -o "$tmp/SHA256SUMS" "$base/SHA256SUMS"; then
        rm -rf "$tmp"
        die "falha ao baixar SHA256SUMS de $base; não é seguro instalar binários sem verificar o checksum."
    fi
    if command -v sha256sum >/dev/null 2>&1; then
        local n_settings n_wallpaper
        n_settings="$(grep -Ec '  rice-settings$' "$tmp/SHA256SUMS" || true)"
        n_wallpaper="$(grep -Ec '  rice-wallpaper$' "$tmp/SHA256SUMS" || true)"
        if [ "$n_settings" -ne 1 ] || [ "$n_wallpaper" -ne 1 ] \
            || ! grep -E '  (rice-settings|rice-wallpaper)$' "$tmp/SHA256SUMS" > "$tmp/sums.txt" \
            || ! (cd "$tmp" && sha256sum -c sums.txt >/dev/null 2>&1); then
            rm -rf "$tmp"
            die "checksum dos binários não confere com SHA256SUMS da release; instalação abortada."
        fi
    else
        warn "sha256sum não encontrado — checksum dos binários não verificado."
    fi
    install -Dm755 "$tmp/rice-settings" "$TARGET_HOME/.local/bin/rice-settings"
    install -Dm755 "$tmp/rice-wallpaper" "$TARGET_HOME/.local/bin/rice-wallpaper"
    rm -rf "$tmp"
    install_app_assets
    ok "Binários prontos instalados."
}

install_apps() {
    if [ "$BUILD_APP" = 0 ]; then
        log "Apps não alterados (--skip-build)."
        return 0
    fi

    if [ "$PREBUILT" = 1 ]; then
        install_app_prebuilt
        return 0
    fi

    # cargo pode estar em ~/.cargo/bin (rustup) e fora do PATH atual
    if ! command -v cargo >/dev/null 2>&1 && [ -x "$TARGET_HOME/.cargo/bin/cargo" ]; then
        export PATH="$TARGET_HOME/.cargo/bin:$PATH"
    fi

    if command -v cargo >/dev/null 2>&1; then
        if install_app_from_source; then
            ok "rice-settings e rice-wallpaper compilados e instalados."
            return 0
        fi
        warn "a compilação falhou; tentando os binários prontos da release..."
    else
        warn "cargo/rust não encontrado; tentando os binários prontos da release..."
    fi
    install_app_prebuilt
}

finish() {
    local app_dir="$TARGET_HOME/.local/share/applications"
    local icon_base="$TARGET_HOME/.local/share/icons/hicolor"
    if command -v update-desktop-database >/dev/null 2>&1 && [ -d "$app_dir" ]; then
        update-desktop-database "$app_dir" >/dev/null 2>&1 || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1 && [ -d "$icon_base" ]; then
        gtk-update-icon-cache -q -t "$icon_base" >/dev/null 2>&1 || true
    fi
    if [ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ] && command -v hyprctl >/dev/null 2>&1; then
        hyprctl reload >/dev/null 2>&1 || true
    fi

    printf '\n%sInstalação do rice concluída!%s\n\n' "$C_GREEN" "$C_RESET"
    printf '  Configs : %s/.config/{hypr,quickshell/rice,matugen,kitty,gtk-3.0,gtk-4.0,qt6ct}\n' "$TARGET_HOME"
    printf '            %s/.config/{fastfetch,btop,waybar,wofi,rice} + starship.toml\n' "$TARGET_HOME"
    printf '  Scripts : %s/.local/bin/rice/  (theme, app-theme, launcher, clipboard, notifications, powermenu, dashboard, screenshot)\n' "$TARGET_HOME"
    printf '  Apps    : %s/.local/bin/rice-settings e %s/.local/bin/rice-wallpaper\n' "$TARGET_HOME" "$TARGET_HOME"
    if [ -n "$BACKUP_FILE" ]; then
        printf '  Backup  : %s\n' "$BACKUP_FILE"
    fi
    cat <<'EOF'

Atalhos principais:
  SUPER + Return        terminal (kitty)
  SUPER + R / D         launcher
  SUPER + I             Rice Settings (atalhos, tema, barra, Hyprland)
  SUPER + SHIFT + W     Rice Wallpapers (wallpapers locais e online)
  SUPER + N             notificações
  SUPER + SHIFT + V     histórico do clipboard
  SUPER + Escape        menu de energia
  Print                 screenshot da região
  SUPER + Print         screenshot da tela inteira

Próximos passos:
  - Se estiver em uma sessão gráfica agora: saia e entre de novo no Hyprland
    (ou rode: hyprctl reload && qs -c rice ipc call theme reload).
  - Abra um terminal novo: fastfetch, Starship e aliases (eza/bat/zoxide/fzf)
    são carregados pelo ~/.bashrc via ~/.config/rice/shell.sh.
  - Ajuste o monitor em ~/.config/hypr/config/monitors.lua se necessário.
  - Teste o tema: ~/.local/bin/rice/theme ~/Pictures/wallpaper.png dark scheme-vibrant
  - Temas individuais de Waybar, wofi, kitty, btop, fastfetch, Starship, fzf,
    hyprlock, GTK e Qt: abra "Temas dos apps" no Rice Settings ou use
    ~/.local/bin/rice/app-theme list
  - wofi é o launcher padrão (SUPER + R / D e botão da barra); waybar é a
    barra alternativa opcional (o Quickshell continua para painéis, notificações,
    clipboard, OSD e menu de energia; não rode Waybar e Quickshell juntos).
EOF
}

# ---------------------------------------------------------------------------
# Execução
# ---------------------------------------------------------------------------
log "Instalando o rice para $TARGET_HOME (repositório: $REPO_DIR)"
install_dependencies
backup_current_configs
install_configs
install_scripts
prepare_wallpaper
install_apps
apply_initial_theme
finish
