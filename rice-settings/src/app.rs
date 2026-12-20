//! Estado da aplicação, tema visual do egui, sidebar, toasts e loop de eventos.

use crate::app_themes::{self, AppThemeCatalog};
use crate::backend::{
    self, Backend, BackendCommand, BackendEvent, ServiceStatus, ThumbEvent, ThumbPool, Versions,
    WallpaperEntry,
};
use crate::config::{
    self, atomic_write, load_wallpaper_folders, mtime, normalize_combo, parse_binds_lua,
    parse_config_js, parse_general_lua, parse_hypridle, parse_programs_lua, parse_theme_lua,
    read_opt, save_wallpaper_folders, set_config_var, set_general_lua, set_hypridle,
    set_theme_lua, validate_lua_syntax, BindEntry, GeneralLuaValues, HyprIdleValues, Paths, Scalar,
    ThemeLuaValues,
};
use crate::online::{
    DownloadJob, OnlineEvent, OnlineItem, OnlinePool, OnlineSort, OnlineSource, SearchQuery,
    RESOLUTIONS,
};
use crate::pages;
use crate::theme::{scheme_name, with_alpha, Mode, Palette, ThemeState};
use crate::widgets::{self, icons};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Margin, RichText, Stroke, TextStyle,
};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

// ---------------------------------------------------------------------------
// Páginas e modo
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppMode {
    Settings,
    Wallpaper,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Appearance,
    AppThemes,
    Wallpaper,
    Shortcuts,
    Shell,
    Hyprland,
    Power,
    System,
}

impl Page {
    pub const ALL: [Page; 9] = [
        Page::Home,
        Page::Appearance,
        Page::AppThemes,
        Page::Wallpaper,
        Page::Shortcuts,
        Page::Shell,
        Page::Hyprland,
        Page::Power,
        Page::System,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Page::Home => "Início",
            Page::Appearance => "Aparência",
            Page::AppThemes => "Temas dos apps",
            Page::Wallpaper => "Wallpaper",
            Page::Shortcuts => "Atalhos",
            Page::Shell => "Barra & Shell",
            Page::Hyprland => "Hyprland",
            Page::Power => "Energia",
            Page::System => "Sistema",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::Home => "Início",
            Page::Appearance => "Aparência",
            Page::AppThemes => "Temas dos aplicativos",
            Page::Wallpaper => "Wallpapers",
            Page::Shortcuts => "Atalhos de teclado",
            Page::Shell => "Barra & Shell",
            Page::Hyprland => "Hyprland",
            Page::Power => "Energia e tela",
            Page::System => "Sistema",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Home => "Visão geral do seu rice — tema, wallpaper e serviços em tempo real.",
            Page::Appearance => "Modo, esquema de cores e paleta Material You gerados pelo matugen.",
            Page::AppThemes => "Escolha o tema de cada app: Waybar, wofi, kitty, btop, fastfetch, Starship, fzf, hyprlock, GTK e Qt.",
            Page::Wallpaper => "Clique em uma imagem para aplicar no desktop e no tema em tempo real.",
            Page::Shortcuts => "Altere, adicione ou remova atalhos do Hyprland (binds.lua).",
            Page::Shell => "Aparência e comportamento do Quickshell (Config.js).",
            Page::Hyprland => {
                "Resolução dos monitores, perfil de performance, geometria das janelas e entrada."
            }
            Page::Power => {
                "Idle, apagar a tela, bloquear e suspender automaticamente (hypridle.conf)."
            }
            Page::System => "Versões, arquivos de configuração e ações de manutenção.",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Page::Home => icons::HOME,
            Page::Appearance => icons::PALETTE,
            Page::AppThemes => icons::THEME,
            Page::Wallpaper => icons::WALLPAPER,
            Page::Shortcuts => icons::KEYBOARD,
            Page::Shell => icons::SHELL,
            Page::Hyprland => icons::MONITOR,
            Page::Power => icons::LIGHTNING,
            Page::System => icons::COG,
        }
    }

    pub fn arg(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::Appearance => "appearance",
            Page::AppThemes => "app-themes",
            Page::Wallpaper => "wallpaper",
            Page::Shortcuts => "shortcuts",
            Page::Shell => "shell",
            Page::Hyprland => "hyprland",
            Page::Power => "power",
            Page::System => "system",
        }
    }

    pub fn from_arg(s: &str) -> Option<Page> {
        let s = s.trim().to_lowercase();
        Page::ALL.into_iter().find(|p| p.arg() == s || p.label().to_lowercase() == s)
    }
}

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Cli {
    pub mode: AppMode,
    pub page: Option<Page>,
    pub screenshot: Option<PathBuf>,
    pub screenshot_delay_ms: u64,
    pub width: f32,
    pub height: f32,
    pub min_width: f32,
    pub min_height: f32,
    pub folders_open: bool,
    pub online: bool,
    pub search: Option<String>,
    pub source: Option<String>,
}

impl Cli {
    pub fn parse(args: impl Iterator<Item = String>, mode: AppMode) -> Result<Self, String> {
        let (w, h, mw, mh) = match mode {
            AppMode::Settings => (1140.0, 760.0, 960.0, 620.0),
            AppMode::Wallpaper => (1180.0, 780.0, 900.0, 600.0),
        };
        let mut cli = Self {
            mode,
            page: None,
            screenshot: None,
            screenshot_delay_ms: 1500,
            width: w,
            height: h,
            min_width: mw,
            min_height: mh,
            folders_open: false,
            online: false,
            search: None,
            source: None,
        };
        let mut args = args.peekable();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--page" | "-p" => {
                    let val = args.next().ok_or_else(|| "faltou valor para --page".to_string())?;
                    let page = Page::from_arg(&val)
                        .ok_or_else(|| format!("página desconhecida: '{}'", val))?;
                    cli.page = Some(page);
                }
                "--screenshot" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "faltou valor para --screenshot".to_string())?;
                    cli.screenshot = Some(PathBuf::from(val));
                }
                "--screenshot-delay" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "faltou valor para --screenshot-delay".to_string())?;
                    cli.screenshot_delay_ms = val
                        .parse::<u64>()
                        .map_err(|_| format!("valor inválido para --screenshot-delay: '{}'", val))?;
                }
                "--size" => {
                    let val = args.next().ok_or_else(|| "faltou valor para --size".to_string())?;
                    let (w, h) = val
                        .split_once('x')
                        .ok_or_else(|| format!("use --size LARGURAxALTURA (ex.: 1140x760), recebido '{}'", val))?;
                    cli.width = w.parse::<f32>().map_err(|_| "largura inválida".to_string())?;
                    cli.height = h.parse::<f32>().map_err(|_| "altura inválida".to_string())?;
                }
                "--folders" => cli.folders_open = true,
                "--online" => cli.online = true,
                "--search" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "faltou valor para --search".to_string())?;
                    cli.search = Some(val);
                    cli.online = true;
                }
                "--source" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "faltou valor para --source".to_string())?;
                    let lower = val.trim().to_lowercase();
                    let src = OnlineSource::ALL
                        .into_iter()
                        .find(|s| s.id() == lower || s.label().to_lowercase() == lower)
                        .ok_or_else(|| {
                            format!("fonte desconhecida: {} (use wallhaven ou openverse)", val)
                        })?;
                    cli.source = Some(src.id().to_string());
                    cli.online = true;
                }
                "-h" | "--help" => return Err(String::new()),
                "-V" | "--version" => {
                    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
                    std::process::exit(0);
                }
                other => return Err(format!("argumento desconhecido: '{}'", other)),
            }
        }
        Ok(cli)
    }
}

fn print_help(bin: &str, mode: AppMode) {
    let desc = match mode {
        AppMode::Settings => "configuração e wallpapers do rice",
        AppMode::Wallpaper => "troca de wallpapers do rice em tempo real",
    };
    let page_hint = match mode {
        AppMode::Settings => "página inicial",
        AppMode::Wallpaper => "página inicial (padrão: wallpaper)",
    };
    print!(
        "{bin} {} — {desc}

Uso: {bin} [opções]

Opções:
  -p, --page <home|appearance|app-themes|wallpaper|shortcuts|shell|hyprland|power|system>
                                {page_hint}
      --size <LARGURAxALTURA>   tamanho inicial da janela
      --folders                 abre o gerenciador de pastas de wallpapers
      --online                  abre a aba de wallpapers da internet
      --source <fonte>          fonte da busca online: wallhaven ou openverse
      --search <termo>          busca wallpapers online (implica --online)
      --screenshot <arquivo>    salva um screenshot da janela e sai (debug)
      --screenshot-delay <ms>   atraso antes do screenshot (padrão: 1500)
  -V, --version                 mostra a versão
  -h, --help                    mostra esta ajuda
",
        env!("CARGO_PKG_VERSION")
    );
}

pub fn main_for(mode: AppMode) -> eframe::Result {
    let bin = std::env::args()
        .next()
        .and_then(|p| Path::new(&p).file_name().map(|s| s.to_string_lossy().to_string()))
        .unwrap_or_else(|| "rice-settings".to_string());
    let cli = match Cli::parse(std::env::args().skip(1), mode) {
        Ok(cli) => cli,
        Err(msg) => {
            if msg.is_empty() {
                print_help(&bin, mode);
                std::process::exit(0);
            }
            eprintln!("erro: {msg}\n");
            print_help(&bin, mode);
            std::process::exit(2);
        }
    };
    run(cli)
}

// ---------------------------------------------------------------------------
// Fonte, estilo e ícone
// ---------------------------------------------------------------------------

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Ok(bytes) = std::fs::read("/usr/share/fonts/inter/InterVariable.ttf") {
        fonts.font_data.insert(
            "inter".to_owned(),
            Arc::new(egui::FontData::from_owned(bytes)),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "inter".to_owned());
    }
    for path in [
        "/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Regular.ttf",
        "/usr/share/fonts/TTF/JetBrainsMonoNerdFontMono-Regular.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "nerd".to_owned(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts.families.insert(
                FontFamily::Name(widgets::ICON_FAMILY.into()),
                vec!["nerd".to_owned()],
            );
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, "nerd".to_owned());
            break;
        }
    }
    ctx.set_fonts(fonts);
}

fn make_icon(p: &Palette) -> egui::IconData {
    let size = 64u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let a = p.primary_container;
    let b = p.tertiary_container;
    let radius = 16.0f32;
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            // distância para cantos arredondados
            let cx = fx.clamp(radius, size as f32 - radius);
            let cy = fy.clamp(radius, size as f32 - radius);
            let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            if d > radius {
                continue;
            }
            let t = (fx + fy) / (2.0 * size as f32);
            let mix = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t).round() as u8;
            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = mix(a.r(), b.r());
            rgba[idx + 1] = mix(a.g(), b.g());
            rgba[idx + 2] = mix(a.b(), b.b());
            rgba[idx + 3] = 255;
        }
    }
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

/// Aplica a paleta do rice como estilo global do egui.
pub fn apply_style(ctx: &egui::Context, p: &Palette) {
    let theme = match p.mode {
        Mode::Dark => egui::Theme::Dark,
        Mode::Light => egui::Theme::Light,
    };
    ctx.set_theme(theme);

    let mut v = match p.mode {
        Mode::Dark => egui::Visuals::dark(),
        Mode::Light => egui::Visuals::light(),
    };
    v.dark_mode = p.mode == Mode::Dark;
    v.panel_fill = p.surface;
    v.window_fill = p.surface_container_low;
    v.window_stroke = Stroke::new(1.0, with_alpha(p.outline_variant, 0.7));
    v.window_corner_radius = CornerRadius::same(16);
    v.menu_corner_radius = CornerRadius::same(12);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(90),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(70),
    };
    v.extreme_bg_color = p.surface_container_lowest;
    v.faint_bg_color = p.surface_container_low;
    v.text_edit_bg_color = Some(p.surface_container_low);
    v.hyperlink_color = p.primary;
    v.warn_fg_color = p.tertiary;
    v.error_fg_color = p.error;
    v.override_text_color = None;
    v.selection.bg_fill = with_alpha(p.primary, 0.45);
    v.selection.stroke = Stroke::new(1.0, p.primary);
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;

    let radius = CornerRadius::same(10);
    v.widgets.noninteractive = egui::style::WidgetVisuals {
        bg_fill: p.surface_container_low,
        weak_bg_fill: p.surface_container_low,
        bg_stroke: Stroke::new(1.0, with_alpha(p.outline_variant, 0.4)),
        fg_stroke: Stroke::new(1.0, p.on_surface),
        corner_radius: radius,
        expansion: 0.0,
    };
    v.widgets.inactive = egui::style::WidgetVisuals {
        bg_fill: p.surface_container_highest,
        weak_bg_fill: p.surface_container_high,
        bg_stroke: Stroke::NONE,
        fg_stroke: Stroke::new(1.0, p.on_surface),
        corner_radius: radius,
        expansion: 0.0,
    };
    v.widgets.hovered = egui::style::WidgetVisuals {
        bg_fill: p.primary,
        weak_bg_fill: widgets::blend(p.surface_container_high, p.primary, 0.16),
        bg_stroke: Stroke::new(1.0, with_alpha(p.primary, 0.55)),
        fg_stroke: Stroke::new(1.0, p.on_primary),
        corner_radius: radius,
        expansion: 0.0,
    };
    v.widgets.active = egui::style::WidgetVisuals {
        bg_fill: widgets::blend(p.primary, Color32::WHITE, 0.18),
        weak_bg_fill: p.primary_container,
        bg_stroke: Stroke::new(1.0, p.primary),
        fg_stroke: Stroke::new(1.0, p.on_primary),
        corner_radius: radius,
        expansion: 0.0,
    };
    v.widgets.open = egui::style::WidgetVisuals {
        bg_fill: p.surface_container_high,
        weak_bg_fill: p.surface_container_high,
        bg_stroke: Stroke::new(1.0, with_alpha(p.outline, 0.5)),
        fg_stroke: Stroke::new(1.0, p.on_surface),
        corner_radius: radius,
        expansion: 0.0,
    };

    ctx.set_visuals_of(egui::Theme::Dark, v.clone());
    ctx.set_visuals_of(egui::Theme::Light, v);

    ctx.all_styles_mut(|s| {
        s.text_styles.insert(
            TextStyle::Body,
            FontId::new(13.5, FontFamily::Proportional),
        );
        s.text_styles.insert(
            TextStyle::Button,
            FontId::new(13.5, FontFamily::Proportional),
        );
        s.text_styles.insert(
            TextStyle::Small,
            FontId::new(11.5, FontFamily::Proportional),
        );
        s.text_styles.insert(
            TextStyle::Heading,
            FontId::new(22.0, FontFamily::Proportional),
        );
        s.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(12.0, FontFamily::Monospace),
        );
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.slider_width = 240.0;
        s.spacing.slider_rail_height = 5.0;
        s.spacing.interact_size = egui::vec2(40.0, 32.0);
        s.spacing.combo_width = 170.0;
        s.spacing.menu_margin = Margin::same(8);
        s.spacing.scroll = egui::style::ScrollStyle::floating();
    });
}

// ---------------------------------------------------------------------------
// Toasts, miniaturas, screenshot
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Info,
    Error,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub kind: ToastKind,
    pub text: String,
    pub at: Instant,
}

impl Toast {
    pub fn ttl(&self) -> Duration {
        match self.kind {
            ToastKind::Error => Duration::from_secs(6),
            _ => Duration::from_millis(3200),
        }
    }
}

pub enum ThumbState {
    Ready(egui::TextureHandle),
    Failed(String),
}

pub struct ScreenshotJob {
    pub path: PathBuf,
    pub at: Instant,
    pub delay: Duration,
    pub requested: bool,
}

pub struct ScanHandle {
    pub rx: Receiver<Vec<WallpaperEntry>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureTarget {
    Edit,
    New,
}

#[derive(Clone, Copy, Debug)]
pub struct CaptureState {
    pub target: CaptureTarget,
    pub super_down: bool,
}

pub struct OnlineState {
    pub source: OnlineSource,
    pub query: String,
    pub sort: OnlineSort,
    pub resolution_idx: usize,
    pub page: u32,
    pub last_page: u32,
    pub total: u32,
    pub items: Vec<OnlineItem>,
    pub loading: bool,
    pub loaded_once: bool,
    pub error: Option<String>,
    pub req_id: u64,
    /// key do item -> true se deve aplicar o wallpaper após baixar.
    pub downloading: HashMap<String, bool>,
}

impl Default for OnlineState {
    fn default() -> Self {
        Self {
            source: OnlineSource::Wallhaven,
            query: String::new(),
            sort: OnlineSort::Relevance,
            resolution_idx: 1, // Full HD
            page: 1,
            last_page: 1,
            total: 0,
            items: Vec::new(),
            loading: false,
            loaded_once: false,
            error: None,
            req_id: 0,
            downloading: HashMap::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

const DEBOUNCE_SAVE: Duration = Duration::from_millis(450);
const DEBOUNCE_RELOAD_SHELL: Duration = Duration::from_millis(260);
const DEBOUNCE_RELOAD_HYPR: Duration = Duration::from_millis(320);
const POLL_INTERVAL: Duration = Duration::from_millis(900);

pub struct App {
    pub paths: Paths,
    pub mode: AppMode,
    pub page: Page,
    pub palette: Palette,
    pub state: ThemeState,
    style_dirty: bool,

    pub backend: Backend,
    pub thumb_pool: ThumbPool,

    // --- shell (Config.js) ---
    pub shell: HashMap<String, Scalar>,
    /// Valores de Config.js como estavam ao carregar: só chaves diferentes são gravadas.
    shell_base: HashMap<String, Scalar>,
    shell_rec: Option<SystemTime>,
    shell_dirty: bool,
    shell_edit_at: Instant,
    pub auto_reload_shell: bool,
    shell_apply_at: Option<Instant>,
    shell_manual_pending: bool,
    pub shell_reloading: bool,
    pub shell_saved_at: Option<Instant>,

    // --- hyprland (theme.lua + general.lua) ---
    pub theme_lua: ThemeLuaValues,
    pub general_lua: GeneralLuaValues,
    theme_lua_rec: Option<SystemTime>,
    general_lua_rec: Option<SystemTime>,
    hypr_dirty: bool,
    hypr_edit_at: Instant,
    pub auto_reload_hypr: bool,
    hypr_apply_at: Option<Instant>,
    hypr_manual_pending: bool,
    hypr_success_msg: Option<String>,
    pub hypr_reloading: bool,
    pub hypr_saved_at: Option<Instant>,

    // --- energia (hypridle.conf) ---
    pub idle: HyprIdleValues,
    idle_rec: Option<SystemTime>,
    idle_dirty: bool,
    idle_edit_at: Instant,
    pub auto_reload_idle: bool,
    idle_apply_at: Option<Instant>,
    idle_manual_pending: bool,
    idle_success_msg: Option<String>,
    pub idle_reloading: bool,
    pub idle_saved_at: Option<Instant>,

    // --- monitores (monitors.lua + hyprctl) ---
    pub monitors: Vec<backend::LiveMonitor>,
    pub monitors_error: Option<String>,
    pub monitor_rules: Vec<config::MonitorRule>,
    monitors_lua_rec: Option<SystemTime>,
    last_monitor_poll: Instant,

    // --- atalhos (binds.lua + programs.lua) ---
    pub programs: HashMap<String, String>,
    pub binds: Vec<BindEntry>,
    binds_rec: Option<SystemTime>,
    programs_rec: Option<SystemTime>,
    pub editing_bind: Option<usize>,
    pub edit_combo: String,
    pub edit_error: Option<String>,
    pub adding_bind: bool,
    pub new_combo: String,
    pub new_command: String,
    pub new_error: Option<String>,
    pub capturing: Option<CaptureState>,
    pub bind_filter: String,
    pub confirm_remove: Option<usize>,

    // --- tema (theme.env / Theme.js) ---
    state_rec: Option<SystemTime>,
    theme_js_rec: Option<SystemTime>,

    // --- temas individuais dos apps (app-themes.json) ---
    pub app_themes: AppThemeCatalog,
    pub app_theme_state: BTreeMap<String, String>,
    app_themes_rec: Option<SystemTime>,
    app_theme_state_rec: Option<SystemTime>,
    pub app_theme_busy: Option<String>,
    pub app_theme_bulk: String,

    // --- serviços / versões ---
    pub services: ServiceStatus,
    pub versions: Versions,
    last_poll: Instant,

    // --- wallpapers ---
    pub folders: Vec<PathBuf>,
    pub folders_open: bool,
    pub new_folder: String,
    pub wallpapers: Vec<WallpaperEntry>,
    scan: Option<ScanHandle>,
    pub scanning: bool,
    pub search: String,
    pub thumbs: HashMap<PathBuf, ThumbState>,
    thumb_req: HashSet<PathBuf>,

    // --- wallpapers online ---
    pub wallpaper_tab: usize,
    pub online: OnlineState,
    pub online_pool: OnlinePool,
    pub online_thumbs: HashMap<String, ThumbState>,
    online_thumb_req: HashSet<String>,

    // --- aplicação de tema ---
    pub applying: Option<PathBuf>,
    pending_msg: Option<String>,

    // --- feedback ---
    pub toast: Option<Toast>,
    screenshot: Option<ScreenshotJob>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, cli: Cli) -> Self {
        install_fonts(&cc.egui_ctx);
        let paths = Paths::new();
        let state = ThemeState::load(&paths.state_file, &paths.current_link);
        let palette = Palette::load(&paths.theme_js);

        let theme_lua = parse_theme_lua(&read_opt(&paths.theme_lua).unwrap_or_default());
        let general_lua = parse_general_lua(&read_opt(&paths.general_lua).unwrap_or_default());
        let idle = parse_hypridle(&read_opt(&paths.hypridle_conf).unwrap_or_default());
        let monitor_rules =
            config::parse_monitors_lua(&read_opt(&paths.monitors_lua).unwrap_or_default());
        let (monitors, monitors_error) = match backend::scan_monitors() {
            Ok(list) => (list, None),
            Err(e) => (Vec::new(), Some(e)),
        };
        let shell = parse_config_js(&read_opt(&paths.config_js).unwrap_or_default());
        let shell_base = shell.clone();
        let folders = load_wallpaper_folders(&paths.folders_file, &paths.home);
        let programs = parse_programs_lua(&read_opt(&paths.programs_lua).unwrap_or_default());
        let binds = parse_binds_lua(&read_opt(&paths.binds_lua).unwrap_or_default(), &programs);
        let online_pool = OnlinePool::new(paths.online_thumbs_dir.clone());
        let app_themes = app_themes::load_catalog(&paths.app_themes_file);
        let app_theme_state = app_themes::sanitize_state(
            &app_themes,
            app_themes::load_state(&paths.app_themes_state),
        );
        let online_requested = cli.online || cli.search.is_some();
        let online_source = cli
            .source
            .as_deref()
            .and_then(|id| OnlineSource::ALL.into_iter().find(|s| s.id() == id))
            .unwrap_or(OnlineSource::Wallhaven);

        let now = Instant::now();
        let mut app = Self {
            state_rec: mtime(&paths.state_file),
            theme_js_rec: mtime(&paths.theme_js),
            app_themes,
            app_theme_state,
            app_themes_rec: mtime(&paths.app_themes_file),
            app_theme_state_rec: mtime(&paths.app_themes_state),
            app_theme_busy: None,
            app_theme_bulk: app_themes::MATERIAL.to_string(),
            shell_rec: mtime(&paths.config_js),
            theme_lua_rec: mtime(&paths.theme_lua),
            general_lua_rec: mtime(&paths.general_lua),
            idle_rec: mtime(&paths.hypridle_conf),
            backend: Backend::new(&paths),
            thumb_pool: ThumbPool::new(2),
            shell,
            shell_base,
            shell_dirty: false,
            shell_edit_at: now,
            auto_reload_shell: true,
            shell_apply_at: None,
            shell_manual_pending: false,
            shell_reloading: false,
            shell_saved_at: None,
            theme_lua,
            general_lua,
            hypr_dirty: false,
            hypr_edit_at: now,
            auto_reload_hypr: true,
            hypr_apply_at: None,
            hypr_manual_pending: false,
            hypr_success_msg: None,
            hypr_reloading: false,
            hypr_saved_at: None,
            idle,
            idle_dirty: false,
            idle_edit_at: now,
            auto_reload_idle: true,
            idle_apply_at: None,
            idle_manual_pending: false,
            idle_success_msg: None,
            idle_reloading: false,
            idle_saved_at: None,
            monitors,
            monitors_error,
            monitor_rules,
            monitors_lua_rec: mtime(&paths.monitors_lua),
            last_monitor_poll: now,
            programs_rec: mtime(&paths.programs_lua),
            binds_rec: mtime(&paths.binds_lua),
            programs,
            binds,
            editing_bind: None,
            edit_combo: String::new(),
            edit_error: None,
            adding_bind: false,
            new_combo: String::new(),
            new_command: String::new(),
            new_error: None,
            capturing: None,
            bind_filter: String::new(),
            confirm_remove: None,
            services: backend::scan_services(),
            versions: backend::gather_versions(),
            last_poll: now,
            folders,
            folders_open: cli.folders_open,
            new_folder: String::new(),
            wallpapers: Vec::new(),
            scan: None,
            scanning: false,
            search: String::new(),
            thumbs: HashMap::new(),
            thumb_req: HashSet::new(),
            wallpaper_tab: if online_requested { 1 } else { 0 },
            online: OnlineState {
                query: cli.search.clone().unwrap_or_default(),
                source: online_source,
                ..OnlineState::default()
            },
            online_pool,
            online_thumbs: HashMap::new(),
            online_thumb_req: HashSet::new(),
            applying: None,
            pending_msg: None,
            toast: None,
            screenshot: cli.screenshot.map(|path| ScreenshotJob {
                path,
                at: now,
                delay: Duration::from_millis(cli.screenshot_delay_ms),
                requested: false,
            }),
            page: cli.page.unwrap_or(match cli.mode {
                AppMode::Wallpaper => Page::Wallpaper,
                AppMode::Settings => {
                    if online_requested {
                        Page::Wallpaper
                    } else {
                        Page::Home
                    }
                }
            }),
            mode: cli.mode,
            palette,
            state,
            style_dirty: true,
            paths,
        };
        let wp = app.state.wallpaper.clone();
        app.ensure_thumb(&wp);
        app.rescan();
        if online_requested {
            app.online_search(1);
        }
        app
    }

    // -----------------------------------------------------------------------
    // Feedback
    // -----------------------------------------------------------------------

    pub fn success(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            kind: ToastKind::Success,
            text: text.into(),
            at: Instant::now(),
        });
    }

    pub fn info(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            kind: ToastKind::Info,
            text: text.into(),
            at: Instant::now(),
        });
    }

    pub fn error(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            kind: ToastKind::Error,
            text: text.into(),
            at: Instant::now(),
        });
    }

    // -----------------------------------------------------------------------
    // Shell (Config.js)
    // -----------------------------------------------------------------------

    pub fn shell_num(&self, key: &str, default: f64) -> f64 {
        self.shell
            .get(key)
            .and_then(|s| s.as_f64())
            .unwrap_or(default)
    }

    pub fn shell_bool(&self, key: &str, default: bool) -> bool {
        self.shell
            .get(key)
            .and_then(|s| s.as_bool())
            .unwrap_or(default)
    }

    pub fn shell_str(&self, key: &str, default: &str) -> String {
        match self.shell.get(key) {
            Some(Scalar::Str(s)) => s.clone(),
            _ => default.to_string(),
        }
    }

    fn mark_shell_edit(&mut self) {
        self.shell_dirty = true;
        self.shell_edit_at = Instant::now();
        self.shell_apply_at = None;
        self.shell_saved_at = None;
    }

    pub fn set_shell_num(&mut self, key: &str, value: f64) {
        self.shell.insert(key.to_string(), Scalar::Num(value));
        self.mark_shell_edit();
    }

    pub fn set_shell_bool(&mut self, key: &str, value: bool) {
        self.shell.insert(key.to_string(), Scalar::Bool(value));
        self.mark_shell_edit();
    }

    pub fn set_shell_str(&mut self, key: &str, value: String) {
        self.shell.insert(key.to_string(), Scalar::Str(value));
        self.mark_shell_edit();
    }

    fn commit_shell(&mut self) -> bool {
        let Some(text) = read_opt(&self.paths.config_js) else {
            self.shell_dirty = false;
            self.error("Config.js não encontrado — nada foi salvo");
            return false;
        };
        let existing = parse_config_js(&text);
        let mut out = text;
        let keys: Vec<String> = self.shell.keys().cloned().collect();
        for key in keys {
            if self.shell.get(&key) == self.shell_base.get(&key) {
                // Chave não editada nesta sessão: preserva o valor atual do arquivo
                // (pode ter sido alterado externamente durante o debounce).
                continue;
            }
            if !existing.contains_key(&key) {
                continue;
            }
            let Some(value) = self.shell.get(&key) else {
                continue;
            };
            match set_config_var(&out, &key, value) {
                Ok(new_text) => out = new_text,
                Err(e) => {
                    self.shell_dirty = false;
                    self.error(format!("Erro ao salvar Config.js: {}", e));
                    return false;
                }
            }
        }
        match atomic_write(&self.paths.config_js, &out) {
            Ok(()) => {
                self.shell = parse_config_js(&out);
                self.shell_base = self.shell.clone();
                self.shell_rec = mtime(&self.paths.config_js);
                self.shell_dirty = false;
                self.shell_saved_at = Some(Instant::now());
                if self.auto_reload_shell {
                    self.shell_apply_at = Some(Instant::now());
                }
                true
            }
            Err(e) => {
                self.shell_dirty = false;
                self.error(format!("Falha ao escrever Config.js: {}", e));
                false
            }
        }
    }

    pub fn send_shell_reload(&mut self, manual: bool) {
        self.backend.send(BackendCommand::ReloadShell);
        self.shell_reloading = true;
        self.shell_manual_pending |= manual;
    }

    pub fn shell_apply_now(&mut self) {
        if self.shell_dirty && !self.commit_shell() {
            self.shell_apply_at = None;
            return;
        }
        self.shell_apply_at = None;
        self.send_shell_reload(true);
    }

    pub fn shell_dirty(&self) -> bool {
        self.shell_dirty
    }

    pub fn shell_waiting_reload(&self) -> bool {
        self.shell_apply_at.is_some()
    }

    pub fn shell_saved_flash(&self) -> bool {
        self.shell_saved_at
            .map(|t| t.elapsed() < Duration::from_millis(2600))
            .unwrap_or(false)
    }

    // -----------------------------------------------------------------------
    // Hyprland (theme.lua + general.lua)
    // -----------------------------------------------------------------------

    fn mark_hypr_edit(&mut self) {
        self.hypr_dirty = true;
        self.hypr_edit_at = Instant::now();
        self.hypr_apply_at = None;
        self.hypr_saved_at = None;
    }

    pub fn set_perf(&mut self, perf: &str) {
        if self.theme_lua.perf != perf {
            self.theme_lua.perf = perf.to_string();
            self.mark_hypr_edit();
        }
    }

    pub fn set_gaps_in(&mut self, v: i64) {
        if self.theme_lua.gaps_in != v {
            self.theme_lua.gaps_in = v;
            self.mark_hypr_edit();
        }
    }

    pub fn set_gaps_out(&mut self, v: i64) {
        if self.theme_lua.gaps_out != v {
            self.theme_lua.gaps_out = v;
            self.mark_hypr_edit();
        }
    }

    pub fn set_border_size(&mut self, v: i64) {
        if self.theme_lua.border_size != v {
            self.theme_lua.border_size = v;
            self.mark_hypr_edit();
        }
    }

    pub fn set_rounding(&mut self, v: i64) {
        if self.theme_lua.rounding != v {
            self.theme_lua.rounding = v;
            self.mark_hypr_edit();
        }
    }

    pub fn set_rounding_power(&mut self, v: f64) {
        if (self.theme_lua.rounding_power - v).abs() > 1e-9 {
            self.theme_lua.rounding_power = v;
            self.mark_hypr_edit();
        }
    }

    pub fn set_kb_layout(&mut self, v: String) {
        if self.general_lua.kb_layout != v {
            self.general_lua.kb_layout = v;
            self.mark_hypr_edit();
        }
    }

    pub fn set_kb_variant(&mut self, v: String) {
        if self.general_lua.kb_variant != v {
            self.general_lua.kb_variant = v;
            self.mark_hypr_edit();
        }
    }

    pub fn set_kb_options(&mut self, v: String) {
        if self.general_lua.kb_options != v {
            self.general_lua.kb_options = v;
            self.mark_hypr_edit();
        }
    }

    pub fn set_sensitivity(&mut self, v: f64) {
        if (self.general_lua.sensitivity - v).abs() > 1e-9 {
            self.general_lua.sensitivity = v;
            self.mark_hypr_edit();
        }
    }

    fn reload_hypr_from_disk(&mut self) {
        self.theme_lua = parse_theme_lua(&read_opt(&self.paths.theme_lua).unwrap_or_default());
        self.general_lua = parse_general_lua(&read_opt(&self.paths.general_lua).unwrap_or_default());
        self.theme_lua_rec = mtime(&self.paths.theme_lua);
        self.general_lua_rec = mtime(&self.paths.general_lua);
    }

    fn commit_hypr(&mut self) -> bool {
        let Some(theme_text) = read_opt(&self.paths.theme_lua) else {
            self.hypr_dirty = false;
            self.error("theme.lua não encontrado — nada foi salvo");
            return false;
        };
        let Some(general_text) = read_opt(&self.paths.general_lua) else {
            self.hypr_dirty = false;
            self.error("general.lua não encontrado — nada foi salvo");
            return false;
        };
        let new_theme = match set_theme_lua(&theme_text, &self.theme_lua) {
            Ok(t) => t,
            Err(e) => {
                self.hypr_dirty = false;
                self.reload_hypr_from_disk();
                self.error(format!("Erro em theme.lua: {}", e));
                return false;
            }
        };
        let new_general = match set_general_lua(&general_text, &self.general_lua) {
            Ok(t) => t,
            Err(e) => {
                self.hypr_dirty = false;
                self.reload_hypr_from_disk();
                self.error(format!("Erro em general.lua: {}", e));
                return false;
            }
        };
        if let Err(e) = atomic_write(&self.paths.theme_lua, &new_theme) {
            self.hypr_dirty = false;
            self.reload_hypr_from_disk();
            self.error(format!("Falha ao escrever theme.lua: {}", e));
            return false;
        }
        if let Err(e) = atomic_write(&self.paths.general_lua, &new_general) {
            self.hypr_dirty = false;
            self.reload_hypr_from_disk();
            self.error(format!("Falha ao escrever general.lua: {}", e));
            return false;
        }
        self.theme_lua = parse_theme_lua(&new_theme);
        self.general_lua = parse_general_lua(&new_general);
        self.theme_lua_rec = mtime(&self.paths.theme_lua);
        self.general_lua_rec = mtime(&self.paths.general_lua);
        self.hypr_dirty = false;
        self.hypr_saved_at = Some(Instant::now());
        if self.auto_reload_hypr {
            self.hypr_apply_at = Some(Instant::now());
        }
        true
    }

    pub fn send_hypr_reload(&mut self, manual: bool) {
        self.backend.send(BackendCommand::ReloadHypr);
        self.hypr_reloading = true;
        self.hypr_manual_pending |= manual;
    }

    pub fn hypr_apply_now(&mut self) {
        if self.hypr_dirty && !self.commit_hypr() {
            self.hypr_apply_at = None;
            return;
        }
        self.hypr_apply_at = None;
        self.hypr_success_msg = None;
        self.send_hypr_reload(true);
    }

    pub fn hypr_dirty(&self) -> bool {
        self.hypr_dirty
    }

    pub fn hypr_waiting_reload(&self) -> bool {
        self.hypr_apply_at.is_some()
    }

    pub fn hypr_saved_flash(&self) -> bool {
        self.hypr_saved_at
            .map(|t| t.elapsed() < Duration::from_millis(2600))
            .unwrap_or(false)
    }

    // -----------------------------------------------------------------------
    // Energia (hypridle.conf)
    // -----------------------------------------------------------------------

    fn reload_idle_from_disk(&mut self) {
        self.idle = parse_hypridle(&read_opt(&self.paths.hypridle_conf).unwrap_or_default());
        self.idle_rec = mtime(&self.paths.hypridle_conf);
    }

    /// Aplica uma alteração nos valores de idle e agenda salvar/recarregar.
    pub fn update_idle(&mut self, edit: impl FnOnce(&mut HyprIdleValues)) {
        let mut next = self.idle.clone();
        edit(&mut next);
        if next != self.idle {
            self.idle = next;
            self.idle_dirty = true;
            self.idle_edit_at = Instant::now();
            self.idle_apply_at = None;
            self.idle_saved_at = None;
        }
    }

    fn commit_idle(&mut self) -> bool {
        let current = read_opt(&self.paths.hypridle_conf).unwrap_or_default();
        let new_text = match set_hypridle(&current, &self.idle) {
            Ok(t) => t,
            Err(e) => {
                // Mantém os valores editados em memória para o usuário corrigir.
                self.idle_dirty = false;
                self.error(format!("Energia: {}", e));
                return false;
            }
        };
        if let Err(e) = atomic_write(&self.paths.hypridle_conf, &new_text) {
            self.idle_dirty = false;
            self.reload_idle_from_disk();
            self.error(format!("Falha ao salvar hypridle.conf: {}", e));
            return false;
        }
        self.idle = parse_hypridle(&new_text);
        self.idle_rec = mtime(&self.paths.hypridle_conf);
        self.idle_dirty = false;
        self.idle_saved_at = Some(Instant::now());
        if self.auto_reload_idle {
            self.idle_apply_at = Some(Instant::now());
        }
        true
    }

    pub fn send_idle_reload(&mut self, manual: bool) {
        self.backend.send(BackendCommand::ReloadIdle);
        self.idle_reloading = true;
        self.idle_manual_pending |= manual;
    }

    pub fn idle_apply_now(&mut self) {
        if self.idle_dirty && !self.commit_idle() {
            self.idle_apply_at = None;
            return;
        }
        self.idle_apply_at = None;
        self.idle_success_msg = None;
        self.send_idle_reload(true);
    }

    pub fn idle_dirty(&self) -> bool {
        self.idle_dirty
    }

    pub fn idle_waiting_reload(&self) -> bool {
        self.idle_apply_at.is_some()
    }

    pub fn idle_saved_flash(&self) -> bool {
        self.idle_saved_at
            .map(|t| t.elapsed() < Duration::from_millis(2600))
            .unwrap_or(false)
    }

    // -----------------------------------------------------------------------
    // Monitores (monitors.lua + hyprctl)
    // -----------------------------------------------------------------------

    fn reload_monitor_rules_from_disk(&mut self) {
        self.monitor_rules =
            config::parse_monitors_lua(&read_opt(&self.paths.monitors_lua).unwrap_or_default());
        self.monitors_lua_rec = mtime(&self.paths.monitors_lua);
    }

    /// Consulta `hyprctl monitors -j` e relê `monitors.lua`.
    pub fn refresh_monitors(&mut self) {
        self.last_monitor_poll = Instant::now();
        match backend::scan_monitors() {
            Ok(list) => {
                self.monitors = list;
                self.monitors_error = None;
            }
            Err(e) => {
                self.monitors.clear();
                self.monitors_error = Some(e);
            }
        }
        self.reload_monitor_rules_from_disk();
    }

    /// Modo configurado em `monitors.lua` para o monitor (regra específica ou fallback).
    pub fn monitor_mode_for(&self, monitor: &str) -> String {
        config::monitor_rule_mode(&self.monitor_rules, monitor)
            .unwrap_or("preferred")
            .to_string()
    }

    /// Altera a resolução/taxa do monitor em `monitors.lua` e recarrega o Hyprland.
    pub fn set_monitor_mode(&mut self, monitor: &str, mode: &str) -> Result<(), String> {
        let text = read_opt(&self.paths.monitors_lua)
            .ok_or_else(|| "monitors.lua não encontrado".to_string())?;
        let use_generic = self.monitors.len() == 1 && self.monitors_error.is_none();
        let new_text = config::set_monitor_mode(&text, monitor, mode, use_generic)?;
        validate_lua_syntax(&new_text).map_err(|e| format!("sintaxe Lua inválida: {}", e))?;
        atomic_write(&self.paths.monitors_lua, &new_text)
            .map_err(|e| format!("falha ao escrever monitors.lua: {}", e))?;
        self.monitor_rules = config::parse_monitors_lua(&new_text);
        self.monitors_lua_rec = mtime(&self.paths.monitors_lua);
        self.hypr_saved_at = Some(Instant::now());
        self.hypr_success_msg = Some(format!("Resolução de {} aplicada", monitor));
        self.send_hypr_reload(true);
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Atalhos (binds.lua + programs.lua)
    // -----------------------------------------------------------------------

    fn reload_binds_from_disk(&mut self) {
        self.programs =
            parse_programs_lua(&read_opt(&self.paths.programs_lua).unwrap_or_default());
        self.binds = parse_binds_lua(
            &read_opt(&self.paths.binds_lua).unwrap_or_default(),
            &self.programs,
        );
        self.binds_rec = mtime(&self.paths.binds_lua);
        self.programs_rec = mtime(&self.paths.programs_lua);
    }

    fn combo_in_use(&self, norm: &str, ignore_line: Option<usize>) -> Option<String> {
        let canon = normalize_combo(norm).unwrap_or_else(|_| norm.to_string());
        self.binds
            .iter()
            .find(|b| {
                if Some(b.line) == ignore_line {
                    return false;
                }
                let existing = normalize_combo(&b.combo).unwrap_or_else(|_| b.combo.clone());
                existing.eq_ignore_ascii_case(&canon)
            })
            .map(|b| format!("{} ({})", b.combo, b.label))
    }

    fn apply_binds_text(&mut self, new_text: &str, ok_msg: String) -> Result<(), String> {
        validate_lua_syntax(new_text).map_err(|e| format!("sintaxe Lua inválida: {}", e))?;
        atomic_write(&self.paths.binds_lua, new_text)
            .map_err(|e| format!("falha ao escrever binds.lua: {}", e))?;
        self.reload_binds_from_disk();
        self.hypr_saved_at = Some(Instant::now());
        if self.auto_reload_hypr {
            self.hypr_apply_at = Some(Instant::now());
        }
        self.success(ok_msg);
        Ok(())
    }

    pub fn modify_bind_combo(&mut self, line: usize, combo: &str) -> Result<(), String> {
        let norm = normalize_combo(combo)?;
        if let Some(used) = self.combo_in_use(&norm, Some(line)) {
            return Err(format!("essa combinação já é usada por {}", used));
        }
        let text = read_opt(&self.paths.binds_lua)
            .ok_or_else(|| "binds.lua não encontrado".to_string())?;
        let new_text = config::set_bind_key(&text, line, &norm)?;
        self.apply_binds_text(&new_text, format!("Atalho atualizado: {}", norm))
    }

    pub fn create_bind(&mut self, combo: &str, command: &str) -> Result<(), String> {
        let norm = normalize_combo(combo)?;
        if let Some(used) = self.combo_in_use(&norm, None) {
            return Err(format!("essa combinação já é usada por {}", used));
        }
        let text = read_opt(&self.paths.binds_lua)
            .ok_or_else(|| "binds.lua não encontrado".to_string())?;
        let new_text = config::add_bind(&text, &norm, command)?;
        self.apply_binds_text(&new_text, format!("Atalho adicionado: {}", norm))
    }

    pub fn delete_bind(&mut self, line: usize) -> Result<(), String> {
        let text = read_opt(&self.paths.binds_lua)
            .ok_or_else(|| "binds.lua não encontrado".to_string())?;
        let new_text = config::remove_bind(&text, line)?;
        self.apply_binds_text(&new_text, "Atalho removido".to_string())
    }

    // -----------------------------------------------------------------------
    // Tema (wallpaper / modo / esquema)
    // -----------------------------------------------------------------------

    pub fn request_theme_apply(&mut self, msg: Option<String>) {
        let target = self.state.clone();
        self.applying = Some(target.wallpaper.clone());
        self.pending_msg = msg;
        self.backend.send(BackendCommand::ApplyTheme {
            wallpaper: target.wallpaper.clone(),
            mode: target.mode,
            scheme: target.scheme.clone(),
        });
    }

    pub fn apply_wallpaper(&mut self, path: &Path) {
        let real = backend::canonical_path(path);
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| real.display().to_string());
        if !real.is_file() {
            self.error(format!("Wallpaper não encontrado: {}", name));
            return;
        }
        // Valida o cabeçalho da imagem antes de mexer no tema: arquivos
        // corrompidos são rejeitados sem alterar o estado atual.
        if let Err(e) = image::image_dimensions(&real) {
            self.error(format!("Imagem inválida ({}): {}", name, e));
            return;
        }
        self.state.wallpaper = real;
        self.request_theme_apply(Some(format!("Wallpaper aplicado: {}", name)));
    }

    pub fn set_mode(&mut self, mode: Mode) {
        if self.state.mode == mode {
            return;
        }
        self.state.mode = mode;
        let msg = match mode {
            Mode::Dark => "Modo escuro aplicado",
            Mode::Light => "Modo claro aplicado",
        };
        self.request_theme_apply(Some(msg.to_string()));
    }

    pub fn toggle_mode(&mut self) {
        let next = match self.state.mode {
            Mode::Dark => Mode::Light,
            Mode::Light => Mode::Dark,
        };
        self.set_mode(next);
    }

    pub fn set_scheme(&mut self, scheme: &str) {
        if self.state.scheme == scheme {
            return;
        }
        self.state.scheme = scheme.to_string();
        self.request_theme_apply(Some(format!("Esquema aplicado: {}", scheme_name(scheme))));
    }

    pub fn apply_scheme_from_index(&mut self, idx: usize) {
        if let Some(info) = crate::theme::SCHEMES.get(idx) {
            self.set_scheme(info.id);
        }
    }

    // -----------------------------------------------------------------------
    // Temas individuais dos aplicativos (Waybar, wofi, kitty, ...)
    // -----------------------------------------------------------------------

    pub fn reload_app_theme_state(&mut self) {
        let state = app_themes::load_state(&self.paths.app_themes_state);
        self.app_theme_state = app_themes::sanitize_state(&self.app_themes, state);
        self.app_theme_state_rec = mtime(&self.paths.app_themes_state);
    }

    pub fn set_app_theme(&mut self, app_id: &str, theme_id: &str) {
        if self.app_theme_busy.is_some() {
            return;
        }
        let current = self
            .app_theme_state
            .get(app_id)
            .map(String::as_str)
            .unwrap_or(app_themes::MATERIAL);
        if current == theme_id {
            return;
        }
        self.app_theme_busy = Some(app_id.to_string());
        self.backend.send(BackendCommand::ApplyAppTheme {
            app: app_id.to_string(),
            theme: theme_id.to_string(),
        });
    }

    pub fn set_all_app_themes(&mut self, theme_id: &str) {
        if self.app_theme_busy.is_some() {
            return;
        }
        self.app_theme_busy = Some("*".to_string());
        self.backend.send(BackendCommand::ApplyAllAppThemes {
            theme: theme_id.to_string(),
        });
    }

    // -----------------------------------------------------------------------
    // Wallpapers
    // -----------------------------------------------------------------------

    pub fn ensure_thumb(&mut self, path: &Path) {
        if path.as_os_str().is_empty() {
            return;
        }
        if self.thumbs.contains_key(path) || self.thumb_req.contains(path) {
            return;
        }
        let cache = backend::thumb_cache_file(&self.paths.thumbs_dir, path);
        self.thumb_pool.request(path.to_path_buf(), cache);
        self.thumb_req.insert(path.to_path_buf());
    }

    pub fn thumb(&self, path: &Path) -> Option<&egui::TextureHandle> {
        match self.thumbs.get(path) {
            Some(ThumbState::Ready(tex)) => Some(tex),
            _ => None,
        }
    }

    pub fn thumb_failed(&self, path: &Path) -> bool {
        matches!(self.thumbs.get(path), Some(ThumbState::Failed(_)))
    }

    pub fn rescan(&mut self) {
        let (tx, rx) = mpsc::channel();
        let folders = self.folders.clone();
        let _ = std::thread::Builder::new()
            .name("rice-scan".to_string())
            .spawn(move || {
                let list = backend::scan_wallpapers(&folders);
                let _ = tx.send(list);
            });
        self.scan = Some(ScanHandle { rx });
        self.scanning = true;
    }

    pub fn active_wallpaper(&self) -> PathBuf {
        self.applying
            .clone()
            .unwrap_or_else(|| self.state.wallpaper.clone())
    }

    pub fn is_wallpaper_active(&self, entry: &WallpaperEntry) -> bool {
        entry.canonical == self.state.wallpaper
    }

    pub fn is_wallpaper_applying(&self, entry: &WallpaperEntry) -> bool {
        self.applying.as_deref() == Some(entry.canonical.as_path())
    }

    pub fn filtered_wallpapers(&self) -> Vec<&WallpaperEntry> {
        let q = self.search.trim().to_lowercase();
        self.wallpapers
            .iter()
            .filter(|w| {
                if q.is_empty() {
                    return true;
                }
                if w.name.to_lowercase().contains(&q) {
                    return true;
                }
                w.path.to_string_lossy().to_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn add_folder(&mut self, input: &str) {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            self.error("Informe o caminho de uma pasta");
            return;
        }
        let path = config::expand_tilde(trimmed, &self.paths.home);
        if !path.is_dir() {
            self.error(format!("Pasta não encontrada: {}", path.display()));
            return;
        }
        let canonical = backend::canonical_path(&path);
        if self.folders.iter().any(|f| backend::canonical_path(f) == canonical) {
            self.info("Essa pasta já está na lista");
            return;
        }
        self.folders.push(canonical.clone());
        if let Err(e) = save_wallpaper_folders(&self.paths.folders_file, &self.folders) {
            self.error(format!("Falha ao salvar pastas: {}", e));
        } else {
            self.success(format!("Pasta adicionada: {}", config::shorten_home(&canonical, &self.paths.home)));
        }
        self.new_folder.clear();
        self.rescan();
    }

    pub fn remove_folder(&mut self, index: usize) {
        if index < self.folders.len() {
            let removed = self.folders.remove(index);
            if let Err(e) = save_wallpaper_folders(&self.paths.folders_file, &self.folders) {
                self.error(format!("Falha ao salvar pastas: {}", e));
            } else {
                self.success(format!("Pasta removida: {}", config::shorten_home(&removed, &self.paths.home)));
            }
            self.rescan();
        }
    }

    pub fn clear_thumb_cache(&mut self) {
        self.thumbs.clear();
        self.thumb_req.clear();
        if self.paths.thumbs_dir.exists() {
            if let Err(e) = std::fs::remove_dir_all(&self.paths.thumbs_dir) {
                self.error(format!("Falha ao limpar cache: {}", e));
                return;
            }
        }
        self.success("Cache de miniaturas limpo — gerando novamente");
        self.ensure_thumb(&self.state.wallpaper.clone());
        self.rescan();
    }

    pub fn open_path(&self, path: PathBuf, dir: bool) {
        self.backend.send(BackendCommand::OpenPath { path, dir });
    }

    /// Abre uma segunda janela do gerenciador completo (a partir do app de wallpapers).
    pub fn open_settings(&mut self) {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("rice-settings"));
            }
        }
        candidates.push(self.paths.home.join(".local/bin/rice-settings"));
        candidates.push(PathBuf::from("rice-settings"));
        for candidate in candidates {
            let is_bare = candidate.components().count() == 1;
            if !is_bare && !candidate.is_file() {
                continue;
            }
            match std::process::Command::new(&candidate)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
            {
                Ok(_) => return,
                Err(_) => continue,
            }
        }
        self.error("Não foi possível abrir o Rice Settings (binário não encontrado)");
    }

    pub fn refresh_versions(&mut self) {
        self.services = backend::scan_services();
        self.versions = backend::gather_versions();
        self.info("Versões e serviços atualizados");
    }

    pub fn is_applying(&self) -> bool {
        self.applying.is_some()
    }

    // -----------------------------------------------------------------------
    // Wallpapers online (Wallhaven / Openverse)
    // -----------------------------------------------------------------------

    pub fn download_dir(&self) -> PathBuf {
        self.folders
            .iter()
            .find(|f| f.is_dir())
            .cloned()
            .unwrap_or_else(|| self.paths.home.join("Pictures"))
    }

    pub fn online_search(&mut self, page: u32) {
        let page = page.max(1);
        let idx = self.online.resolution_idx.min(RESOLUTIONS.len() - 1);
        let query = SearchQuery {
            source: self.online.source,
            query: self.online.query.trim().to_string(),
            sort: self.online.sort,
            min_resolution: RESOLUTIONS[idx].1,
            page,
        };
        self.online.req_id += 1;
        self.online.loading = true;
        self.online.error = None;
        self.online.page = page;
        self.online_pool.search(self.online.req_id, query);
    }

    pub fn online_download(&mut self, item: &OnlineItem, apply: bool) {
        let key = item.key();
        if self.online.downloading.contains_key(&key) {
            self.info("Esse wallpaper já está sendo baixado");
            return;
        }
        if item.full_url.is_empty() {
            self.error("Este resultado não tem link de download");
            return;
        }
        let dest_dir = self.download_dir();
        self.online.downloading.insert(key.clone(), apply);
        self.online_pool.download(DownloadJob {
            key,
            title: item.title.clone(),
            author: item.author.clone(),
            source: item.source,
            id: item.id.clone(),
            url: item.full_url.clone(),
            ext: item.ext(),
            dest_dir,
            apply,
        });
        self.info(format!("Baixando: {}", item.title));
    }

    pub fn ensure_online_thumb(&mut self, item: &OnlineItem) {
        let key = item.key();
        if self.online_thumbs.contains_key(&key) || self.online_thumb_req.contains(&key) {
            return;
        }
        let urls = item.thumb_urls();
        if urls.is_empty() {
            return;
        }
        self.online_pool.thumb(key.clone(), urls);
        self.online_thumb_req.insert(key);
    }

    pub fn online_thumb(&self, key: &str) -> Option<&egui::TextureHandle> {
        match self.online_thumbs.get(key) {
            Some(ThumbState::Ready(tex)) => Some(tex),
            _ => None,
        }
    }

    pub fn online_thumb_failed(&self, key: &str) -> bool {
        matches!(self.online_thumbs.get(key), Some(ThumbState::Failed(_)))
    }

    pub fn open_url(&mut self, url: &str) {
        let url = url.trim();
        if url.is_empty() {
            return;
        }
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            self.error("Link inválido: apenas endereços http(s) podem ser abertos");
            return;
        }
        self.backend.send(BackendCommand::OpenPath {
            path: PathBuf::from(url),
            dir: false,
        });
    }

    fn handle_online_event(&mut self, ctx: &egui::Context, ev: OnlineEvent) {
        match ev {
            OnlineEvent::SearchDone { req_id, result } => {
                if req_id != self.online.req_id {
                    return;
                }
                self.online.loading = false;
                self.online.loaded_once = true;
                match result {
                    Ok(page) => {
                        self.online.error = None;
                        self.online.page = page.page.max(1);
                        self.online.last_page = page.last_page.max(1);
                        self.online.total = page.total;
                        self.online.items = page.items;
                        let valid: HashSet<String> =
                            self.online.items.iter().map(|i| i.key()).collect();
                        self.online_thumbs.retain(|k, _| valid.contains(k));
                        self.online_thumb_req.retain(|k| valid.contains(k));
                    }
                    Err(msg) => {
                        self.error(format!("Busca online: {}", msg));
                        self.online.error = Some(msg);
                        if self.online.items.is_empty() {
                            self.online.total = 0;
                            self.online.last_page = 1;
                        }
                    }
                }
                ctx.request_repaint();
            }
            OnlineEvent::ThumbDone { key, result } => {
                self.online_thumb_req.remove(&key);
                if !self.online.items.iter().any(|i| i.key() == key) {
                    return;
                }
                match result {
                    Ok(img) => {
                        let color =
                            egui::ColorImage::from_rgb([img.width, img.height], &img.rgb);
                        let tex = ctx.load_texture(
                            format!("online-thumb:{}", key),
                            color,
                            egui::TextureOptions::LINEAR,
                        );
                        self.online_thumbs.insert(key, ThumbState::Ready(tex));
                    }
                    Err(e) => {
                        self.online_thumbs.insert(key, ThumbState::Failed(e));
                    }
                }
                ctx.request_repaint();
            }
            OnlineEvent::DownloadDone {
                key,
                title,
                apply,
                result,
            } => {
                self.online.downloading.remove(&key);
                match result {
                    Ok(path) => {
                        let name = path
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or(title);
                        self.rescan();
                        if apply {
                            self.apply_wallpaper(&path);
                        } else {
                            self.success(format!("Wallpaper baixado: {}", name));
                        }
                    }
                    Err(e) => {
                        self.error(format!("Falha ao baixar {}: {}", title, e));
                    }
                }
                ctx.request_repaint();
            }
        }
    }

    // -----------------------------------------------------------------------
    // Eventos / timers
    // -----------------------------------------------------------------------

    fn tick(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        if self.style_dirty {
            apply_style(ctx, &self.palette);
            self.style_dirty = false;
        }

        while let Some(ev) = self.backend.try_recv() {
            self.handle_backend_event(ev);
        }
        loop {
            let ev = self.online_pool.try_recv();
            let Some(ev) = ev else { break };
            self.handle_online_event(ctx, ev);
        }
        while let Some(ev) = self.thumb_pool.try_recv() {
            match ev {
                ThumbEvent::Done { path, result } => {
                    self.thumb_req.remove(&path);
                    match result {
                        Ok(img) => {
                            let color = egui::ColorImage::from_rgb([img.width, img.height], &img.rgb);
                            let tex = ctx.load_texture(
                                format!("thumb:{}", path.display()),
                                color,
                                egui::TextureOptions::LINEAR,
                            );
                            self.thumbs.insert(path, ThumbState::Ready(tex));
                        }
                        Err(e) => {
                            self.thumbs.insert(path, ThumbState::Failed(e));
                        }
                    }
                }
            }
        }
        if let Some(handle) = &self.scan {
            match handle.rx.try_recv() {
                Ok(list) => {
                    self.wallpapers = list;
                    self.scan = None;
                    self.scanning = false;
                    ctx.request_repaint();
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    self.scan = None;
                    self.scanning = false;
                }
            }
        }

        // Debounce de escrita/recarga
        if self.shell_dirty && now.duration_since(self.shell_edit_at) >= DEBOUNCE_SAVE {
            self.commit_shell();
        }
        if let Some(t) = self.shell_apply_at {
            if now.duration_since(t) >= DEBOUNCE_RELOAD_SHELL {
                self.shell_apply_at = None;
                self.send_shell_reload(false);
            }
        }
        if self.hypr_dirty && now.duration_since(self.hypr_edit_at) >= DEBOUNCE_SAVE {
            self.commit_hypr();
        }
        if let Some(t) = self.hypr_apply_at {
            if now.duration_since(t) >= DEBOUNCE_RELOAD_HYPR {
                self.hypr_apply_at = None;
                self.send_hypr_reload(false);
            }
        }
        if self.idle_dirty && now.duration_since(self.idle_edit_at) >= DEBOUNCE_SAVE {
            self.commit_idle();
        }
        if let Some(t) = self.idle_apply_at {
            if now.duration_since(t) >= DEBOUNCE_RELOAD_HYPR {
                self.idle_apply_at = None;
                self.send_idle_reload(false);
            }
        }

        if now.duration_since(self.last_poll) >= POLL_INTERVAL {
            self.last_poll = now;
            self.poll_external();
        }

        if let Some(t) = &self.toast {
            if t.at.elapsed() > t.ttl() {
                self.toast = None;
            }
        }
        ctx.request_repaint_after(Duration::from_millis(200));
    }

    fn poll_external(&mut self) {
        self.services = backend::scan_services();

        let theme_js_changed = mtime(&self.paths.theme_js) != self.theme_js_rec;
        let state_changed = mtime(&self.paths.state_file) != self.state_rec;
        if theme_js_changed || state_changed {
            self.state = ThemeState::load(&self.paths.state_file, &self.paths.current_link);
            self.palette = Palette::load(&self.paths.theme_js);
            self.style_dirty = true;
            self.state_rec = mtime(&self.paths.state_file);
            self.theme_js_rec = mtime(&self.paths.theme_js);
            let wp = self.state.wallpaper.clone();
            self.ensure_thumb(&wp);
        }
        if mtime(&self.paths.app_themes_file) != self.app_themes_rec {
            self.app_themes = app_themes::load_catalog(&self.paths.app_themes_file);
            self.app_themes_rec = mtime(&self.paths.app_themes_file);
            self.app_theme_state =
                app_themes::sanitize_state(&self.app_themes, self.app_theme_state.clone());
        }
        if mtime(&self.paths.app_themes_state) != self.app_theme_state_rec {
            self.reload_app_theme_state();
        }

        if !self.hypr_dirty && self.hypr_apply_at.is_none() {
            if mtime(&self.paths.theme_lua) != self.theme_lua_rec {
                self.theme_lua = parse_theme_lua(&read_opt(&self.paths.theme_lua).unwrap_or_default());
                self.theme_lua_rec = mtime(&self.paths.theme_lua);
            }
            if mtime(&self.paths.general_lua) != self.general_lua_rec {
                self.general_lua = parse_general_lua(&read_opt(&self.paths.general_lua).unwrap_or_default());
                self.general_lua_rec = mtime(&self.paths.general_lua);
            }
        }
        if !self.idle_dirty
            && self.idle_apply_at.is_none()
            && mtime(&self.paths.hypridle_conf) != self.idle_rec
        {
            self.reload_idle_from_disk();
        }
        if !self.shell_dirty && self.shell_apply_at.is_none() && mtime(&self.paths.config_js) != self.shell_rec {
            self.shell = parse_config_js(&read_opt(&self.paths.config_js).unwrap_or_default());
            self.shell_base = self.shell.clone();
            self.shell_rec = mtime(&self.paths.config_js);
        }
        if mtime(&self.paths.binds_lua) != self.binds_rec
            || mtime(&self.paths.programs_lua) != self.programs_rec
        {
            self.reload_binds_from_disk();
            self.editing_bind = None;
            self.confirm_remove = None;
        }
        if mtime(&self.paths.monitors_lua) != self.monitors_lua_rec {
            self.reload_monitor_rules_from_disk();
        }
        if self.page == Page::Hyprland
            && self.last_monitor_poll.elapsed() >= Duration::from_millis(3000)
        {
            self.refresh_monitors();
        }
    }

    fn handle_backend_event(&mut self, ev: BackendEvent) {
        match ev {
            BackendEvent::ThemeApplied {
                ok,
                detail,
                state,
                palette,
            } => {
                if ok {
                    let matches = self.state.mode == state.mode
                        && self.state.scheme == state.scheme
                        && backend::canonical_path(&self.state.wallpaper) == state.wallpaper;
                    if matches {
                        self.state = state;
                        self.palette = palette;
                        self.style_dirty = true;
                        self.state_rec = mtime(&self.paths.state_file);
                        self.theme_js_rec = mtime(&self.paths.theme_js);
                        self.applying = None;
                        let wp = self.state.wallpaper.clone();
                        self.ensure_thumb(&wp);
                        if let Some(msg) = self.pending_msg.take() {
                            self.success(msg);
                        }
                    }
                    // caso contrário é um evento antigo (usuário já pediu outro tema)
                } else if self.applying.is_some() {
                    self.applying = None;
                    self.pending_msg = None;
                    self.state = ThemeState::load(&self.paths.state_file, &self.paths.current_link);
                    self.palette = Palette::load(&self.paths.theme_js);
                    self.style_dirty = true;
                    self.state_rec = mtime(&self.paths.state_file);
                    self.theme_js_rec = mtime(&self.paths.theme_js);
                    self.error(format!("Falha ao aplicar tema: {}", detail));
                }
            }
            BackendEvent::AppThemeApplied { ok, detail } => {
                self.app_theme_busy = None;
                self.reload_app_theme_state();
                if ok {
                    self.success(detail);
                } else {
                    self.error(format!("Tema dos apps: {}", detail));
                }
            }
            BackendEvent::HyprReloaded { ok, detail } => {
                self.hypr_reloading = false;
                if ok {
                    if let Some(msg) = self.hypr_success_msg.take() {
                        self.success(msg);
                    } else if self.hypr_manual_pending {
                        self.success("Hyprland recarregado");
                    }
                    self.refresh_monitors();
                } else {
                    self.hypr_success_msg = None;
                    self.error(format!("Hyprland: {}", detail));
                }
                self.hypr_manual_pending = false;
            }
            BackendEvent::ShellReloaded { ok, detail } => {
                self.shell_reloading = false;
                if ok {
                    if self.shell_manual_pending {
                        self.success("Shell recarregado");
                    }
                } else {
                    self.error(format!("Quickshell: {}", detail));
                }
                self.shell_manual_pending = false;
            }
            BackendEvent::IdleReloaded { ok, detail } => {
                self.idle_reloading = false;
                if ok {
                    if let Some(msg) = self.idle_success_msg.take() {
                        self.success(msg);
                    } else if self.idle_manual_pending {
                        self.success("Energia aplicada (hypridle reiniciado)");
                    }
                } else {
                    self.idle_success_msg = None;
                    self.error(format!("hypridle: {}", detail));
                }
                self.idle_manual_pending = false;
                self.services = backend::scan_services();
            }
            BackendEvent::OpenDone { ok, detail } => {
                if !ok {
                    self.error(detail);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Desenho: sidebar, toast, screenshot
    // -----------------------------------------------------------------------

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let p = self.palette.clone();
        let frame = egui::Frame::new()
            .fill(p.surface_container_low)
            .inner_margin(Margin {
                left: 14,
                right: 12,
                top: 16,
                bottom: 14,
            });
        let resp = egui::Panel::left("rice-sidebar")
            .exact_size(240.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(frame)
            .show(ui, |ui| self.sidebar_inner(ui, &p));
        let r = resp.response.rect;
        ui.painter().line_segment(
            [r.right_top(), r.right_bottom()],
            Stroke::new(1.0, with_alpha(p.outline_variant, 0.45)),
        );
    }

    fn sidebar_inner(&mut self, ui: &mut egui::Ui, p: &Palette) {
        use eframe::egui::{Label, Layout, Pos2, Rect, Sense, Vec2};

        // Marca
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(12), p.primary_container);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                icons::WALLPAPER,
                widgets::icon_font(20.0),
                p.on_primary_container,
            );
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.add_space(1.0);
                ui.add(Label::new(RichText::new("Rice").size(18.0).strong().color(p.on_surface)));
                ui.add(
                    Label::new(
                        RichText::new("Configurações do rice")
                            .size(11.0)
                            .color(p.on_surface_variant),
                    )
                    .truncate(),
                );
            });
        });
        ui.add_space(18.0);
        widgets::section_label(ui, p, "Configuração");
        ui.add_space(2.0);

        let mut go_to: Option<Page> = None;
        for page in Page::ALL {
            let selected = self.page == page;
            let (rect, resp) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
            let hovered = resp.hovered();
            let bg = if selected {
                p.primary_container
            } else if hovered {
                with_alpha(p.primary, 0.10)
            } else {
                Color32::TRANSPARENT
            };
            let fg = if selected {
                p.on_primary_container
            } else if hovered {
                p.on_surface
            } else {
                p.on_surface_variant
            };
            let painter = ui.painter();
            painter.rect_filled(rect, CornerRadius::same(12), bg);
            painter.text(
                Pos2::new(rect.left() + 14.0, rect.center().y),
                Align2::LEFT_CENTER,
                page.icon(),
                widgets::icon_font(17.0),
                fg,
            );
            painter.text(
                Pos2::new(rect.left() + 42.0, rect.center().y),
                Align2::LEFT_CENTER,
                page.label(),
                FontId::proportional(13.5),
                fg,
            );
            if page == Page::Wallpaper && !self.wallpapers.is_empty() {
                let txt = self.wallpapers.len().to_string();
                let g = painter.layout_no_wrap(txt, FontId::proportional(10.5), fg);
                let w = g.size().x + 14.0;
                let pill = Rect::from_min_size(
                    Pos2::new(rect.right() - 10.0 - w, rect.center().y - 9.0),
                    Vec2::new(w, 18.0),
                );
                painter.rect_filled(
                    pill,
                    CornerRadius::same(9),
                    if selected {
                        with_alpha(p.on_primary_container, 0.18)
                    } else {
                        p.surface_container_high
                    },
                );
                painter.galley(
                    Pos2::new(pill.left() + 7.0, pill.center().y - g.size().y / 2.0),
                    g,
                    fg,
                );
            }
            if resp.clicked() {
                go_to = Some(page);
            }
            resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            ui.add_space(2.0);
        }
        if let Some(page) = go_to {
            self.page = page;
            if page == Page::Hyprland {
                self.refresh_monitors();
            }
        }

        // Rodapé ancorado embaixo
        let mut toggle_mode = false;
        let mut close_now = false;
        ui.with_layout(Layout::bottom_up(egui::Align::Min), |ui| {
            ui.horizontal(|ui| {
                ui.add(Label::new(
                    RichText::new(format!("Rice Settings · v{}", self.versions.app))
                        .size(10.5)
                        .color(with_alpha(p.on_surface_variant, 0.9)),
                ));
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::icon_button(ui, p, icons::POWER, "Fechar janela (Ctrl+Q)").clicked() {
                        close_now = true;
                    }
                });
            });
            ui.add_space(10.0);
            widgets::card_small(ui, p, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                    ui.painter().circle_filled(
                        rect.center(),
                        17.0,
                        with_alpha(p.primary, 0.18),
                    );
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        match self.state.mode {
                            Mode::Dark => icons::MOON,
                            Mode::Light => icons::SUN,
                        },
                        widgets::icon_font(17.0),
                        p.primary,
                    );
                    ui.add_space(2.0);
                    ui.vertical(|ui| {
                        ui.add(Label::new(
                            RichText::new("Tema atual")
                                .size(10.5)
                                .color(p.on_surface_variant),
                        ));
                        let mode_txt = match self.state.mode {
                            Mode::Dark => "Escuro",
                            Mode::Light => "Claro",
                        };
                        ui.add(
                            Label::new(
                                RichText::new(format!(
                                    "{} · {}",
                                    mode_txt,
                                    scheme_name(&self.state.scheme)
                                ))
                                .size(12.0)
                                .strong()
                                .color(p.on_surface),
                            )
                            .truncate(),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        let (glyph, tip) = match self.state.mode {
                            Mode::Dark => (icons::SUN, "Mudar para tema claro"),
                            Mode::Light => (icons::MOON, "Mudar para tema escuro"),
                        };
                        if widgets::icon_button(ui, p, glyph, tip).clicked() {
                            toggle_mode = true;
                        }
                    });
                });
            });
        });
        if toggle_mode {
            self.toggle_mode();
        }
        if close_now {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn toast_overlay(&self, ctx: &egui::Context) {
        let Some(t) = &self.toast else {
            return;
        };
        let p = &self.palette;
        let (bg, fg, icon, icon_color) = match t.kind {
            ToastKind::Success => (
                p.inverse_surface,
                p.inverse_on_surface,
                icons::CHECK_CIRCLE,
                p.inverse_primary,
            ),
            ToastKind::Info => (
                p.inverse_surface,
                p.inverse_on_surface,
                icons::INFO,
                p.inverse_primary,
            ),
            ToastKind::Error => (
                p.error_container,
                p.on_error_container,
                icons::ALERT,
                p.on_error_container,
            ),
        };
        egui::Area::new(egui::Id::unique("rice-toast"))
            .order(egui::Order::Tooltip)
            .anchor(Align2::RIGHT_BOTTOM, [-22.0, -18.0])
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(bg)
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::symmetric(14, 10))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 4],
                        blur: 16,
                        spread: 0,
                        color: Color32::from_black_alpha(70),
                    })
                    .show(ui, |ui| {
                        ui.set_max_width(440.0);
                        ui.horizontal(|ui| {
                            ui.add(eframe::egui::Label::new(widgets::icon_rich(
                                icon, 16.0, icon_color,
                            )));
                            ui.add(
                                eframe::egui::Label::new(
                                    RichText::new(&t.text).size(12.5).color(fg),
                                )
                                .wrap(),
                            );
                        });
                    });
            });
    }

    fn screenshot_tick(&mut self, ctx: &egui::Context) {
        let Some(job) = &mut self.screenshot else {
            return;
        };
        if !job.requested && job.at.elapsed() >= job.delay {
            job.requested = true;
            let path = job.path.clone();
            ctx.request_repaint();
            ctx.request_screenshot(move |image| {
                let [w, h] = image.resolution();
                let mut rgba = Vec::with_capacity(w * h * 4);
                for px in image.pixels() {
                    rgba.extend_from_slice(&[px.r(), px.g(), px.b(), 255]);
                }
                if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, rgba) {
                    if let Some(parent) = path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = buf.save(&path);
                }
                std::process::exit(0);
            });
        } else if job.requested {
            ctx.request_repaint_after(Duration::from_millis(60));
        }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.palette.surface.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.tick(&ctx);

        // Ctrl+Q fecha a janela
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Q)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        match self.mode {
            AppMode::Settings => {
                self.sidebar(ui);
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(self.palette.surface).inner_margin(Margin {
                        left: 28,
                        right: 20,
                        top: 20,
                        bottom: 16,
                    }))
                    .show(ui, |ui| {
                        pages::draw_page(self, ui);
                    });
            }
            AppMode::Wallpaper => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(self.palette.surface).inner_margin(Margin {
                        left: 24,
                        right: 20,
                        top: 14,
                        bottom: 8,
                    }))
                    .show(ui, |ui| {
                        pages::draw_page(self, ui);
                    });
            }
        }

        self.toast_overlay(&ctx);
        self.screenshot_tick(&ctx);
    }
}

// ---------------------------------------------------------------------------
// Execução
// ---------------------------------------------------------------------------

pub fn run(cli: Cli) -> eframe::Result {
    let (title, app_id) = match cli.mode {
        AppMode::Settings => ("Rice Settings — Configurações do rice", "rice-settings"),
        AppMode::Wallpaper => ("Wallpapers — Rice", "rice-wallpaper"),
    };
    let palette = Palette::load(&Paths::new().theme_js);
    let icon = make_icon(&palette);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([cli.width, cli.height])
            .with_min_inner_size([cli.min_width, cli.min_height])
            .with_title(title)
            .with_app_id(app_id)
            .with_icon(Arc::new(icon)),
        ..Default::default()
    };
    eframe::run_native(
        title,
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, cli)))),
    )
}
