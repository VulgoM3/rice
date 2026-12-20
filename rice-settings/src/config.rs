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
    pub binds_lua: PathBuf,
    pub programs_lua: PathBuf,
    pub colors_lua: PathBuf,
    pub quickshell_dir: PathBuf,
    pub config_js: PathBuf,
    pub theme_js: PathBuf,
    pub theme_script: PathBuf,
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
            binds_lua: hypr_config_dir.join("binds.lua"),
            programs_lua: hypr_config_dir.join("programs.lua"),
            colors_lua: hypr_config_dir.join("colors.lua"),
            config_js: quickshell_dir.join("Config.js"),
            theme_js: quickshell_dir.join("Theme.js"),
            theme_script: home.join(".local/bin/rice/theme"),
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
    let tmp = path.with_file_name(format!(".{}.tmp-rice-settings", file_name));
    fs::write(&tmp, content)?;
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

}
