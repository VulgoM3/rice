//! Ações em segundo plano: aplicar tema (script `rice/theme`), recarregar
//! Hyprland/Quickshell, gerar miniaturas de wallpapers e escanear imagens.

use crate::config::Paths;
use crate::theme::{Mode, Palette, ThemeState};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};


pub const THUMB_W: u32 = 384;
pub const THUMB_H: u32 = 216;
const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "gif"];

// ---------------------------------------------------------------------------
// Processos / serviços
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ServiceStatus {
    pub hyprland: bool,
    pub quickshell: bool,
    pub hyprpaper: bool,
    pub hypridle: bool,
    pub polkit: bool,
    pub cliphist_text: bool,
    pub cliphist_image: bool,
}

impl ServiceStatus {
    pub fn cliphist_ok(&self) -> bool {
        self.cliphist_text || self.cliphist_image
    }
}

/// Lê /proc para saber quais serviços do rice estão rodando (barato, sem spawnar processos).
pub fn scan_services() -> ServiceStatus {
    let mut st = ServiceStatus::default();
    let Ok(entries) = fs::read_dir("/proc") else {
        return st;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let dir = entry.path();
        let comm = fs::read_to_string(dir.join("comm")).unwrap_or_default();
        let comm = comm.trim();
        match comm {
            "Hyprland" => st.hyprland = true,
            "qs" => st.quickshell = true,
            "hyprpaper" => st.hyprpaper = true,
            "hypridle" => st.hypridle = true,
            "hyprpolkitagent" => st.polkit = true,
            _ => {}
        }
        if comm == "wl-paste" {
            let raw = fs::read(dir.join("cmdline")).unwrap_or_default();
            let cmdline = String::from_utf8_lossy(&raw).replace('\0', " ");
            if cmdline.contains("cliphist") {
                if cmdline.contains("--type text") || cmdline.contains("--type=text") {
                    st.cliphist_text = true;
                }
                if cmdline.contains("--type image") || cmdline.contains("--type=image") {
                    st.cliphist_image = true;
                }
            }
        }
    }
    st
}

/// Recarrega o Quickshell via IPC. Durante a recarga anterior o IPC responde
/// `Not ready to accept queries yet.` (com código 0), então tenta de novo por
/// alguns segundos até o shell aceitar o pedido.
fn run_shell_reload() -> Result<String, String> {
    let mut last = String::from("falha no IPC do Quickshell");
    for attempt in 0..24 {
        match Command::new("qs")
            .args(["-c", "rice", "ipc", "call", "theme", "reload"])
            .output()
        {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let stderr = String::from_utf8_lossy(&out.stderr);
                let reply = stdout.trim();
                if out.status.success() && reply.to_lowercase().contains("reloading") {
                    return Ok("Quickshell recarregado".to_string());
                }
                let not_ready = reply.contains("Not ready to accept queries");
                if out.status.success() && not_ready {
                    last = "Quickshell ainda ocupado; tente novamente".to_string();
                    if attempt < 23 {
                        thread::sleep(Duration::from_millis(120));
                        continue;
                    }
                    return Err(last);
                }
                return Err(concise_failure(&stderr, &stdout, format!("falha no IPC do Quickshell ({})", out.status)));
            }
            Err(e) => {
                last = format!("qs: {}", e);
                return Err(last);
            }
        }
    }
    Err(last)
}

/// Lista os PIDs atuais do hypridle lendo /proc (sem spawnar processos).
fn hypridle_pids() -> HashSet<u32> {
    let mut pids = HashSet::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return pids;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Ok(pid) = name.to_string_lossy().parse::<u32>() else {
            continue;
        };
        let comm = fs::read_to_string(entry.path().join("comm")).unwrap_or_default();
        if comm.trim() == "hypridle" {
            pids.insert(pid);
        }
    }
    pids
}

/// Reinicia o hypridle para reler `hypridle.conf`: encerra a instância atual
/// (SIGTERM e, se resistir, SIGKILL) e sobe uma nova em sessão própria
/// (`setsid -f`), confirmando pelo PID novo em /proc.
fn run_idle_reload() -> Result<String, String> {
    let has_bin = Command::new("sh")
        .args(["-c", "command -v hypridle >/dev/null 2>&1"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !has_bin {
        return Err("hypridle não encontrado no PATH".to_string());
    }
    let old = hypridle_pids();
    if !old.is_empty() {
        let _ = Command::new("pkill").args(["-TERM", "-x", "hypridle"]).output();
        for _ in 0..24 {
            if hypridle_pids().is_empty() {
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        if !hypridle_pids().is_empty() {
            let _ = Command::new("pkill").args(["-KILL", "-x", "hypridle"]).output();
            for _ in 0..24 {
                if hypridle_pids().is_empty() {
                    break;
                }
                thread::sleep(Duration::from_millis(25));
            }
        }
        if !hypridle_pids().is_empty() {
            return Err("não foi possível encerrar o hypridle atual".to_string());
        }
    }
    let started = Command::new("setsid")
        .args(["-f", "hypridle"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !started {
        // Fallback: sem setsid disponível, inicia direto (filho destaca-se do app)
        Command::new("hypridle")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("falha ao iniciar hypridle: {}", e))?;
    }
    for _ in 0..48 {
        let now = hypridle_pids();
        if now.iter().any(|pid| !old.contains(pid)) {
            return Ok("hypridle reiniciado".to_string());
        }
        thread::sleep(Duration::from_millis(25));
    }
    Err("hypridle não iniciou — verifique ~/.config/hypr/hypridle.conf".to_string())
}

#[derive(Clone, Debug, Default)]
pub struct Versions {
    pub hyprland: String,
    pub quickshell: String,
    pub matugen: String,
    pub app: String,
}

fn first_version_token(output: &str, program: &str) -> String {
    let line = output.lines().next().unwrap_or("").trim();
    if line.is_empty() {
        return "não encontrado".to_string();
    }
    let mut tokens = line.split_whitespace();
    let first = tokens.next().unwrap_or("");
    let second = tokens.next().unwrap_or("");
    if first.eq_ignore_ascii_case(program) && !second.is_empty() {
        second.to_string()
    } else {
        first.to_string()
    }
}

fn run_capture(program: &str, args: &[&str]) -> String {
    match Command::new(program).args(args).output() {
        Ok(out) => String::from_utf8_lossy(&out.stdout).to_string(),
        Err(_) => String::new(),
    }
}

pub fn gather_versions() -> Versions {
    Versions {
        hyprland: first_version_token(&run_capture("hyprctl", &["version"]), "Hyprland"),
        quickshell: first_version_token(&run_capture("qs", &["--version"]), "Quickshell"),
        matugen: first_version_token(&run_capture("matugen", &["--version"]), "matugen"),
        app: env!("CARGO_PKG_VERSION").to_string(),
    }
}

// ---------------------------------------------------------------------------
// Monitores (hyprctl monitors -j)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct LiveMonitor {
    pub name: String,
    pub description: String,
    pub width: u32,
    pub height: u32,
    pub refresh: f64,
    pub scale: f64,
    pub disabled: bool,
    /// Modos suportados sem o sufixo `Hz` (ex.: `1920x1080@74.97`), sem duplicatas.
    pub modes: Vec<String>,
}

pub fn parse_monitors_json(json: &str) -> Result<Vec<LiveMonitor>, String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|_| "resposta inválida do hyprctl monitors".to_string())?;
    let arr = value
        .as_array()
        .ok_or_else(|| "resposta inválida do hyprctl monitors".to_string())?;
    let mut out = Vec::new();
    for item in arr {
        let Some(name) = item.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let width = item.get("width").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let height = item.get("height").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let refresh = item.get("refreshRate").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let scale = item.get("scale").and_then(|v| v.as_f64()).unwrap_or(1.0);
        let disabled = item.get("disabled").and_then(|v| v.as_bool()).unwrap_or(false);
        let description = item
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let mut modes: Vec<String> = Vec::new();
        if let Some(list) = item.get("availableModes").and_then(|v| v.as_array()) {
            for m in list {
                let Some(raw) = m.as_str() else {
                    continue;
                };
                let mode = raw.trim().strip_suffix("Hz").unwrap_or(raw.trim()).trim();
                if !mode.is_empty() && !modes.iter().any(|x| x == mode) {
                    modes.push(mode.to_string());
                }
            }
        }
        out.push(LiveMonitor {
            name: name.to_string(),
            description,
            width,
            height,
            refresh,
            scale,
            disabled,
            modes,
        });
    }
    Ok(out)
}

pub fn scan_monitors() -> Result<Vec<LiveMonitor>, String> {
    let out = Command::new("hyprctl")
        .args(["monitors", "-j"])
        .output()
        .map_err(|e| format!("hyprctl não encontrado: {}", e))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(concise_failure(&err, "", "hyprctl monitors falhou".into()));
    }
    parse_monitors_json(&String::from_utf8_lossy(&out.stdout))
}

// ---------------------------------------------------------------------------
// Worker de comandos (tema, reloads, abrir pastas)
// ---------------------------------------------------------------------------

pub enum BackendCommand {
    ApplyTheme {
        wallpaper: PathBuf,
        mode: Mode,
        scheme: String,
    },
    ApplyAppTheme {
        app: String,
        theme: String,
    },
    ApplyAllAppThemes {
        theme: String,
    },
    ReloadHypr,
    ReloadShell,
    ReloadIdle,
    OpenPath {
        path: PathBuf,
        dir: bool,
    },
}

pub enum BackendEvent {
    ThemeApplied {
        ok: bool,
        detail: String,
        state: ThemeState,
        palette: Palette,
    },
    AppThemeApplied {
        ok: bool,
        detail: String,
    },
    HyprReloaded {
        ok: bool,
        detail: String,
    },
    ShellReloaded {
        ok: bool,
        detail: String,
    },
    IdleReloaded {
        ok: bool,
        detail: String,
    },
    OpenDone {
        ok: bool,
        detail: String,
    },
}

pub struct Backend {
    tx: Sender<BackendCommand>,
    rx: Receiver<BackendEvent>,
}

impl Backend {
    pub fn new(paths: &Paths) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<BackendCommand>();
        let (ev_tx, ev_rx) = mpsc::channel::<BackendEvent>();
        let worker_paths = paths.clone();
        thread::Builder::new()
            .name("rice-backend".to_string())
            .spawn(move || backend_loop(worker_paths, cmd_rx, ev_tx))
            .expect("falha ao criar thread do backend");
        Self {
            tx: cmd_tx,
            rx: ev_rx,
        }
    }

    pub fn send(&self, cmd: BackendCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn try_recv(&self) -> Option<BackendEvent> {
        self.rx.try_recv().ok()
    }
}

fn backend_loop(paths: Paths, rx: Receiver<BackendCommand>, tx: Sender<BackendEvent>) {
    while let Ok(first) = rx.recv() {
        let mut batch = vec![first];
        while let Ok(next) = rx.try_recv() {
            batch.push(next);
        }
        // Se o usuário clicou vários wallpapers em sequência, aplica só o último.
        let last_theme = batch
            .iter()
            .rposition(|c| matches!(c, BackendCommand::ApplyTheme { .. }));
        for (idx, cmd) in batch.into_iter().enumerate() {
            if matches!(cmd, BackendCommand::ApplyTheme { .. }) && Some(idx) != last_theme {
                continue;
            }
            handle_command(&paths, cmd, &tx);
        }
    }
}

fn last_nonempty_line(text: &str) -> Option<&str> {
    text.lines().map(str::trim).rev().find(|line| !line.is_empty())
}

/// Mensagem de erro curta para toasts: última linha útil de stderr/stdout.
fn concise_failure(stderr: &str, stdout: &str, fallback: String) -> String {
    last_nonempty_line(stderr)
        .or_else(|| last_nonempty_line(stdout))
        .map(|line| line.to_string())
        .unwrap_or(fallback)
}

fn handle_command(paths: &Paths, cmd: BackendCommand, tx: &Sender<BackendEvent>) {
    match cmd {
        BackendCommand::ApplyTheme {
            wallpaper,
            mode,
            scheme,
        } => {
            let result = Command::new(&paths.theme_script)
                .arg(&wallpaper)
                .arg(mode.as_str())
                .arg(&scheme)
                .output();
            let (ok, detail) = match result {
                Ok(out) if out.status.success() => {
                    let msg = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    (true, msg)
                }
                Ok(out) => {
                    let err = String::from_utf8_lossy(&out.stderr);
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    let msg = concise_failure(
                        &err,
                        &stdout,
                        format!("o script de tema terminou com {}", out.status),
                    );
                    (false, msg)
                }
                Err(e) => (
                    false,
                    format!(
                        "falha ao executar {}: {}",
                        paths.theme_script.display(),
                        e
                    ),
                ),
            };
            let state = ThemeState::load(&paths.state_file, &paths.current_link);
            let palette = Palette::load(&paths.theme_js);
            let _ = tx.send(BackendEvent::ThemeApplied {
                ok,
                detail,
                state,
                palette,
            });
        }
        BackendCommand::ApplyAppTheme { app, theme } => {
            let result = Command::new(&paths.app_theme_script)
                .arg("set")
                .arg(&app)
                .arg(&theme)
                .output();
            let (ok, detail) = match result {
                Ok(out) if out.status.success() => {
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    let msg = last_nonempty_line(&stdout)
                        .unwrap_or("Tema do aplicativo aplicado")
                        .to_string();
                    (true, msg)
                }
                Ok(out) => {
                    let err = String::from_utf8_lossy(&out.stderr);
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    let msg = concise_failure(
                        &err,
                        &stdout,
                        format!("app-theme terminou com {}", out.status),
                    );
                    (false, msg)
                }
                Err(e) => (
                    false,
                    format!(
                        "falha ao executar {}: {}",
                        paths.app_theme_script.display(),
                        e
                    ),
                ),
            };
            let _ = tx.send(BackendEvent::AppThemeApplied { ok, detail });
        }
        BackendCommand::ApplyAllAppThemes { theme } => {
            let result = Command::new(&paths.app_theme_script)
                .arg("set-all")
                .arg(&theme)
                .output();
            let (ok, detail) = match result {
                Ok(out) if out.status.success() => {
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    let msg = last_nonempty_line(&stdout)
                        .unwrap_or("Tema aplicado em todos os aplicativos")
                        .to_string();
                    (true, msg)
                }
                Ok(out) => {
                    let err = String::from_utf8_lossy(&out.stderr);
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    let msg = concise_failure(
                        &err,
                        &stdout,
                        format!("app-theme terminou com {}", out.status),
                    );
                    (false, msg)
                }
                Err(e) => (
                    false,
                    format!(
                        "falha ao executar {}: {}",
                        paths.app_theme_script.display(),
                        e
                    ),
                ),
            };
            let _ = tx.send(BackendEvent::AppThemeApplied { ok, detail });
        }
        BackendCommand::ReloadHypr => {
            let (ok, detail) = match Command::new("hyprctl").arg("reload").output() {
                Ok(out) if out.status.success() => {
                    let errors = Command::new("hyprctl")
                        .arg("configerrors")
                        .output()
                        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                        .unwrap_or_default();
                    if errors.is_empty() {
                        (true, "Hyprland recarregado".to_string())
                    } else {
                        (false, errors)
                    }
                }
                Ok(out) => {
                    let err = String::from_utf8_lossy(&out.stderr);
                    (false, concise_failure(&err, "", "hyprctl reload falhou".into()))
                }
                Err(e) => (false, format!("hyprctl: {}", e)),
            };
            let _ = tx.send(BackendEvent::HyprReloaded { ok, detail });
        }
        BackendCommand::ReloadShell => {
            let (ok, detail) = match run_shell_reload() {
                Ok(msg) => (true, msg),
                Err(msg) => (false, msg),
            };
            let _ = tx.send(BackendEvent::ShellReloaded { ok, detail });
        }
        BackendCommand::ReloadIdle => {
            let (ok, detail) = match run_idle_reload() {
                Ok(msg) => (true, msg),
                Err(msg) => (false, msg),
            };
            let _ = tx.send(BackendEvent::IdleReloaded { ok, detail });
        }
        BackendCommand::OpenPath { path, dir } => {
            let result = if dir {
                Command::new("dolphin")
                    .arg(&path)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .or_else(|_| {
                        Command::new("xdg-open")
                            .arg(&path)
                            .stdin(Stdio::null())
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .spawn()
                    })
            } else {
                Command::new("xdg-open")
                    .arg(&path)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
            };
            let (ok, detail) = match result {
                Ok(_) => (true, format!("Aberto: {}", path.display())),
                Err(e) => (false, format!("falha ao abrir {}: {}", path.display(), e)),
            };
            let _ = tx.send(BackendEvent::OpenDone { ok, detail });
        }
    }
}

// ---------------------------------------------------------------------------
// Miniaturas (pool de workers)
// ---------------------------------------------------------------------------

pub struct ThumbImage {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
}

pub enum ThumbEvent {
    Done {
        path: PathBuf,
        result: Result<ThumbImage, String>,
    },
}

struct ThumbJob {
    path: PathBuf,
    cache_file: PathBuf,
}

pub struct ThumbPool {
    tx: Sender<ThumbJob>,
    rx: Receiver<ThumbEvent>,
}

impl ThumbPool {
    pub fn new(workers: usize) -> Self {
        let (job_tx, job_rx) = mpsc::channel::<ThumbJob>();
        let (ev_tx, ev_rx) = mpsc::channel::<ThumbEvent>();
        let shared_rx = Arc::new(Mutex::new(job_rx));
        for i in 0..workers.max(1) {
            let rx = Arc::clone(&shared_rx);
            let ev = ev_tx.clone();
            let _ = thread::Builder::new()
                .name(format!("rice-thumbs-{}", i))
                .spawn(move || loop {
                    let job = {
                        let Ok(guard) = rx.lock() else { break };
                        guard.recv()
                    };
                    let Ok(job) = job else { break };
                    let result = make_thumbnail(&job.path, &job.cache_file);
                    if ev
                        .send(ThumbEvent::Done {
                            path: job.path,
                            result,
                        })
                        .is_err()
                    {
                        break;
                    }
                });
        }
        Self {
            tx: job_tx,
            rx: ev_rx,
        }
    }

    pub fn request(&self, path: PathBuf, cache_file: PathBuf) {
        let _ = self.tx.send(ThumbJob { path, cache_file });
    }

    pub fn try_recv(&self) -> Option<ThumbEvent> {
        self.rx.try_recv().ok()
    }
}

/// Nome de cache estável baseado em caminho + mtime + tamanho (FNV-1a 64).
pub fn thumb_cache_file(thumbs_dir: &Path, path: &Path) -> PathBuf {
    let mut hash: u64 = 0xcbf29ce484222325;
    let mut mix = |bytes: &[u8]| {
        for b in bytes {
            hash ^= *b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    };
    mix(format!("v2-{}x{}-", THUMB_W, THUMB_H).as_bytes());
    mix(path.to_string_lossy().as_bytes());
    if let Ok(meta) = fs::metadata(path) {
        mix(&meta.len().to_le_bytes());
        if let Ok(modified) = meta.modified() {
            if let Ok(dur) = modified.duration_since(UNIX_EPOCH) {
                mix(&dur.as_secs().to_le_bytes());
                mix(&dur.subsec_nanos().to_le_bytes());
            }
        }
    }
    thumbs_dir.join(format!("{:016x}.png", hash))
}

fn load_rgb_thumb(img: &image::DynamicImage) -> ThumbImage {
    let rgb = img.to_rgb8();
    ThumbImage {
        width: rgb.width() as usize,
        height: rgb.height() as usize,
        rgb: rgb.into_raw(),
    }
}

fn make_thumbnail(path: &Path, cache_file: &Path) -> Result<ThumbImage, String> {
    // 1) tenta o cache
    if cache_file.exists() {
        if let Ok(img) = image::open(cache_file) {
            if img.width() == THUMB_W && img.height() == THUMB_H {
                return Ok(load_rgb_thumb(&img));
            }
        }
        let _ = fs::remove_file(cache_file);
    }

    // 2) gera a partir do original
    let img = image::open(path).map_err(|e| format!("não foi possível abrir a imagem: {}", e))?;
    let (w, h) = (img.width().max(1), img.height().max(1));
    let target_ratio = THUMB_W as f32 / THUMB_H as f32;
    let src_ratio = w as f32 / h as f32;
    let (cw, ch) = if src_ratio > target_ratio {
        (((h as f32) * target_ratio).round() as u32, h)
    } else {
        (w, ((w as f32) / target_ratio).round() as u32)
    };
    let cw = cw.clamp(1, w);
    let ch = ch.clamp(1, h);
    let x = (w - cw) / 2;
    let y = (h - ch) / 2;
    let cropped = img.crop_imm(x, y, cw, ch);
    let resized = cropped.resize_exact(THUMB_W, THUMB_H, image::imageops::FilterType::Triangle);
    let rgb = resized.to_rgb8();

    if let Some(parent) = cache_file.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = cache_file.with_extension(format!("tmp-{}-{}", std::process::id(), nonce));
    if rgb.save(&tmp).is_ok() {
        if fs::rename(&tmp, cache_file).is_err() {
            let _ = fs::remove_file(&tmp);
        }
    }

    Ok(ThumbImage {
        width: rgb.width() as usize,
        height: rgb.height() as usize,
        rgb: rgb.into_raw(),
    })
}

// ---------------------------------------------------------------------------
// Varredura de wallpapers
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct WallpaperEntry {
    pub path: PathBuf,
    pub canonical: PathBuf,
    pub name: String,
    pub folder: PathBuf,
    pub size: u64,
    pub modified: SystemTime,
    pub dimensions: Option<(u32, u32)>,
}

pub fn canonical_path(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

pub fn scan_wallpapers(folders: &[PathBuf]) -> Vec<WallpaperEntry> {
    let mut out = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for folder in folders {
        if !folder.is_dir() {
            continue;
        }
        walk_folder(folder, folder, 0, &mut seen, &mut out);
    }
    out.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    out
}

fn walk_folder(
    root: &Path,
    dir: &Path,
    depth: u32,
    seen: &mut HashSet<PathBuf>,
    out: &mut Vec<WallpaperEntry>,
) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();
        if name_str.starts_with('.') {
            continue;
        }
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            if matches!(name_str.as_ref(), "node_modules" | "target" | "__pycache__") {
                continue;
            }
            walk_folder(root, &path, depth + 1, seen, out);
            continue;
        }
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !IMAGE_EXTENSIONS.contains(&ext.as_str()) {
            continue;
        }
        let canonical = canonical_path(&path);
        if !seen.insert(canonical.clone()) {
            continue;
        }
        let meta = entry.metadata().ok();
        let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .unwrap_or(UNIX_EPOCH);
        let dimensions = image::image_dimensions(&path).ok();
        out.push(WallpaperEntry {
            name: name_str.to_string(),
            path,
            canonical,
            folder: root.to_path_buf(),
            size,
            modified,
            dimensions,
        });
    }
}

pub fn format_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{} KB", (bytes / 1024).max(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_monitors_json_and_dedupes_modes() {
        let json = r#"[
            {
                "name": "HDMI-A-1",
                "description": "IPS Inc. HDMI",
                "width": 1920,
                "height": 1080,
                "refreshRate": 74.973,
                "scale": 1.0,
                "disabled": false,
                "availableModes": [
                    "1920x1080@60.00Hz",
                    "1920x1080@74.97Hz",
                    "1920x1080@60.00Hz",
                    "1280x720@60.00Hz"
                ]
            },
            { "name": "", "width": 0 },
            {
                "name": "DP-1",
                "width": 2560,
                "height": 1440,
                "refreshRate": 165.0,
                "scale": 1.5,
                "disabled": true,
                "availableModes": ["2560x1440@165.00Hz"]
            }
        ]"#;
        let list = parse_monitors_json(json).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "HDMI-A-1");
        assert_eq!(list[0].width, 1920);
        assert_eq!(list[0].height, 1080);
        assert!((list[0].refresh - 74.973).abs() < 1e-6);
        assert_eq!(list[0].modes, vec!["1920x1080@60.00", "1920x1080@74.97", "1280x720@60.00"]);
        assert_eq!(list[1].name, "DP-1");
        assert_eq!(list[1].scale, 1.5);
        assert!(list[1].disabled);
        assert!(parse_monitors_json("não é json").is_err());
        assert!(parse_monitors_json("{}").is_err());
    }
}
