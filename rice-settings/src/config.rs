//! Leitura/escrita segura dos arquivos de configuração do rice:
//! `Config.js` (Quickshell), `theme.lua`, `general.lua` e pastas de wallpapers.
//! As edições são pontuais (preservam comentários, ordem e o resto do arquivo).

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Debug)]
pub struct Paths {
    pub home: PathBuf,
    pub hypr_dir: PathBuf,
    pub hypr_config_dir: PathBuf,
    pub theme_lua: PathBuf,
    pub general_lua: PathBuf,
    pub monitors_lua: PathBuf,
    pub hypridle_conf: PathBuf,
    pub binds_lua: PathBuf,
    pub programs_lua: PathBuf,
    pub colors_lua: PathBuf,
    pub quickshell_dir: PathBuf,
    pub config_js: PathBuf,
    pub theme_js: PathBuf,
    pub theme_script: PathBuf,
    pub app_theme_script: PathBuf,
    pub app_themes_file: PathBuf,
    pub app_themes_state: PathBuf,
    pub state_file: PathBuf,
    pub current_link: PathBuf,
    pub folders_file: PathBuf,
    pub cache_dir: PathBuf,
    pub thumbs_dir: PathBuf,
    pub online_thumbs_dir: PathBuf,
}

impl Paths {
    pub fn new() -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/home/user"));
        let config = home.join(".config");
        let hypr_dir = config.join("hypr");
        let hypr_config_dir = hypr_dir.join("config");
        let quickshell_dir = config.join("quickshell").join("rice");
        let state_dir = std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/state"))
            .join("rice");
        let cache_root = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".cache"));
        let cache_dir = cache_root.join("rice-settings");
        Self {
            theme_lua: hypr_config_dir.join("theme.lua"),
            general_lua: hypr_config_dir.join("general.lua"),
            monitors_lua: hypr_config_dir.join("monitors.lua"),
            hypridle_conf: hypr_dir.join("hypridle.conf"),
            binds_lua: hypr_config_dir.join("binds.lua"),
            programs_lua: hypr_config_dir.join("programs.lua"),
            colors_lua: hypr_config_dir.join("colors.lua"),
            config_js: quickshell_dir.join("Config.js"),
            theme_js: quickshell_dir.join("Theme.js"),
            theme_script: home.join(".local/bin/rice/theme"),
            app_theme_script: home.join(".local/bin/rice/app-theme"),
            app_themes_file: config.join("rice/app-themes.json"),
            app_themes_state: state_dir.join("app-themes.json"),
            state_file: state_dir.join("theme.env"),
            current_link: config.join("rice/current-wallpaper"),
            folders_file: config.join("rice/wallpaper-folders.conf"),
            thumbs_dir: cache_dir.join("thumbs"),
            online_thumbs_dir: cache_dir.join("online-thumbs"),
            cache_dir,
            hypr_config_dir,
            quickshell_dir,
            hypr_dir,
            home,
        }
    }
}

pub fn read_opt(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

pub fn mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).ok().and_then(|m| m.modified().ok())
}

/// Escrita atômica (arquivo temporário no mesmo diretório + rename), preservando permissões.
pub fn atomic_write(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "config".to_string());
    static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = path.with_file_name(format!(
        ".{}.tmp-rice-settings-{}-{}",
        file_name,
        std::process::id(),
        seq
    ));
    if let Err(e) = fs::write(&tmp, content) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    if let Ok(meta) = fs::metadata(path) {
        let _ = fs::set_permissions(&tmp, meta.permissions());
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Valida a sintaxe de um texto Lua com `luac -p -` (quando o luac está disponível).
pub fn validate_lua_syntax(text: &str) -> Result<(), String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = match Command::new("luac")
        .arg("-p")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        // Sem luac no sistema: a validação fica por conta do hyprctl configerrors.
        Err(_) => return Ok(()),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("falha ao executar luac: {}", e))?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        let msg = err
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("erro de sintaxe Lua")
            .trim_start_matches("luac: stdin:")
            .trim()
            .to_string();
        Err(msg)
    }
}

pub fn format_number(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        let mut s = format!("{:.4}", v);
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
        s
    }
}

pub fn shorten_home(path: &Path, home: &Path) -> String {
    if let Ok(rest) = path.strip_prefix(home) {
        let rest = rest.to_string_lossy();
        if rest.is_empty() {
            "~".to_string()
        } else {
            format!("~/{}", rest)
        }
    } else {
        path.to_string_lossy().to_string()
    }
}

// ---------------------------------------------------------------------------
// Config.js (Quickshell)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Scalar {
    Bool(bool),
    Num(f64),
    Str(String),
}

impl Scalar {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Scalar::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Scalar::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn literal(&self) -> String {
        match self {
            Scalar::Bool(b) => b.to_string(),
            Scalar::Num(n) => format_number(*n),
            Scalar::Str(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
        }
    }
}

fn parse_scalar(raw: &str) -> Option<Scalar> {
    let v = raw.trim();
    if v == "true" {
        return Some(Scalar::Bool(true));
    }
    if v == "false" {
        return Some(Scalar::Bool(false));
    }
    if let Some(inner) = v.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        return Some(Scalar::Str(inner.replace("\\\"", "\"").replace("\\\\", "\\")));
    }
    v.parse::<f64>().ok().map(Scalar::Num)
}

fn split_line_ending(line: &str) -> (&str, &str) {
    if let Some(body) = line.strip_suffix("\r\n") {
        (body, "\r\n")
    } else if let Some(body) = line.strip_suffix('\n') {
        (body, "\n")
    } else {
        (line, "")
    }
}

/// Extrai as variáveis escalares (ignora os scripts multilinha entre crases).
pub fn parse_config_js(text: &str) -> HashMap<String, Scalar> {
    let mut out = HashMap::new();
    let mut in_template = false;
    for line in text.split_inclusive('\n') {
        let (body, _) = split_line_ending(line);
        if in_template {
            if body.contains('`') {
                in_template = false;
            }
            continue;
        }
        let Some(rest) = body.trim_start().strip_prefix("var ") else {
            continue;
        };
        let Some((key, value_part)) = rest.split_once('=') else {
            continue;
        };
        let val = value_part.trim().trim_end_matches(';').trim();
        if val.starts_with('`') {
            if val.matches('`').count() % 2 == 1 {
                in_template = true;
            }
            continue;
        }
        if let Some(scalar) = parse_scalar(val) {
            out.insert(key.trim().to_string(), scalar);
        }
    }
    out
}

/// Substitui o valor de `var <key> = ...;` mantendo o restante do arquivo intacto.
pub fn set_config_var(text: &str, key: &str, value: &Scalar) -> Result<String, String> {
    let mut out = String::with_capacity(text.len() + 16);
    let mut in_template = false;
    let mut found = false;

    for line in text.split_inclusive('\n') {
        let (body, nl) = split_line_ending(line);

        if in_template {
            if body.contains('`') {
                in_template = false;
            }
            out.push_str(line);
            continue;
        }

        if !found {
            if let Some(rest) = body.trim_start().strip_prefix("var ") {
                if let Some((k, value_part)) = rest.split_once('=') {
                    if k.trim() == key {
                        let val = value_part.trim().trim_end_matches(';').trim();
                        if val.starts_with('`') {
                            if val.matches('`').count() % 2 == 1 {
                                in_template = true;
                            }
                        } else {
                            let eq_pos = body.find('=').unwrap();
                            let prefix = &body[..=eq_pos];
                            let after = &body[eq_pos + 1..];
                            let suffix = match after.find(';') {
                                Some(i) => &after[i..],
                                None => ";",
                            };
                            out.push_str(prefix);
                            out.push(' ');
                            out.push_str(&value.literal());
                            out.push_str(suffix);
                            out.push_str(nl);
                            found = true;
                            continue;
                        }
                    }
                }
            }
        }
        out.push_str(line);
    }

    if found {
        Ok(out)
    } else {
        Err(format!("variável '{}' não encontrada em Config.js", key))
    }
}

// ---------------------------------------------------------------------------
// theme.lua (Hyprland: perfil de performance + geometria)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct ThemeLuaValues {
    pub perf: String,
    pub gaps_in: i64,
    pub gaps_out: i64,
    pub border_size: i64,
    pub rounding: i64,
    pub rounding_power: f64,
}

impl Default for ThemeLuaValues {
    fn default() -> Self {
        Self {
            perf: "balanced".to_string(),
            gaps_in: 5,
            gaps_out: 12,
            border_size: 2,
            rounding: 10,
            rounding_power: 2.0,
        }
    }
}

const THEME_KEYS: &[&str] = &[
    "perf",
    "gaps_in",
    "gaps_out",
    "border_size",
    "rounding",
    "rounding_power",
];

fn strip_lua_quotes(v: &str) -> String {
    let v = v.trim();
    if let Some(inner) = v.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        inner.replace("\\\"", "\"").replace("\\\\", "\\")
    } else {
        v.to_string()
    }
}

pub fn parse_theme_lua(text: &str) -> ThemeLuaValues {
    let mut out = ThemeLuaValues::default();
    let mut in_t = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if !in_t {
            if trimmed.starts_with("local T = {") {
                in_t = true;
            }
            continue;
        }
        if trimmed.starts_with('}') {
            break;
        }
        let Some((key, rest)) = trimmed.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = rest.trim().trim_end_matches(',').trim();
        match key {
            "perf" => out.perf = strip_lua_quotes(val),
            "gaps_in" => {
                if let Ok(n) = val.parse::<f64>() {
                    out.gaps_in = n.round() as i64;
                }
            }
            "gaps_out" => {
                if let Ok(n) = val.parse::<f64>() {
                    out.gaps_out = n.round() as i64;
                }
            }
            "border_size" => {
                if let Ok(n) = val.parse::<f64>() {
                    out.border_size = n.round() as i64;
                }
            }
            "rounding" => {
                if let Ok(n) = val.parse::<f64>() {
                    out.rounding = n.round() as i64;
                }
            }
            "rounding_power" => {
                if let Ok(n) = val.parse::<f64>() {
                    out.rounding_power = n;
                }
            }
            _ => {}
        }
    }
    out
}

pub fn set_theme_lua(text: &str, vals: &ThemeLuaValues) -> Result<String, String> {
    if !matches!(vals.perf.as_str(), "max" | "balanced" | "eye_candy") {
        return Err(format!("perfil inválido: '{}'", vals.perf));
    }
    let mut out = String::with_capacity(text.len() + 32);
    let mut in_t = false;
    let mut found: HashSet<&str> = HashSet::new();

    for line in text.split_inclusive('\n') {
        let (body, nl) = split_line_ending(line);
        let trimmed = body.trim();

        if !in_t {
            if trimmed.starts_with("local T = {") {
                in_t = true;
            }
            out.push_str(line);
            continue;
        }
        if trimmed.starts_with('}') {
            in_t = false;
            out.push_str(line);
            continue;
        }

        let mut replaced = false;
        if let Some((key, rest)) = trimmed.split_once('=') {
            let key = key.trim();
            if THEME_KEYS.contains(&key) {
                let literal = match key {
                    "perf" => format!("\"{}\"", vals.perf),
                    "gaps_in" => vals.gaps_in.to_string(),
                    "gaps_out" => vals.gaps_out.to_string(),
                    "border_size" => vals.border_size.to_string(),
                    "rounding" => vals.rounding.to_string(),
                    "rounding_power" => format_number(vals.rounding_power),
                    _ => unreachable!(),
                };
                let eq_pos = body.find('=').unwrap();
                let after = &body[eq_pos + 1..];
                let _ = rest;
                let suffix = match after.find(',') {
                    Some(i) => &after[i..],
                    None => "",
                };
                out.push_str(&body[..=eq_pos]);
                out.push(' ');
                out.push_str(&literal);
                out.push_str(suffix);
                out.push_str(nl);
                found.insert(THEME_KEYS.iter().find(|k| **k == key).unwrap());
                replaced = true;
            }
        }
        if !replaced {
            out.push_str(line);
        }
    }

    if found.len() != THEME_KEYS.len() {
        return Err("theme.lua não contém todos os campos esperados (perf, gaps_in, gaps_out, border_size, rounding, rounding_power)".to_string());
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// general.lua (Hyprland: bloco input)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct GeneralLuaValues {
    pub kb_layout: String,
    pub kb_variant: String,
    pub kb_options: String,
    pub sensitivity: f64,
}

impl Default for GeneralLuaValues {
    fn default() -> Self {
        Self {
            kb_layout: "br".to_string(),
            kb_variant: String::new(),
            kb_options: String::new(),
            sensitivity: 0.0,
        }
    }
}

const GENERAL_KEYS: &[&str] = &["kb_layout", "kb_variant", "kb_options", "sensitivity"];

fn input_block_depth(trimmed: &str, depth: &mut i32) {
    let opens = trimmed.matches('{').count() as i32;
    let closes = trimmed.matches('}').count() as i32;
    *depth += opens - closes;
}

pub fn parse_general_lua(text: &str) -> GeneralLuaValues {
    let mut out = GeneralLuaValues::default();
    let mut in_input = false;
    let mut depth = 0i32;

    for line in text.lines() {
        let trimmed = line.trim();
        if !in_input {
            if trimmed.starts_with("input = {") {
                in_input = true;
                depth = 1;
                let rest = trimmed.trim_start_matches("input = {");
                input_block_depth(rest, &mut depth);
                if depth <= 0 {
                    in_input = false;
                }
            }
            continue;
        }
        if depth == 1 && !trimmed.starts_with('}') {
            if let Some((key, rest)) = trimmed.split_once('=') {
                let key = key.trim();
                let val = rest.trim().trim_end_matches(',').trim();
                match key {
                    "kb_layout" => out.kb_layout = strip_lua_quotes(val),
                    "kb_variant" => out.kb_variant = strip_lua_quotes(val),
                    "kb_options" => out.kb_options = strip_lua_quotes(val),
                    "sensitivity" => {
                        if let Ok(n) = val.parse::<f64>() {
                            out.sensitivity = n;
                        }
                    }
                    _ => {}
                }
            }
        }
        input_block_depth(trimmed, &mut depth);
        if depth <= 0 {
            in_input = false;
        }
    }
    out
}

pub fn set_general_lua(text: &str, vals: &GeneralLuaValues) -> Result<String, String> {
    for (label, value) in [
        ("kb_layout", vals.kb_layout.as_str()),
        ("kb_variant", vals.kb_variant.as_str()),
        ("kb_options", vals.kb_options.as_str()),
    ] {
        if value.contains('"') || value.contains('\\') || value.contains('\n') {
            return Err(format!("valor inválido para {} (não use aspas/barra invertida)", label));
        }
    }

    let mut out = String::with_capacity(text.len() + 32);
    let mut in_input = false;
    let mut depth = 0i32;
    let mut found: HashSet<&str> = HashSet::new();

    for line in text.split_inclusive('\n') {
        let (body, nl) = split_line_ending(line);
        let trimmed = body.trim();

        if !in_input {
            if trimmed.starts_with("input = {") {
                in_input = true;
                depth = 1;
                let rest = trimmed.trim_start_matches("input = {");
                input_block_depth(rest, &mut depth);
            }
            out.push_str(line);
            continue;
        }

        let mut replaced = false;
        if depth == 1 && !trimmed.starts_with('}') {
            if let Some((key, _rest)) = trimmed.split_once('=') {
                let key = key.trim();
                if GENERAL_KEYS.contains(&key) {
                    let literal = match key {
                        "kb_layout" => format!("\"{}\"", vals.kb_layout),
                        "kb_variant" => format!("\"{}\"", vals.kb_variant),
                        "kb_options" => format!("\"{}\"", vals.kb_options),
                        "sensitivity" => format_number(vals.sensitivity),
                        _ => unreachable!(),
                    };
                    let eq_pos = body.find('=').unwrap();
                    let after = &body[eq_pos + 1..];
                    let suffix = match after.find(',') {
                        Some(i) => &after[i..],
                        None => "",
                    };
                    out.push_str(&body[..=eq_pos]);
                    out.push(' ');
                    out.push_str(&literal);
                    out.push_str(suffix);
                    out.push_str(nl);
                    found.insert(GENERAL_KEYS.iter().find(|k| **k == key).unwrap());
                    replaced = true;
                }
            }
        }
        if !replaced {
            out.push_str(line);
        }

        input_block_depth(trimmed, &mut depth);
        if depth <= 0 {
            in_input = false;
        }
    }

    if found.len() != GENERAL_KEYS.len() {
        return Err("general.lua: bloco input incompleto (kb_layout/kb_variant/kb_options/sensitivity)".to_string());
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// hypridle.conf (Energia: reduzir brilho, bloquear, apagar tela e suspender)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct HyprIdleValues {
    pub dim_enabled: bool,
    pub dim_timeout: i64,
    pub dim_brightness: i64,
    pub lock_enabled: bool,
    pub lock_timeout: i64,
    pub dpms_enabled: bool,
    pub dpms_timeout: i64,
    pub suspend_enabled: bool,
    pub suspend_timeout: i64,
}

/// Valores padrão do rice (também usados como convenção de rices como
/// HyDE/JaKooLit): reduzir brilho aos 2:30 (desligado), bloquear aos 5 min,
/// apagar a tela aos 5:30 e suspender aos 30 min (desligado por padrão).
impl Default for HyprIdleValues {
    fn default() -> Self {
        Self {
            dim_enabled: false,
            dim_timeout: 150,
            dim_brightness: 10,
            lock_enabled: true,
            lock_timeout: 300,
            dpms_enabled: true,
            dpms_timeout: 330,
            suspend_enabled: false,
            suspend_timeout: 1800,
        }
    }
}

const DEFAULT_HYPRIDLE_GENERAL: &str = "general {\n    lock_cmd = pidof hyprlock || hyprlock\n    before_sleep_cmd = loginctl lock-session\n    after_sleep_cmd = hyprctl dispatch 'hl.dsp.dpms({action = \"on\"})'\n}\n";

const HYPRIDLE_HEADER: &str = "# hypridle — bloqueio de tela, apagar tela (DPMS), reduzir brilho e suspensão.\n# Gerenciado pelo Rice Settings (página Energia); listeners personalizados são preservados.\n";

const HYPRIDLE_DPMS_OFF: &str = "hyprctl dispatch 'hl.dsp.dpms({action = \"off\"})'";
const HYPRIDLE_DPMS_ON: &str = "hyprctl dispatch 'hl.dsp.dpms({action = \"on\"})'";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IdleKind {
    Dim,
    Lock,
    Dpms,
    Suspend,
    Unknown,
}

fn braces_delta(line: &str) -> i32 {
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut prev_escape = false;
    for ch in line.chars() {
        if let Some(q) = quote {
            if prev_escape {
                prev_escape = false;
            } else if ch == '\\' {
                prev_escape = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => quote = Some(ch),
            '#' => break,
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
    }
    depth
}

/// Remove comentário `# ...` fora de aspas (simples ou duplas).
fn strip_inline_comment(s: &str) -> String {
    let mut out = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in s.chars() {
        if let Some(q) = quote {
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' && q == '"' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                out.push(ch);
            }
            '#' => break,
            _ => out.push(ch),
        }
    }
    out.trim_end().to_string()
}

/// Separa o texto em blocos de nível superior (`general { ... }`, `listener { ... }`)
/// e diretivas soltas (`source = ...`), devolvendo (header, texto bruto). Header
/// `"directive"` identifica linhas fora de blocos. Aceita `{` na linha seguinte.
fn split_hypridle_blocks(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            i += 1;
            continue;
        }
        let stripped = strip_inline_comment(trimmed);
        if stripped.is_empty() {
            i += 1;
            continue;
        }
        let header_word = stripped
            .split(|c: char| c.is_whitespace() || c == '{' || c == '=')
            .next()
            .unwrap_or("")
            .to_string();
        if !stripped.contains('{') {
            // Pode ser `listener`/`general` com `{` na linha seguinte, ou diretiva solta.
            let mut j = i + 1;
            while j < lines.len() {
                let t = lines[j].trim();
                if t.is_empty() || t.starts_with('#') {
                    j += 1;
                } else {
                    break;
                }
            }
            let next_opens = j < lines.len()
                && strip_inline_comment(lines[j].trim())
                    .trim_start()
                    .starts_with('{');
            if next_opens && (header_word == "general" || header_word == "listener") {
                let mut raw = String::new();
                raw.push_str(line);
                raw.push('\n');
                let open_line = lines[j];
                raw.push_str(open_line);
                raw.push('\n');
                let mut depth = braces_delta(&strip_inline_comment(open_line.trim()));
                i = j + 1;
                while depth > 0 && i < lines.len() {
                    raw.push_str(lines[i]);
                    raw.push('\n');
                    depth += braces_delta(lines[i]);
                    i += 1;
                }
                blocks.push((header_word, raw));
                continue;
            }
            blocks.push(("directive".to_string(), format!("{}\n", line)));
            i += 1;
            continue;
        }
        let mut raw = String::new();
        raw.push_str(line);
        raw.push('\n');
        let mut depth = braces_delta(&stripped);
        i += 1;
        while depth > 0 && i < lines.len() {
            raw.push_str(lines[i]);
            raw.push('\n');
            depth += braces_delta(lines[i]);
            i += 1;
        }
        if !header_word.is_empty() {
            blocks.push((header_word, raw));
        }
    }
    blocks
}

fn strip_idle_comment(line: &str) -> Option<String> {
    let t = line.trim_start();
    let rest = t.strip_prefix('#')?;
    let rest = rest.strip_prefix(' ').unwrap_or(rest);
    Some(rest.to_string())
}

fn parse_listener(raw: &str) -> (Option<i64>, String, String) {
    let mut timeout = None;
    let mut on_timeout = String::new();
    let mut on_resume = String::new();
    for line in raw.lines() {
        let t = line.trim();
        if t.starts_with('#') || t.is_empty() || t.ends_with('{') || t == "}" {
            continue;
        }
        let Some((key, val)) = t.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = strip_inline_comment(val.trim());
        match key {
            "timeout" => timeout = val.parse::<i64>().ok(),
            "on-timeout" => on_timeout = val,
            "on-resume" => on_resume = val,
            _ => {}
        }
    }
    (timeout, on_timeout, on_resume)
}

fn is_canonical_dpms(cmd: &str) -> bool {
    let c = cmd.trim().to_lowercase();
    c.starts_with("hyprctl dispatch")
        && c.contains("dpms")
        && (c.contains("off") || c.contains("disable"))
        && !c.contains(';')
        && !c.contains("&&")
        && !c.contains("||")
}

fn is_canonical_lock(cmd: &str) -> bool {
    matches!(
        cmd.trim(),
        "loginctl lock-session" | "hyprlock" | "pidof hyprlock || hyprlock"
    )
}

fn is_canonical_suspend(cmd: &str) -> bool {
    matches!(
        cmd.trim(),
        "systemctl suspend" | "loginctl suspend" | "systemctl suspend-then-hibernate"
    )
}

fn dim_brightness_from_cmd(cmd: &str) -> Option<i64> {
    let c = cmd.trim();
    let rest = c.strip_prefix("brightnessctl ")?;
    if rest.contains(';') || rest.contains("&&") || rest.contains("||") {
        return None;
    }
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    let set_idx = tokens.iter().position(|t| *t == "set")?;
    if set_idx > 0 && !tokens[..set_idx].iter().all(|t| *t == "-s") {
        return None;
    }
    if tokens.len() != set_idx + 2 {
        return None;
    }
    let raw = tokens[set_idx + 1].trim_end_matches('%');
    let value = raw.parse::<i64>().ok()?;
    if (1..=100).contains(&value) {
        Some(value)
    } else {
        None
    }
}

fn classify_listener(on_timeout: &str) -> IdleKind {
    if is_canonical_dpms(on_timeout) {
        IdleKind::Dpms
    } else if is_canonical_suspend(on_timeout) {
        IdleKind::Suspend
    } else if is_canonical_lock(on_timeout) {
        IdleKind::Lock
    } else if dim_brightness_from_cmd(on_timeout).is_some() {
        IdleKind::Dim
    } else {
        IdleKind::Unknown
    }
}

pub fn parse_hypridle(text: &str) -> HyprIdleValues {
    let mut out = HyprIdleValues::default();
    // Por padrão, nada está ativo até ser encontrado um bloco ativo; os
    // timeouts padrão continuam valendo para os campos não presentes.
    out.dim_enabled = false;
    out.lock_enabled = false;
    out.dpms_enabled = false;
    out.suspend_enabled = false;

    let mut active_text = String::new();
    let mut disabled_blocks: Vec<String> = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        if line.trim_start().starts_with('#') && line.contains("rice:desativado") {
            let mut block = String::new();
            let mut depth = 0i32;
            let mut started = false;
            while let Some(&next) = lines.peek() {
                let Some(inner) = strip_idle_comment(next) else { break };
                let t = inner.trim();
                if t.is_empty() && !started {
                    break;
                }
                lines.next();
                block.push_str(&inner);
                block.push('\n');
                if t.contains('{') || started {
                    started = true;
                    depth += braces_delta(t);
                    if depth <= 0 {
                        break;
                    }
                }
            }
            disabled_blocks.push(block);
        } else {
            active_text.push_str(line);
            active_text.push('\n');
        }
    }

    let apply_block = |out: &mut HyprIdleValues, raw: &str, active: bool| {
        let (timeout, on_timeout, _on_resume) = parse_listener(raw);
        match classify_listener(&on_timeout) {
            IdleKind::Dim => {
                out.dim_enabled = active;
                if let Some(t) = timeout {
                    if t > 0 {
                        out.dim_timeout = t.clamp(30, 3600);
                    }
                }
                if let Some(b) = dim_brightness_from_cmd(&on_timeout) {
                    out.dim_brightness = b;
                }
            }
            IdleKind::Lock => {
                out.lock_enabled = active;
                if let Some(t) = timeout {
                    if t > 0 {
                        out.lock_timeout = t.clamp(30, 3600);
                    }
                }
            }
            IdleKind::Dpms => {
                out.dpms_enabled = active;
                if let Some(t) = timeout {
                    if t > 0 {
                        out.dpms_timeout = t.clamp(30, 3600);
                    }
                }
            }
            IdleKind::Suspend => {
                out.suspend_enabled = active;
                if let Some(t) = timeout {
                    if t > 0 {
                        out.suspend_timeout = t.clamp(60, 14400);
                    }
                }
            }
            IdleKind::Unknown => {}
        }
    };

    for (header, raw) in split_hypridle_blocks(&active_text) {
        if header == "listener" {
            apply_block(&mut out, &raw, true);
        }
    }
    for raw in &disabled_blocks {
        apply_block(&mut out, raw, false);
    }
    out
}

fn managed_listeners(vals: &HyprIdleValues) -> Result<Vec<(IdleKind, String, bool)>, String> {
    let checks = [
        ("reduzir brilho", vals.dim_timeout, 30, 3600),
        ("bloquear a tela", vals.lock_timeout, 30, 3600),
        ("apagar a tela", vals.dpms_timeout, 30, 3600),
        ("suspender", vals.suspend_timeout, 60, 14400),
    ];
    for (label, timeout, min, max) in checks {
        if timeout < min || timeout > max {
            return Err(format!(
                "tempo inválido para {} (use entre {} s e {} s)",
                label, min, max
            ));
        }
    }
    if vals.dim_brightness < 1 || vals.dim_brightness > 100 {
        return Err("brilho ao reduzir deve ficar entre 1% e 100%".to_string());
    }
    let brightness = vals.dim_brightness;
    Ok(vec![
        (
            IdleKind::Dim,
            format!(
                "listener {{\n    timeout = {}\n    on-timeout = brightnessctl -s set {}%\n    on-resume = brightnessctl -r\n}}\n",
                vals.dim_timeout, brightness
            ),
            vals.dim_enabled,
        ),
        (
            IdleKind::Lock,
            format!(
                "listener {{\n    timeout = {}\n    on-timeout = loginctl lock-session\n}}\n",
                vals.lock_timeout
            ),
            vals.lock_enabled,
        ),
        (
            IdleKind::Dpms,
            format!(
                "listener {{\n    timeout = {}\n    on-timeout = {}\n    on-resume = {}\n}}\n",
                vals.dpms_timeout, HYPRIDLE_DPMS_OFF, HYPRIDLE_DPMS_ON
            ),
            vals.dpms_enabled,
        ),
        (
            IdleKind::Suspend,
            format!(
                "listener {{\n    timeout = {}\n    on-timeout = systemctl suspend\n}}\n",
                vals.suspend_timeout
            ),
            vals.suspend_enabled,
        ),
    ])
}

fn comment_out_block(block: &str) -> String {
    let mut out = String::from("# rice:desativado (ative pelo Rice Settings ou descomente o bloco)\n");
    for line in block.lines() {
        if line.is_empty() {
            out.push_str("#\n");
        } else {
            out.push_str("# ");
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// Regrava `hypridle.conf` de forma canônica: preserva o bloco `general`,
/// diretivas soltas e listeners personalizados (desconhecidos), e gera os
/// listeners gerenciados (ativos ou comentados com `# rice:desativado`).
pub fn set_hypridle(text: &str, vals: &HyprIdleValues) -> Result<String, String> {
    let managed = managed_listeners(vals)?;
    let mut general: Option<String> = None;
    let mut unknown: Vec<String> = Vec::new();

    if !text.trim().is_empty() {
        for (header, raw) in split_hypridle_blocks(text) {
            if header == "general" {
                if general.is_none() {
                    general = Some(raw);
                }
            } else if header == "listener" {
                let (_, on_timeout, _) = parse_listener(&raw);
                if classify_listener(&on_timeout) == IdleKind::Unknown {
                    unknown.push(raw);
                }
            } else if header == "directive" {
                unknown.push(raw);
            }
        }
    }

    let mut out = String::new();
    out.push_str(HYPRIDLE_HEADER);
    match general {
        Some(g) => {
            out.push('\n');
            out.push_str(g.trim_end());
            out.push('\n');
        }
        None => {
            out.push('\n');
            out.push_str(DEFAULT_HYPRIDLE_GENERAL);
        }
    }
    for block in unknown {
        out.push('\n');
        out.push_str(block.trim_end());
        out.push('\n');
    }
    for (_kind, block, enabled) in managed {
        out.push('\n');
        if enabled {
            out.push_str(block.trim_end());
            out.push('\n');
        } else {
            out.push_str(&comment_out_block(block.trim_end()));
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// monitors.lua (Hyprland: monitores e resolução)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct MonitorRule {
    /// Nome do output (`HDMI-A-1`, `DP-1`…) ou vazio para a regra fallback.
    pub output: String,
    pub mode: String,
    pub position: String,
    pub scale: String,
    /// Índice (0-based) da primeira e da última linha do bloco `hl.monitor({...})`.
    pub start_line: usize,
    pub end_line: usize,
}

struct LuaField {
    value: String,
    start: usize,
    end: usize,
}

struct MonitorCall {
    start: usize,
    end: usize,
    start_line: usize,
    end_line: usize,
    fields: HashMap<String, LuaField>,
}

fn skip_lua_comment(text: &str, mut i: usize) -> usize {
    let bytes = text.as_bytes();
    i += 2;
    if bytes.get(i) == Some(&b'[') && bytes.get(i + 1) == Some(&b'[') {
        return match text[i + 2..].find("]]") {
            Some(rel) => i + 2 + rel + 2,
            None => text.len(),
        };
    }
    while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
    }
    i
}

fn skip_lua_string(text: &str, mut i: usize) -> usize {
    let bytes = text.as_bytes();
    let quote = bytes[i];
    i += 1;
    while i < bytes.len() {
        let c = bytes[i];
        if c == b'\\' {
            i = (i + 2).min(bytes.len());
            continue;
        }
        if c == quote {
            return i + 1;
        }
        i += 1;
    }
    bytes.len()
}

fn line_of_offset(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())]
        .bytes()
        .filter(|b| *b == b'\n')
        .count()
}

fn find_matching_paren(text: &str, open_pos: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0i32;
    let mut i = open_pos;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            i = skip_lua_comment(text, i);
            continue;
        }
        if b == b'"' || b == b'\'' {
            i = skip_lua_string(text, i);
            continue;
        }
        if b == b'(' {
            depth += 1;
        } else if b == b')' {
            depth -= 1;
            if depth == 0 {
                return Some(i + 1);
            }
        }
        i += 1;
    }
    None
}

fn skip_ws_bytes(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

/// Extrai os campos de nível 1 da tabela passada a `hl.monitor({...})`.
fn parse_monitor_fields(text: &str, start: usize, end: usize) -> HashMap<String, LuaField> {
    let bytes = text.as_bytes();
    let mut fields = HashMap::new();
    let mut i = start;
    let mut opened = false;
    while i < end {
        let b = bytes[i];
        if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            i = skip_lua_comment(text, i);
            continue;
        }
        if b == b'"' || b == b'\'' {
            i = skip_lua_string(text, i);
            continue;
        }
        if b == b'{' {
            opened = true;
            i += 1;
            break;
        }
        i += 1;
    }
    if !opened {
        return fields;
    }

    let mut depth = 1i32;
    while i < end {
        let b = bytes[i];
        if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            i = skip_lua_comment(text, i);
            continue;
        }
        if b == b'"' || b == b'\'' {
            i = skip_lua_string(text, i);
            continue;
        }
        if b == b'{' {
            depth += 1;
            i += 1;
            continue;
        }
        if b == b'}' {
            depth -= 1;
            if depth == 0 {
                break;
            }
            i += 1;
            continue;
        }
        if depth == 1 && (b.is_ascii_alphabetic() || b == b'_') {
            let key_start = i;
            let mut j = i + 1;
            while j < end && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            let key = &text[key_start..j];
            let mut k = skip_ws_bytes(bytes, j);
            let is_assign = k < end
                && bytes[k] == b'='
                && bytes.get(k + 1).copied() != Some(b'=');
            if !is_assign {
                i = j;
                continue;
            }
            k = skip_ws_bytes(bytes, k + 1);
            if k >= end {
                break;
            }
            let vb = bytes[k];
            if vb == b'"' || vb == b'\'' {
                let s_end = skip_lua_string(text, k).min(end);
                let raw = &text[k..s_end];
                let value = parse_lua_string_literal(raw).unwrap_or_default();
                fields.insert(
                    key.to_string(),
                    LuaField {
                        value,
                        start: k,
                        end: s_end,
                    },
                );
                i = s_end;
                continue;
            }
            if vb == b'{' {
                // Tabela aninhada (ex.: reserved_area): ignora o valor inteiro.
                let mut d = 1i32;
                let mut m = k + 1;
                while m < end && d > 0 {
                    match bytes[m] {
                        b'{' => d += 1,
                        b'}' => d -= 1,
                        b'"' | b'\'' => {
                            m = skip_lua_string(text, m).min(end);
                            continue;
                        }
                        b'-' if bytes.get(m + 1) == Some(&b'-') => {
                            m = skip_lua_comment(text, m);
                            continue;
                        }
                        _ => {}
                    }
                    m += 1;
                }
                i = m;
                continue;
            }
            let vstart = k;
            let mut m = k;
            while m < end
                && bytes[m] != b','
                && bytes[m] != b'}'
                && bytes[m] != b'\n'
                && bytes[m] != b'\r'
            {
                m += 1;
            }
            let raw = text[vstart..m].trim();
            let vend = vstart + text[vstart..m].trim_end().len();
            fields.insert(
                key.to_string(),
                LuaField {
                    value: raw.to_string(),
                    start: vstart,
                    end: vend,
                },
            );
            i = m;
            continue;
        }
        i += 1;
    }
    fields
}

fn parse_monitor_calls(text: &str) -> Vec<MonitorCall> {
    let bytes = text.as_bytes();
    let mut calls = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            i = skip_lua_comment(text, i);
            continue;
        }
        if b == b'"' || b == b'\'' {
            i = skip_lua_string(text, i);
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            let ident_start = i;
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            if &text[ident_start..j] == "hl" {
                let mut k = skip_ws_bytes(bytes, j);
                if bytes.get(k) == Some(&b'.') {
                    k = skip_ws_bytes(bytes, k + 1);
                    if text[k..].starts_with("monitor") {
                        let after = k + "monitor".len();
                        let boundary = after >= bytes.len()
                            || !(bytes[after].is_ascii_alphanumeric() || bytes[after] == b'_');
                        if boundary {
                            let p = skip_ws_bytes(bytes, after);
                            if bytes.get(p) == Some(&b'(') {
                                if let Some(end) = find_matching_paren(text, p) {
                                    let fields = parse_monitor_fields(text, ident_start, end);
                                    calls.push(MonitorCall {
                                        start: ident_start,
                                        end,
                                        start_line: line_of_offset(text, ident_start),
                                        end_line: line_of_offset(text, end.saturating_sub(1)),
                                        fields,
                                    });
                                    i = end;
                                    continue;
                                }
                            }
                        }
                    }
                }
            }
            i = j;
            continue;
        }
        i += text[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
    }
    calls
}

pub fn parse_monitors_lua(text: &str) -> Vec<MonitorRule> {
    parse_monitor_calls(text)
        .into_iter()
        .map(|c| MonitorRule {
            output: c
                .fields
                .get("output")
                .map(|f| f.value.clone())
                .unwrap_or_default(),
            mode: c
                .fields
                .get("mode")
                .map(|f| f.value.clone())
                .unwrap_or_else(|| "preferred".to_string()),
            position: c
                .fields
                .get("position")
                .map(|f| f.value.clone())
                .unwrap_or_else(|| "auto".to_string()),
            scale: c
                .fields
                .get("scale")
                .map(|f| f.value.clone())
                .unwrap_or_else(|| "auto".to_string()),
            start_line: c.start_line,
            end_line: c.end_line,
        })
        .collect()
}

/// Modo configurado para `monitor`: regra específica do output ou, se não houver, a regra fallback (`output = ""`).
pub fn monitor_rule_mode<'a>(rules: &'a [MonitorRule], monitor: &str) -> Option<&'a str> {
    rules
        .iter()
        .find(|r| r.output == monitor)
        .or_else(|| rules.iter().find(|r| r.output.is_empty()))
        .map(|r| r.mode.as_str())
}

fn validate_monitor_mode(mode: &str) -> Result<(), String> {
    if mode.is_empty() || mode.len() > 200 {
        return Err("modo de vídeo inválido".to_string());
    }
    if mode
        .chars()
        .any(|c| c.is_control() || c == '"' || c == '\'' || c == '\\')
    {
        return Err(format!("modo de vídeo inválido: '{}'", mode));
    }
    Ok(())
}

fn find_monitor_table_close(text: &str, call_start: usize, call_end: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = call_start;
    let mut opened = false;
    while i < call_end {
        let b = bytes[i];
        if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            i = skip_lua_comment(text, i);
            continue;
        }
        if b == b'"' || b == b'\'' {
            i = skip_lua_string(text, i);
            continue;
        }
        if b == b'{' {
            opened = true;
            break;
        }
        i += 1;
    }
    if !opened {
        return None;
    }
    let mut depth = 0i32;
    let mut j = i;
    while j < call_end {
        let b = bytes[j];
        if b == b'-' && bytes.get(j + 1) == Some(&b'-') {
            j = skip_lua_comment(text, j);
            continue;
        }
        if b == b'"' || b == b'\'' {
            j = skip_lua_string(text, j);
            continue;
        }
        if b == b'{' {
            depth += 1;
        } else if b == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(j);
            }
        }
        j += 1;
    }
    None
}

/// Insere um campo `key = literal` na tabela de um `hl.monitor({...})` existente.
fn insert_monitor_field(
    text: &str,
    call_start: usize,
    call_end: usize,
    key: &str,
    literal: &str,
) -> Result<String, String> {
    let close = find_monitor_table_close(text, call_start, call_end)
        .ok_or_else(|| "hl.monitor sem tabela de fechamento".to_string())?;
    let line_start = text[..close].rfind('\n').map(|p| p + 1).unwrap_or(0);
    let before_brace = &text[line_start..close];
    let prev_non_ws = text[..close]
        .char_indices()
        .rev()
        .find(|(pos, c)| !c.is_whitespace() && *pos >= call_start);
    if before_brace.trim().is_empty() && line_start > call_start {
        let indent = &text[line_start..close];
        let mut out = text.to_string();
        let mut insert_at = line_start;
        if let Some((pos, c)) = prev_non_ws {
            if c != ',' && c != '{' {
                let after = pos + c.len_utf8();
                out.insert(after, ',');
                insert_at += 1;
            }
        }
        // mantém a indentação externa do bloco + 4 espaços
        let new_line = format!("{}    {} = {},\n", indent, key, literal);
        out.insert_str(insert_at, &new_line);
        Ok(out)
    } else {
        let needs_comma = !matches!(
            prev_non_ws.map(|(_, c)| c),
            Some(',') | Some('{') | None
        );
        let insert = if needs_comma {
            format!(", {} = {}", key, literal)
        } else {
            format!(" {} = {},", key, literal)
        };
        let mut out = text.to_string();
        out.insert_str(close, &insert);
        Ok(out)
    }
}

/// Atualiza o `mode` do monitor em `monitors.lua`.
///
/// - Se já existe uma regra com `output = monitor`, atualiza essa regra.
/// - Senão, quando `use_generic` é verdadeiro (config de um monitor só), atualiza a
///   regra fallback `output = ""`.
/// - Caso contrário (vários monitores), adiciona uma regra específica para o monitor.
pub fn set_monitor_mode(
    text: &str,
    monitor: &str,
    mode: &str,
    use_generic: bool,
) -> Result<String, String> {
    let monitor = monitor.trim();
    let mode = mode.trim();
    if monitor.is_empty() {
        return Err("monitor inválido".to_string());
    }
    validate_monitor_mode(mode)?;
    let calls = parse_monitor_calls(text);
    let output_of = |c: &MonitorCall| -> String {
        c.fields
            .get("output")
            .map(|f| f.value.clone())
            .unwrap_or_default()
    };
    let exact = calls.iter().position(|c| output_of(c) == monitor);
    let generic = || calls.iter().position(|c| output_of(c).is_empty());
    let target = exact.or_else(|| if use_generic { generic() } else { None });

    let literal = format!("\"{}\"", escape_lua_string(mode));
    if let Some(idx) = target {
        let call = &calls[idx];
        if let Some(field) = call.fields.get("mode") {
            let mut out = String::with_capacity(text.len() + literal.len());
            out.push_str(&text[..field.start]);
            out.push_str(&literal);
            out.push_str(&text[field.end..]);
            return Ok(out);
        }
        return insert_monitor_field(text, call.start, call.end, "mode", &literal);
    }

    let mut out = text.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    if !out.is_empty() && !out.ends_with("\n\n") {
        out.push('\n');
    }
    out.push_str(&format!(
        "hl.monitor({{\n    output   = \"{}\",\n    mode     = \"{}\",\n    position = \"auto\",\n    scale    = 1,\n}})\n",
        escape_lua_string(monitor),
        escape_lua_string(mode)
    ));
    Ok(out)
}

// ---------------------------------------------------------------------------
// binds.lua + programs.lua (Hyprland: atalhos de teclado)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct BindEntry {
    /// Índice (0-based) da linha em binds.lua.
    pub line: usize,
    /// Comentário de seção que precede o atalho.
    pub section: String,
    /// Combinação normalizada, ex.: `SUPER + SHIFT + W`.
    pub combo: String,
    /// Ação Lua original, ex.: `hl.dsp.exec_cmd(P.terminal)`.
    pub action_raw: String,
    /// Rótulo amigável derivado da ação.
    pub label: String,
    /// Comando resolvido (quando exec_cmd) ou a própria ação.
    pub detail: String,
}

/// Desescapa uma string literal Lua simples (`"..."` ou `'...'`).
fn parse_lua_string_literal(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let quote = raw.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    if raw.len() < 2 || !raw.ends_with(quote) {
        return None;
    }
    let inner = &raw[1..raw.len() - 1];
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                other => out.push(other),
            }
        } else {
            out.push(c);
        }
    }
    Some(out)
}

fn escape_lua_string(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Variáveis `local nome = "valor"` de um arquivo Lua.
pub fn parse_lua_local_strings(text: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("local ") else {
            continue;
        };
        let Some((name, value)) = rest.split_once('=') else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let value = value.trim().trim_end_matches(',').trim();
        if let Some(s) = parse_lua_string_literal(value) {
            out.insert(name.to_string(), s);
        }
    }
    out
}

/// Divide uma expressão Lua pelas concatenações `..` de nível superior.
fn split_lua_concat(expr: &str) -> Vec<&str> {
    let bytes = expr.as_bytes();
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    let mut quote: Option<u8> = None;
    let mut escape = false;
    while i < bytes.len() {
        let c = bytes[i];
        if let Some(q) = quote {
            if escape {
                escape = false;
            } else if c == b'\\' {
                escape = true;
            } else if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            b'"' | b'\'' => quote = Some(c),
            b'.' if i + 1 < bytes.len() && bytes[i + 1] == b'.' => {
                parts.push(&expr[start..i]);
                i += 2;
                start = i;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    parts.push(&expr[start..]);
    parts
}

/// Resolve uma expressão de string Lua: literais e variáveis `local` concatenadas com `..`.
fn resolve_lua_expr(expr: &str, locals: &HashMap<String, String>) -> Option<String> {
    let parts = split_lua_concat(expr.trim());
    if parts.is_empty() {
        return None;
    }
    let mut out = String::new();
    for part in parts {
        let p = part.trim();
        if p.is_empty() {
            return None;
        }
        if let Some(s) = parse_lua_string_literal(p) {
            out.push_str(&s);
        } else if let Some(v) = locals.get(p) {
            out.push_str(v);
        } else {
            return None;
        }
    }
    Some(out)
}

/// Resolve uma expressão de comando que pode citar a tabela `P` (programs.lua).
fn resolve_program_expr(expr: &str, programs: &HashMap<String, String>) -> Option<String> {
    let parts = split_lua_concat(expr.trim());
    if parts.is_empty() {
        return None;
    }
    let mut out = String::new();
    for part in parts {
        let p = part.trim();
        if p.is_empty() {
            return None;
        }
        if let Some(s) = parse_lua_string_literal(p) {
            out.push_str(&s);
        } else if let Some(name) = p.strip_prefix("P.") {
            out.push_str(programs.get(name)?);
        } else {
            return None;
        }
    }
    Some(out)
}

/// Lê a tabela `return { chave = "valor", ... }` de programs.lua.
pub fn parse_programs_lua(text: &str) -> HashMap<String, String> {
    let locals = parse_lua_local_strings(text);
    let mut out = HashMap::new();
    let mut in_return = false;
    let mut depth = 0i32;
    for line in text.lines() {
        let trimmed = line.trim();
        if !in_return {
            if trimmed.starts_with("return {") {
                in_return = true;
                depth = 1;
                let rest = trimmed.trim_start_matches("return {");
                depth += rest.matches('{').count() as i32 - rest.matches('}').count() as i32;
            }
            continue;
        }
        if trimmed.starts_with('}') {
            depth -= 1;
            if depth <= 0 {
                break;
            }
        }
        if depth == 1 && !trimmed.is_empty() && !trimmed.starts_with("--") {
            if let Some((key, rest)) = trimmed.split_once('=') {
                let key = key.trim();
                if !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    let value = rest.trim().trim_end_matches(',').trim();
                    if let Some(s) = resolve_lua_expr(value, &locals) {
                        out.insert(key.to_string(), s);
                    }
                }
            }
        }
        depth += trimmed.matches('{').count() as i32 - trimmed.matches('}').count() as i32;
        if depth <= 0 {
            in_return = false;
        }
    }
    out
}

fn lua_call_has_keyword(trimmed: &str, kw: &str) -> bool {
    trimmed == kw
        || trimmed
            .strip_prefix(kw)
            .map(|rest| rest.starts_with(' ') || rest.starts_with('\t') || rest.starts_with('('))
            .unwrap_or(false)
}

/// Argumentos de nível superior de uma chamada cujo `(` já foi aberto em `start`.
fn split_lua_call_args(body: &str, start: usize) -> Option<(Vec<String>, usize)> {
    let bytes = body.as_bytes();
    let mut i = start;
    let mut paren = 1i32;
    let mut brace = 0i32;
    let mut bracket = 0i32;
    let mut quote: Option<u8> = None;
    let mut escape = false;
    let mut arg_start = start;
    let mut args: Vec<String> = Vec::new();
    while i < bytes.len() {
        let c = bytes[i];
        if let Some(q) = quote {
            if escape {
                escape = false;
            } else if c == b'\\' {
                escape = true;
            } else if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            b'"' | b'\'' => quote = Some(c),
            b'(' => paren += 1,
            b')' => {
                paren -= 1;
                if paren == 0 {
                    let arg = body[arg_start..i].trim();
                    if !arg.is_empty() {
                        args.push(arg.to_string());
                    }
                    return Some((args, i));
                }
            }
            b'{' => brace += 1,
            b'}' => brace -= 1,
            b'[' => bracket += 1,
            b']' => bracket -= 1,
            b',' if paren == 1 && brace == 0 && bracket == 0 => {
                args.push(body[arg_start..i].trim().to_string());
                arg_start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Intervalo (sem espaços nas pontas) do primeiro argumento de `hl.bind(...)`.
fn first_lua_arg_span(body: &str, start: usize) -> Option<(usize, usize)> {
    let bytes = body.as_bytes();
    let mut i = start;
    let mut paren = 1i32;
    let mut brace = 0i32;
    let mut bracket = 0i32;
    let mut quote: Option<u8> = None;
    let mut escape = false;
    let trim_span = |a: usize, b: usize| -> Option<(usize, usize)> {
        let slice = &body[a..b];
        let lead = slice.len() - slice.trim_start().len();
        let trail = slice.len() - slice.trim_end().len();
        let s = a + lead;
        let e = b - trail;
        if s < e {
            Some((s, e))
        } else {
            None
        }
    };
    while i < bytes.len() {
        let c = bytes[i];
        if let Some(q) = quote {
            if escape {
                escape = false;
            } else if c == b'\\' {
                escape = true;
            } else if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            b'"' | b'\'' => quote = Some(c),
            b'(' => paren += 1,
            b')' => {
                paren -= 1;
                if paren == 0 {
                    return trim_span(start, i);
                }
            }
            b'{' => brace += 1,
            b'}' => brace -= 1,
            b'[' => bracket += 1,
            b']' => bracket -= 1,
            b',' if paren == 1 && brace == 0 && bracket == 0 => {
                return trim_span(start, i);
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Descreve uma ação `hl.dsp...` de binds.lua para exibição na interface.
fn describe_bind_action(action: &str, programs: &HashMap<String, String>) -> (String, String) {
    let a = action.trim();
    if let Some(inner) = a.strip_prefix("hl.dsp.exec_cmd(").and_then(|s| s.strip_suffix(')')) {
        let inner = inner.trim();
        let resolved = resolve_program_expr(inner, programs);
        let detail = resolved.clone().unwrap_or_else(|| inner.to_string());
        let known_program = [
            ("terminal", "Abrir terminal"),
            ("fileManager", "Abrir gerenciador de arquivos"),
            ("launcher", "Abrir launcher"),
            ("clipboard", "Histórico de clipboard"),
            ("powermenu", "Menu de energia"),
            ("notifications", "Notificações"),
            ("theme", "Aplicar tema pelo script"),
            ("settings", "Abrir Rice Settings"),
            ("wallpapers", "Abrir Rice Wallpapers"),
        ];
        for (key, label) in known_program {
            if inner.contains(&format!("P.{}", key)) {
                return (label.to_string(), detail);
            }
        }
        if inner.contains("P.screenshot") {
            let label = if inner.contains("region") {
                "Screenshot da região"
            } else if inner.contains("full") {
                "Screenshot da tela inteira"
            } else {
                "Screenshot"
            };
            return (label.to_string(), detail);
        }
        let cmd = resolved.unwrap_or_else(|| inner.to_string());
        let label = if cmd.contains("loginctl lock-session") {
            "Bloquear sessão"
        } else if cmd.contains("hyprpicker") {
            "Conta-gotas de cores"
        } else if cmd.contains("hl.dsp.exit()") {
            "Sair do Hyprland"
        } else if cmd.contains("playerctl next") {
            "Próxima faixa"
        } else if cmd.contains("playerctl previous") {
            "Faixa anterior"
        } else if cmd.contains("playerctl play-pause") {
            "Tocar/pausar mídia"
        } else if cmd.contains("wpctl set-volume") && cmd.contains("5%+") {
            "Aumentar volume"
        } else if cmd.contains("wpctl set-volume") && cmd.contains("5%-") {
            "Diminuir volume"
        } else if cmd.contains("DEFAULT_AUDIO_SINK@") && cmd.contains("set-mute") {
            "Silenciar áudio"
        } else if cmd.contains("DEFAULT_AUDIO_SOURCE@") && cmd.contains("set-mute") {
            "Silenciar microfone"
        } else if cmd.contains("brightnessctl") && cmd.contains("5%+") {
            "Aumentar brilho"
        } else if cmd.contains("brightnessctl") && cmd.contains("5%-") {
            "Diminuir brilho"
        } else {
            "Executar comando"
        };
        return (label.to_string(), detail);
    }

    let label = if a.contains("hl.dsp.window.close()") {
        "Fechar janela"
    } else if a.contains("hl.dsp.window.float") {
        "Alternar janela flutuante"
    } else if a.contains("hl.dsp.window.pseudo()") {
        "Alternar pseudo-tiling"
    } else if a.contains("hl.dsp.window.drag()") {
        "Arrastar janela com o mouse"
    } else if a.contains("hl.dsp.window.resize()") {
        "Redimensionar janela com o mouse"
    } else if a.contains("hl.dsp.window.move") && a.contains("special:magic") {
        "Mover janela para o scratchpad"
    } else if a.contains("hl.dsp.workspace.toggle_special") {
        "Abrir/fechar scratchpad"
    } else if a.contains("hl.dsp.layout(\"togglesplit\")") {
        "Alternar divisão (dwindle)"
    } else if a.contains("hl.dsp.focus") && a.contains("direction = \"left\"") {
        "Focar janela à esquerda"
    } else if a.contains("hl.dsp.focus") && a.contains("direction = \"right\"") {
        "Focar janela à direita"
    } else if a.contains("hl.dsp.focus") && a.contains("direction = \"up\"") {
        "Focar janela acima"
    } else if a.contains("hl.dsp.focus") && a.contains("direction = \"down\"") {
        "Focar janela abaixo"
    } else if a.contains("hl.dsp.focus") && a.contains("e+1") {
        "Workspace seguinte (scroll)"
    } else if a.contains("hl.dsp.focus") && a.contains("e-1") {
        "Workspace anterior (scroll)"
    } else {
        "Atalho do Hyprland"
    };
    (label.to_string(), a.to_string())
}

/// Lê os `hl.bind(...)` de nível superior de binds.lua (ignora os gerados em loops).
pub fn parse_binds_lua(text: &str, programs: &HashMap<String, String>) -> Vec<BindEntry> {
    let locals = parse_lua_local_strings(text);
    let mut out = Vec::new();
    let mut section = "Atalhos de teclado".to_string();
    let mut block_depth = 0i32;

    for (idx, raw_line) in text.split_inclusive('\n').enumerate() {
        let (body, _) = split_line_ending(raw_line);
        let trimmed = body.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with("--") {
            if block_depth == 0 {
                let label = trimmed
                    .trim_start_matches('-')
                    .trim()
                    .trim_end_matches('.')
                    .trim();
                if !label.is_empty() {
                    section = label.to_string();
                }
            }
            continue;
        }
        if block_depth > 0 {
            if lua_call_has_keyword(trimmed, "end") {
                block_depth -= 1;
            }
            continue;
        }
        if lua_call_has_keyword(trimmed, "for")
            || lua_call_has_keyword(trimmed, "while")
            || lua_call_has_keyword(trimmed, "if")
            || lua_call_has_keyword(trimmed, "function")
        {
            block_depth += 1;
            continue;
        }
        let Some(pos) = body.find("hl.bind(") else {
            continue;
        };
        if !body[..pos].trim().is_empty() {
            continue;
        }
        let args_start = pos + "hl.bind(".len();
        let Some((args, _)) = split_lua_call_args(body, args_start) else {
            continue;
        };
        if args.len() < 2 {
            continue;
        }
        let Some(combo_raw) = resolve_lua_expr(&args[0], &locals) else {
            continue;
        };
        let combo = normalize_combo(&combo_raw).unwrap_or(combo_raw);
        let action_raw = args[1].clone();
        let (label, detail) = describe_bind_action(&action_raw, programs);
        out.push(BindEntry {
            line: idx,
            section: section.clone(),
            combo,
            action_raw,
            label,
            detail,
        });
    }
    out
}

/// Normaliza uma combinação no estilo do Hyprland: `SUPER + SHIFT + W`.
pub fn normalize_combo(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("informe uma combinação de teclas".to_string());
    }
    if trimmed.contains('"') || trimmed.contains('\\') || trimmed.contains('\n') || trimmed.contains('\r') {
        return Err("a combinação contém caracteres inválidos".to_string());
    }
    let mut mods = [false; 4]; // SUPER, CTRL, ALT, SHIFT
    let mut key: Option<String> = None;
    for part in trimmed.split('+') {
        let token = part.trim();
        if token.is_empty() {
            return Err("use o formato SUPER + SHIFT + tecla (sem '+' sobrando)".to_string());
        }
        match token.to_ascii_uppercase().as_str() {
            "SUPER" | "WIN" | "META" | "MOD4" | "WINDOWS" => mods[0] = true,
            "CTRL" | "CONTROL" => mods[1] = true,
            "ALT" | "MOD1" => mods[2] = true,
            "SHIFT" => mods[3] = true,
            _ => {
                if key.is_some() {
                    return Err("informe apenas uma tecla final (ex.: SUPER + SHIFT + W)".to_string());
                }
                if token.len() > 48 {
                    return Err("nome de tecla muito longo".to_string());
                }
                if !token
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '-' | '.'))
                {
                    return Err(format!("tecla inválida: '{}'", token));
                }
                let mut k = token.to_string();
                let upper = k.chars().count() == 1 && k.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false);
                let fkey = k.len() >= 2
                    && (k.starts_with('f') || k.starts_with('F'))
                    && k[1..].chars().all(|c| c.is_ascii_digit());
                if upper || fkey {
                    k = k.to_ascii_uppercase();
                }
                key = Some(k);
            }
        }
    }
    let Some(key) = key else {
        return Err("informe a tecla final (ex.: SUPER + Q)".to_string());
    };
    Ok(combo_from_parts(mods, &key))
}

/// Separa uma combinação em modificadores [SUPER, CTRL, ALT, SHIFT] + tecla final.
pub fn split_combo(combo: &str) -> ([bool; 4], String) {
    let mut mods = [false; 4];
    let mut key = String::new();
    for part in combo.split('+') {
        let token = part.trim();
        if token.is_empty() {
            continue;
        }
        match token.to_ascii_uppercase().as_str() {
            "SUPER" | "WIN" | "META" | "MOD4" | "WINDOWS" => mods[0] = true,
            "CTRL" | "CONTROL" => mods[1] = true,
            "ALT" | "MOD1" => mods[2] = true,
            "SHIFT" => mods[3] = true,
            _ => key = token.to_string(),
        }
    }
    (mods, key)
}

/// Monta uma combinação a partir dos modificadores e da tecla final.
pub fn combo_from_parts(mods: [bool; 4], key: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for (i, name) in ["SUPER", "CTRL", "ALT", "SHIFT"].iter().enumerate() {
        if mods[i] {
            parts.push(name);
        }
    }
    let key = key.trim();
    if !key.is_empty() {
        parts.push(key);
    }
    parts.join(" + ")
}

fn format_combo_lua_expr(combo: &str, main_mod: Option<&String>) -> String {
    if let Some(mm) = main_mod {
        if combo == mm.as_str() {
            return "mainMod".to_string();
        }
        let prefix = format!("{} + ", mm);
        if let Some(rest) = combo.strip_prefix(&prefix) {
            return format!("mainMod .. \" + {}\"", escape_lua_string(rest));
        }
    }
    format!("\"{}\"", escape_lua_string(combo))
}

/// Substitui a combinação de teclas de um `hl.bind(...)` específico, mantendo o resto da linha.
pub fn set_bind_key(text: &str, line_idx: usize, combo: &str) -> Result<String, String> {
    let combo = normalize_combo(combo)?;
    let locals = parse_lua_local_strings(text);
    let expr = format_combo_lua_expr(&combo, locals.get("mainMod"));
    let mut out = String::with_capacity(text.len() + 8);
    let mut done = false;
    for (idx, raw_line) in text.split_inclusive('\n').enumerate() {
        if idx == line_idx {
            let (body, nl) = split_line_ending(raw_line);
            let pos = body
                .find("hl.bind(")
                .ok_or_else(|| "a linha selecionada não contém hl.bind(".to_string())?;
            if !body[..pos].trim().is_empty() {
                return Err("a linha selecionada não é um atalho simples de hl.bind".to_string());
            }
            let args_start = pos + "hl.bind(".len();
            let (a, b) = first_lua_arg_span(body, args_start)
                .ok_or_else(|| "não foi possível localizar a combinação na linha".to_string())?;
            out.push_str(&body[..a]);
            out.push_str(&expr);
            out.push_str(&body[b..]);
            out.push_str(nl);
            done = true;
        } else {
            out.push_str(raw_line);
        }
    }
    if !done {
        return Err(format!("linha {} não encontrada em binds.lua", line_idx + 1));
    }
    Ok(out)
}

/// Adiciona um novo atalho que executa um comando do shell.
pub fn add_bind(text: &str, combo: &str, command: &str) -> Result<String, String> {
    let combo = normalize_combo(combo)?;
    let command = command.trim();
    if command.is_empty() {
        return Err("informe o comando que o atalho deve executar".to_string());
    }
    if command.contains('\n') || command.contains('\r') {
        return Err("o comando deve ter apenas uma linha".to_string());
    }
    if command.contains('"') || command.contains('\\') {
        return Err("o comando não pode conter aspas duplas ou barra invertida".to_string());
    }
    if command.len() > 300 {
        return Err("comando muito longo".to_string());
    }
    let mut out = text.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    let marker = "-- Atalhos personalizados (Rice Settings)";
    if !out.contains(marker) {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(marker);
        out.push('\n');
    }
    out.push_str(&format!(
        "hl.bind(\"{}\", hl.dsp.exec_cmd(\"{}\"))\n",
        escape_lua_string(&combo),
        escape_lua_string(command)
    ));
    Ok(out)
}

/// Remove a linha de um atalho de binds.lua.
pub fn remove_bind(text: &str, line_idx: usize) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut done = false;
    for (idx, raw_line) in text.split_inclusive('\n').enumerate() {
        if idx == line_idx {
            if !raw_line.contains("hl.bind(") {
                return Err("a linha selecionada não é um atalho hl.bind".to_string());
            }
            done = true;
            continue;
        }
        out.push_str(raw_line);
    }
    if !done {
        return Err(format!("linha {} não encontrada em binds.lua", line_idx + 1));
    }
    // Se o atalho removido era o último da seção personalizada, remove também
    // o marcador para não deixar um cabeçalho vazio no arquivo.
    let marker = "-- Atalhos personalizados (Rice Settings)";
    let trimmed = out.trim_end();
    if let Some(prefix) = trimmed.strip_suffix(marker) {
        let mut cleaned = prefix.trim_end().to_string();
        if !cleaned.is_empty() && text.ends_with('\n') {
            cleaned.push('\n');
        }
        out = cleaned;
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Pastas de wallpapers
// ---------------------------------------------------------------------------

pub fn expand_tilde(input: &str, home: &Path) -> PathBuf {
    let input = input.trim();
    if input == "~" {
        home.to_path_buf()
    } else if let Some(rest) = input.strip_prefix("~/") {
        home.join(rest)
    } else {
        PathBuf::from(input)
    }
}

pub fn default_wallpaper_folders(home: &Path) -> Vec<PathBuf> {
    vec![home.join("Pictures")]
}

pub fn load_wallpaper_folders(file: &Path, home: &Path) -> Vec<PathBuf> {
    match fs::read_to_string(file) {
        Ok(text) => {
            let mut out = Vec::new();
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let path = expand_tilde(line, home);
                if !out.contains(&path) {
                    out.push(path);
                }
            }
            out
        }
        Err(_) => default_wallpaper_folders(home),
    }
}

pub fn save_wallpaper_folders(file: &Path, folders: &[PathBuf]) -> io::Result<()> {
    let mut content = String::from("# Pastas escaneadas pelo gerenciador de wallpapers (uma por linha)\n");
    for folder in folders {
        content.push_str(&folder.to_string_lossy());
        content.push('\n');
    }
    atomic_write(file, &content)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG_JS: &str = r#"// Config
var barHeight = 38;
var barBackgroundOpacity = 0.94;
var showClock = true;
var fontFamily = "Inter";
var sysPollScript = `
while :; do
  printf 'NET %s\n' "$st"
  sleep 8
done
`;
var workspaceCount = 5;
"#;

    #[test]
    fn parses_config_js_ignoring_scripts() {
        let vars = parse_config_js(CONFIG_JS);
        assert_eq!(vars.get("barHeight"), Some(&Scalar::Num(38.0)));
        assert_eq!(vars.get("barBackgroundOpacity"), Some(&Scalar::Num(0.94)));
        assert_eq!(vars.get("showClock"), Some(&Scalar::Bool(true)));
        assert_eq!(vars.get("fontFamily"), Some(&Scalar::Str("Inter".into())));
        assert_eq!(vars.get("workspaceCount"), Some(&Scalar::Num(5.0)));
        assert!(!vars.contains_key("st"));
    }

    #[test]
    fn edits_config_js_preserving_rest() {
        let edited = set_config_var(CONFIG_JS, "barHeight", &Scalar::Num(42.0)).unwrap();
        assert!(edited.contains("var barHeight = 42;"));
        let edited = set_config_var(&edited, "showClock", &Scalar::Bool(false)).unwrap();
        assert!(edited.contains("var showClock = false;"));
        let edited = set_config_var(&edited, "barBackgroundOpacity", &Scalar::Num(0.8)).unwrap();
        assert!(edited.contains("var barBackgroundOpacity = 0.8;"));
        assert!(edited.contains("while :; do"));
        assert!(edited.contains("var workspaceCount = 5;"));
        assert!(set_config_var(&edited, "naoExiste", &Scalar::Bool(true)).is_err());
    }

    const THEME_LUA: &str = r#"-- Tema
local T = {
    perf = "balanced",
    gaps_in = 5,
    gaps_out = 12,
    border_size = 2,
    rounding = 10,
    rounding_power = 2,
}
local profiles = {
    balanced = { blur_size = 4 },
}
"#;

    #[test]
    fn roundtrips_theme_lua() {
        let mut vals = parse_theme_lua(THEME_LUA);
        assert_eq!(vals.perf, "balanced");
        assert_eq!(vals.gaps_in, 5);
        assert_eq!(vals.rounding_power, 2.0);
        vals.perf = "eye_candy".into();
        vals.gaps_in = 8;
        vals.rounding_power = 2.5;
        let text = set_theme_lua(THEME_LUA, &vals).unwrap();
        assert!(text.contains("perf = \"eye_candy\""));
        assert!(text.contains("gaps_in = 8,"));
        assert!(text.contains("rounding_power = 2.5,"));
        assert!(text.contains("balanced = { blur_size = 4 }"));
        assert_eq!(parse_theme_lua(&text), vals);
        vals.perf = "invalido".into();
        assert!(set_theme_lua(THEME_LUA, &vals).is_err());
    }

    const GENERAL_LUA: &str = r#"-- General
hl.config({
    general = { gaps_in = 5 },
    input = {
        kb_layout = "br",
        kb_variant = "",
        kb_options = "",
        follow_mouse = 1,
        sensitivity = 0,
        touchpad = {
            natural_scroll = false,
        },
    },
    dwindle = {
        preserve_split = true,
    },
})
"#;

    #[test]
    fn roundtrips_general_lua() {
        let mut vals = parse_general_lua(GENERAL_LUA);
        assert_eq!(vals.kb_layout, "br");
        assert_eq!(vals.sensitivity, 0.0);
        vals.kb_layout = "us,br".into();
        vals.sensitivity = 0.25;
        let text = set_general_lua(GENERAL_LUA, &vals).unwrap();
        assert!(text.contains("kb_layout = \"us,br\""));
        assert!(text.contains("sensitivity = 0.25,"));
        assert!(text.contains("natural_scroll = false"));
        assert!(text.contains("preserve_split = true"));
        assert_eq!(parse_general_lua(&text), vals);
    }

    const PROGRAMS_LUA: &str = r#"-- Programas
local home = "/home/user"

return {
    terminal = "kitty",
    launcher = home .. "/.local/bin/rice/launcher",
  screenshot = home .. "/.local/bin/rice/screenshot",
    settings = home .. "/.local/bin/rice-settings",
}
"#;

    const BINDS_LUA: &str = r#"-- Atalhos de teclado.
local P = require("config.programs")
local mainMod = "SUPER"

-- Programas / janela
hl.bind(mainMod .. " + Return", hl.dsp.exec_cmd(P.terminal))
hl.bind(mainMod .. " + Q",      hl.dsp.window.close())
hl.bind(mainMod .. " + I",         hl.dsp.exec_cmd(P.settings))

-- Screenshots (região com slurp; editor swappy)
hl.bind("Print",             hl.dsp.exec_cmd(P.screenshot .. " region"))

-- Workspaces 1-10
for i = 1, 10 do
    local key = i % 10
    hl.bind(mainMod .. " + " .. key,         hl.dsp.focus({ workspace = i }))
end

-- Teclas multimídia
hl.bind("XF86AudioRaiseVolume", hl.dsp.exec_cmd("wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+"), { locked = true, repeating = true })
"#;

    #[test]
    fn parses_programs_lua() {
        let progs = parse_programs_lua(PROGRAMS_LUA);
        assert_eq!(progs.get("terminal").map(String::as_str), Some("kitty"));
        assert_eq!(
            progs.get("launcher").map(String::as_str),
            Some("/home/user/.local/bin/rice/launcher")
        );
        assert_eq!(
            progs.get("settings").map(String::as_str),
            Some("/home/user/.local/bin/rice-settings")
        );
    }

    #[test]
    fn parses_binds_lua() {
        let progs = parse_programs_lua(PROGRAMS_LUA);
        let binds = parse_binds_lua(BINDS_LUA, &progs);
        assert_eq!(binds.len(), 5, "{:#?}", binds);
        assert_eq!(binds[0].combo, "SUPER + Return");
        assert_eq!(binds[0].label, "Abrir terminal");
        assert_eq!(binds[0].detail, "kitty");
        assert_eq!(binds[1].combo, "SUPER + Q");
        assert_eq!(binds[1].label, "Fechar janela");
        assert_eq!(binds[2].combo, "SUPER + I");
        assert_eq!(binds[2].label, "Abrir Rice Settings");
        assert_eq!(binds[3].combo, "Print");
        assert_eq!(binds[3].label, "Screenshot da região");
        assert_eq!(binds[4].combo, "XF86AudioRaiseVolume");
        assert_eq!(binds[4].label, "Aumentar volume");
        assert_eq!(binds[0].section, "Programas / janela");
        assert_eq!(binds[4].section, "Teclas multimídia");
    }

    #[test]
    fn normalizes_and_splits_combos() {
        assert_eq!(normalize_combo("super + shift + w").unwrap(), "SUPER + SHIFT + W");
        assert_eq!(normalize_combo("mod4 + control + alt + f1").unwrap(), "SUPER + CTRL + ALT + F1");
        assert_eq!(normalize_combo("  Print ").unwrap(), "Print");
        assert_eq!(normalize_combo("SUPER + mouse:272").unwrap(), "SUPER + mouse:272");
        assert!(normalize_combo("").is_err());
        assert!(normalize_combo("SUPER +").is_err());
        assert!(normalize_combo("SUPER + A + B").is_err());
        assert!(normalize_combo("SUPER").is_err());
        assert!(normalize_combo("SUPER + a b").is_err());
        let (mods, key) = split_combo("SUPER + SHIFT + W");
        assert_eq!(mods, [true, false, false, true]);
        assert_eq!(key, "W");
        assert_eq!(combo_from_parts(mods, &key), "SUPER + SHIFT + W");
    }

    #[test]
    fn edits_bind_key_preserving_line() {
        let progs = parse_programs_lua(PROGRAMS_LUA);
        let binds = parse_binds_lua(BINDS_LUA, &progs);
        let edited = set_bind_key(BINDS_LUA, binds[2].line, "SUPER + ALT + I").unwrap();
        assert!(edited.contains("hl.bind(mainMod .. \" + ALT + I\","));
        assert!(edited.contains("hl.dsp.exec_cmd(P.settings))"));
        assert!(edited.contains("hl.bind(\"Print\",             hl.dsp.exec_cmd(P.screenshot .. \" region\"))"));
        let edited2 = set_bind_key(&edited, binds[3].line, "SUPER + F12").unwrap();
        assert!(edited2.contains("hl.bind(mainMod .. \" + F12\","));
        assert!(edited2.contains("hl.dsp.exec_cmd(P.screenshot .. \" region\"))"));
        let edited3 = set_bind_key(&edited2, binds[4].line, "F10").unwrap();
        assert!(edited3.contains("hl.bind(\"F10\","));
        assert!(edited3.contains("hl.dsp.exec_cmd(\"wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+\"), { locked = true, repeating = true })"));
        let binds_after = parse_binds_lua(&edited3, &progs);
        assert_eq!(binds_after[2].combo, "SUPER + ALT + I");
        assert_eq!(binds_after[3].combo, "SUPER + F12");
        assert_eq!(binds_after[4].combo, "F10");
        assert_eq!(binds_after[4].label, "Aumentar volume");
        assert!(set_bind_key(BINDS_LUA, 999, "SUPER + X").is_err());
        assert!(set_bind_key(BINDS_LUA, 0, "SUPER + X").is_err());
    }

    #[test]
    fn adds_and_removes_binds() {
        let progs = parse_programs_lua(PROGRAMS_LUA);
        let added = add_bind(BINDS_LUA, "SUPER + F5", "kitty btop").unwrap();
        assert!(added.contains("-- Atalhos personalizados (Rice Settings)"));
        let binds = parse_binds_lua(&added, &progs);
        assert_eq!(binds.len(), 6);
        assert_eq!(binds[5].combo, "SUPER + F5");
        assert_eq!(binds[5].label, "Executar comando");
        assert_eq!(binds[5].detail, "kitty btop");
        assert_eq!(binds[5].section, "Atalhos personalizados (Rice Settings)");
        let restored = remove_bind(&added, binds[5].line).unwrap();
        assert_eq!(restored, BINDS_LUA);
        let added2 = add_bind(&added, "SUPER + F6", "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle").unwrap();
        let binds2 = parse_binds_lua(&added2, &progs);
        assert_eq!(binds2.len(), 7);
        assert_eq!(binds2[6].label, "Silenciar áudio");
        // remove o atalho de screenshot (linha original)
        let removed = remove_bind(&added2, binds2[3].line).unwrap();
        let binds3 = parse_binds_lua(&removed, &progs);
        assert_eq!(binds3.len(), 6);
        assert!(binds3.iter().all(|b| b.label != "Screenshot da região"));
        assert!(add_bind(BINDS_LUA, "SUPER + F5", "").is_err());
        assert!(add_bind(BINDS_LUA, "SUPER + F5", "echo \"oi\"").is_err());
        assert!(remove_bind(BINDS_LUA, 0).is_err());
    }

    #[test]
    fn reads_numbers_from_theme_js_via_theme_module() {
        // apenas garante que format_number não gera lixo
        assert_eq!(format_number(0.94), "0.94");
        assert_eq!(format_number(5.0), "5");
        assert_eq!(format_number(0.0500), "0.05");
    }

    const MONITORS_LUA: &str = r#"-- Monitor principal.
-- O nome real (HDMI-A-1) é preenchido pelo Hyprland com output = "".
hl.monitor({
    output   = "",
    mode     = "1920x1080@74.97",
    position = "auto",
    scale    = 1,
})
"#;

    #[test]
    fn parses_and_edits_monitors_lua() {
        let rules = parse_monitors_lua(MONITORS_LUA);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].output, "");
        assert_eq!(rules[0].mode, "1920x1080@74.97");
        assert_eq!(rules[0].position, "auto");
        assert_eq!(rules[0].scale, "1");
        assert_eq!((rules[0].start_line, rules[0].end_line), (2, 7));

        let edited = set_monitor_mode(MONITORS_LUA, "HDMI-A-1", "2560x1440@144", true).unwrap();
        assert!(edited.contains("mode     = \"2560x1440@144\""));
        assert!(edited.contains("output   = \"\""));
        assert!(edited.contains("-- Monitor principal."));
        assert_eq!(parse_monitors_lua(&edited)[0].mode, "2560x1440@144");
        assert_eq!(monitor_rule_mode(&parse_monitors_lua(&edited), "HDMI-A-1"), Some("2560x1440@144"));

        // Regra específica tem prioridade sobre a regra fallback.
        let specific = r#"-- dois monitores
hl.monitor({
    output   = "HDMI-A-1",
    mode     = "1920x1080@74.97",
    position = "0x0",
    scale    = 1,
})
hl.monitor({ output = "", mode = "preferred", position = "auto", scale = 1 })
"#;
        let rules = parse_monitors_lua(specific);
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].mode, "1920x1080@74.97");
        assert_eq!(rules[1].output, "");
        let edited = set_monitor_mode(specific, "HDMI-A-1", "1280x720@60", true).unwrap();
        assert!(edited.contains("mode     = \"1280x720@60\""));
        assert!(edited.contains("hl.monitor({ output = \"\", mode = \"preferred\""));
        assert_eq!(parse_monitors_lua(&edited)[0].mode, "1280x720@60");
        assert_eq!(parse_monitors_lua(&edited)[1].mode, "preferred");

        // Vários monitores e só a regra fallback: adiciona regra específica.
        let added = set_monitor_mode(MONITORS_LUA, "DP-1", "2560x1440@165", false).unwrap();
        assert_eq!(added.matches("hl.monitor(").count(), 2);
        assert!(added.contains("output   = \"DP-1\""));
        assert!(added.contains("mode     = \"2560x1440@165\""));
        let rules = parse_monitors_lua(&added);
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[1].output, "DP-1");
        assert_eq!(rules[1].mode, "2560x1440@165");
        assert_eq!(monitor_rule_mode(&rules, "DP-1"), Some("2560x1440@165"));
        assert_eq!(monitor_rule_mode(&rules, "eDP-1"), Some("1920x1080@74.97"));
        assert_eq!(monitor_rule_mode(&rules, "HDMI-A-1"), Some("1920x1080@74.97"));

        // Bloco sem o campo mode (modo padrão = preferred) recebe o campo.
        let no_mode = "hl.monitor({\n    output = \"DP-2\",\n    position = \"auto\",\n})\n";
        assert_eq!(parse_monitors_lua(no_mode)[0].mode, "preferred");
        let with_mode = set_monitor_mode(no_mode, "DP-2", "preferred", true).unwrap();
        assert_eq!(parse_monitors_lua(&with_mode)[0].mode, "preferred");
        let with_mode = set_monitor_mode(no_mode, "DP-2", "3840x2160@60", true).unwrap();
        assert!(with_mode.contains("    mode = \"3840x2160@60\",\n"));
        assert_eq!(parse_monitors_lua(&with_mode)[0].mode, "3840x2160@60");
        assert_eq!(parse_monitors_lua(&with_mode)[0].position, "auto");

        // Bloco em uma linha só sem mode.
        let inline = "hl.monitor({ output = \"DP-3\", scale = 1 })\n";
        let inline2 = set_monitor_mode(inline, "DP-3", "highrr", true).unwrap();
        assert_eq!(parse_monitors_lua(&inline2)[0].mode, "highrr");
        assert_eq!(parse_monitors_lua(&inline2)[0].scale, "1");

        // Campos inválidos / maliciosos.
        assert!(set_monitor_mode(MONITORS_LUA, "HDMI-A-1", "1920x1080@60\"", true).is_err());
        assert!(set_monitor_mode(MONITORS_LUA, "HDMI-A-1", "1920x1080@60\n)", true).is_err());
        assert!(set_monitor_mode(MONITORS_LUA, "", "preferred", true).is_err());
        assert!(set_monitor_mode("", "HDMI-A-1", "preferred", true).is_ok());
    }

    #[test]
    fn parses_and_edits_hypridle() {
        let original = r#"general {
    lock_cmd = pidof hyprlock || hyprlock
    before_sleep_cmd = loginctl lock-session
    after_sleep_cmd = hyprctl dispatch 'hl.dsp.dpms({action = "on"})'
}

listener {
    timeout = 300
    on-timeout = loginctl lock-session
}

listener {
    timeout = 330
    on-timeout = hyprctl dispatch 'hl.dsp.dpms({action = "off"})'
    on-resume = hyprctl dispatch 'hl.dsp.dpms({action = "on"})'
}

listener {
    timeout = 900
    on-timeout = ~/.config/scripts/meu-script.sh
}
"#;
        let vals = parse_hypridle(original);
        assert!(vals.lock_enabled && vals.lock_timeout == 300);
        assert!(vals.dpms_enabled && vals.dpms_timeout == 330);
        assert!(!vals.dim_enabled);
        assert!(!vals.suspend_enabled);

        // Ativa tudo, desliga o DPMS e altera tempos; listener personalizado fica.
        let mut new_vals = vals.clone();
        new_vals.dim_enabled = true;
        new_vals.dim_timeout = 120;
        new_vals.dim_brightness = 15;
        new_vals.lock_timeout = 420;
        new_vals.dpms_enabled = false;
        new_vals.suspend_enabled = true;
        new_vals.suspend_timeout = 1800;
        let edited = set_hypridle(original, &new_vals).unwrap();
        assert!(edited.contains("timeout = 420\n    on-timeout = loginctl lock-session"));
        assert!(edited.contains("brightnessctl -s set 15%"));
        assert!(edited.contains("on-timeout = systemctl suspend"));
        assert!(edited.contains("~/.config/scripts/meu-script.sh"));
        assert!(edited.contains("# listener {\n#     timeout = 330"));
        let reparsed = parse_hypridle(&edited);
        assert_eq!(reparsed, new_vals);
        // Idempotente
        assert_eq!(set_hypridle(&edited, &new_vals).unwrap(), edited);

        // Tudo desligado continua tudo desligado após reler.
        let mut off = new_vals.clone();
        off.dim_enabled = false;
        off.lock_enabled = false;
        off.dpms_enabled = false;
        off.suspend_enabled = false;
        let text_off = set_hypridle(&edited, &off).unwrap();
        assert_eq!(parse_hypridle(&text_off), off);
        for managed_cmd in [
            "on-timeout = loginctl lock-session",
            "on-timeout = hyprctl dispatch 'hl.dsp.dpms",
            "on-timeout = systemctl suspend",
            "on-timeout = brightnessctl",
        ] {
            assert!(
                !text_off.lines().any(|l| l.trim_start().starts_with(managed_cmd)),
                "listener gerenciado ainda ativo: {managed_cmd}"
            );
        }
        assert!(text_off.contains("~/.config/scripts/meu-script.sh"));

        // Arquivo vazio ganha bloco general padrão e valores padrão (tudo desligado ao reler vazio).
        let empty = parse_hypridle("");
        assert!(!empty.lock_enabled && !empty.dpms_enabled && !empty.dim_enabled && !empty.suspend_enabled);
        let fresh = set_hypridle("", &HyprIdleValues::default()).unwrap();
        assert!(fresh.contains("general {"));
        assert!(fresh.contains("lock_cmd = pidof hyprlock || hyprlock"));
        let re_fresh = parse_hypridle(&fresh);
        assert!(re_fresh.lock_enabled && re_fresh.dpms_enabled);
        assert!(!re_fresh.dim_enabled && !re_fresh.suspend_enabled);

        // Valores inválidos.
        let mut bad = new_vals.clone();
        bad.dim_brightness = 0;
        assert!(set_hypridle(original, &bad).is_err());
        let mut bad = new_vals.clone();
        bad.lock_timeout = 0;
        assert!(set_hypridle(original, &bad).is_err());
        let mut bad = new_vals.clone();
        bad.suspend_timeout = 999_999;
        assert!(set_hypridle(original, &bad).is_err());
        let mut bad = new_vals.clone();
        bad.lock_timeout = 10;
        assert!(set_hypridle(original, &bad).is_err());
        let mut bad = new_vals.clone();
        bad.dim_brightness = 101;
        assert!(set_hypridle(original, &bad).is_err());
    }

    #[test]
    fn hypridle_preserves_custom_listeners_and_directives() {
        let text = r#"source = ./extra.conf

general
{
    lock_cmd = pidof hyprlock || hyprlock
}

listener {
    timeout = 300 # 5 min
    on-timeout = loginctl lock-session # bloquear
}

listener {
    timeout = 330
    on-timeout = hyprctl dispatch 'hl.dsp.dpms({action = "off"})'
    on-resume = hyprctl dispatch 'hl.dsp.dpms({action = "on"})'
}

listener {
    timeout = 120
    on-timeout = notify-send "aviso #1" && hyprctl dispatch dpms off
}

listener
{
    timeout = 900
    on-timeout = loginctl lock-session && notify-send "bloqueado"
}

listener {
    timeout = 5
    on-timeout = systemctl suspend
}
"#;
        let vals = parse_hypridle(text);
        // Listeners personalizados (com dpms/lock-session junto de outros comandos)
        // não são confundidos com os gerenciados.
        assert!(vals.lock_enabled && vals.lock_timeout == 300);
        assert!(vals.dpms_enabled && vals.dpms_timeout == 330);
        assert!(vals.suspend_enabled && vals.suspend_timeout == 60, "timeout mínimo clampado");
        assert!(!vals.dim_enabled);

        let edited = set_hypridle(text, &vals).unwrap();
        assert!(edited.contains("source = ./extra.conf"), "diretiva preservada");
        assert!(edited.contains("notify-send \"aviso #1\" && hyprctl dispatch dpms off"));
        assert!(edited.contains("listener\n{\n    timeout = 900"), "bloco com chave na linha seguinte preservado");
        assert!(edited.contains("timeout = 300\n    on-timeout = loginctl lock-session"));
        assert!(edited.contains("timeout = 60\n    on-timeout = systemctl suspend"));
        // Reaplicar é idempotente (comentários inline não duplicam os blocos).
        let again = set_hypridle(&edited, &parse_hypridle(&edited)).unwrap();
        assert_eq!(again, edited);
    }

}
