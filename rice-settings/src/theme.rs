//! Tema do rice: estado (wallpaper/modo/esquema) e paleta Material You gerada
//! pelo matugen em `Theme.js`.

use eframe::egui::Color32;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Dark,
    Light,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Dark => "dark",
            Mode::Light => "light",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Mode::Dark => "Escuro",
            Mode::Light => "Claro",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim() {
            "dark" => Some(Mode::Dark),
            "light" => Some(Mode::Light),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThemeState {
    pub wallpaper: PathBuf,
    pub mode: Mode,
    pub scheme: String,
}

impl ThemeState {
    pub fn load(state_file: &Path, current_link: &Path) -> Self {
        if let Ok(text) = std::fs::read_to_string(state_file) {
            if let Some(st) = parse_theme_env(&text) {
                return st;
            }
        }
        let wallpaper = std::fs::read_link(current_link).unwrap_or_else(|_| {
            current_link
                .parent()
                .map(|p| p.join("current-wallpaper"))
                .unwrap_or_default()
        });
        Self {
            wallpaper,
            mode: Mode::Dark,
            scheme: "scheme-vibrant".to_string(),
        }
    }
}

/// Lê o `theme.env` escrito por `~/.local/bin/rice/theme` (formato KEY=valor com %q do bash).
pub fn parse_theme_env(text: &str) -> Option<ThemeState> {
    let mut wallpaper: Option<PathBuf> = None;
    let mut mode: Option<Mode> = None;
    let mut scheme: Option<String> = None;

    for line in text.lines() {
        let Some((key, raw)) = line.split_once('=') else {
            continue;
        };
        let val = parse_shell_value(raw.trim());
        match key.trim() {
            "WALLPAPER" => wallpaper = Some(PathBuf::from(val)),
            "MODE" => mode = Mode::from_str(&val),
            "SCHEME" => scheme = Some(val),
            _ => {}
        }
    }

    Some(ThemeState {
        wallpaper: wallpaper?,
        mode: mode.unwrap_or(Mode::Dark),
        scheme: scheme.unwrap_or_else(|| "scheme-vibrant".to_string()),
    })
}

/// Decodifica valores gerados por `printf '%q'`/aspas simples/barra invertida.
fn parse_shell_value(raw: &str) -> String {
    let raw = raw.trim();
    if raw.starts_with('\'') && raw.ends_with('\'') && raw.len() >= 2 {
        return raw[1..raw.len() - 1].replace("'\\''", "'");
    }
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.next() {
                out.push(next);
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[derive(Clone, Copy, Debug)]
pub struct SchemeInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
}

pub const SCHEMES: &[SchemeInfo] = &[
    SchemeInfo {
        id: "scheme-vibrant",
        name: "Vibrante",
        desc: "Cores vivas e saturadas (padrão)",
    },
    SchemeInfo {
        id: "scheme-tonal-spot",
        name: "Tonal Spot",
        desc: "Equilibrado e suave, estilo Material clássico",
    },
    SchemeInfo {
        id: "scheme-content",
        name: "Conteúdo",
        desc: "Baseado nas cores reais do wallpaper",
    },
    SchemeInfo {
        id: "scheme-expressive",
        name: "Expressivo",
        desc: "Tons ousados e contrastados",
    },
    SchemeInfo {
        id: "scheme-fidelity",
        name: "Fidelidade",
        desc: "Fiel às cores originais da imagem",
    },
    SchemeInfo {
        id: "scheme-neutral",
        name: "Neutro",
        desc: "Quase acinzentado e discreto",
    },
    SchemeInfo {
        id: "scheme-rainbow",
        name: "Arco-íris",
        desc: "Muitos matizes diferentes",
    },
    SchemeInfo {
        id: "scheme-fruit-salad",
        name: "Fruit Salad",
        desc: "Cores alegres e variadas",
    },
    SchemeInfo {
        id: "scheme-monochrome",
        name: "Monocromático",
        desc: "Tons de uma única cor",
    },
    SchemeInfo {
        id: "scheme-smart",
        name: "Smart",
        desc: "Ajusta o contraste automaticamente",
    },
];

pub fn scheme_name(id: &str) -> &'static str {
    SCHEMES
        .iter()
        .find(|s| s.id == id)
        .map(|s| s.name)
        .unwrap_or("Personalizado")
}

pub fn hex_color(hex: &str) -> Option<Color32> {
    let h = hex.trim().trim_start_matches('#');
    if h.len() < 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

pub fn with_alpha(color: Color32, alpha: f32) -> Color32 {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn hex_of(color: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b())
}

/// Paleta de papéis Material You usados pela interface.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub mode: Mode,
    pub primary: Color32,
    pub on_primary: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    pub secondary: Color32,
    pub on_secondary: Color32,
    pub secondary_container: Color32,
    pub on_secondary_container: Color32,
    pub tertiary: Color32,
    pub on_tertiary: Color32,
    pub tertiary_container: Color32,
    pub on_tertiary_container: Color32,
    pub error: Color32,
    pub on_error: Color32,
    pub error_container: Color32,
    pub on_error_container: Color32,
    pub surface: Color32,
    pub on_surface: Color32,
    pub surface_variant: Color32,
    pub on_surface_variant: Color32,
    pub outline: Color32,
    pub outline_variant: Color32,
    pub scrim: Color32,
    pub inverse_surface: Color32,
    pub inverse_on_surface: Color32,
    pub inverse_primary: Color32,
    pub surface_container_lowest: Color32,
    pub surface_container_low: Color32,
    pub surface_container: Color32,
    pub surface_container_high: Color32,
    pub surface_container_highest: Color32,
}

impl Palette {
    pub fn fallback() -> Self {
        Self {
            mode: Mode::Dark,
            primary: Color32::from_rgb(0xc5, 0xc0, 0xff),
            on_primary: Color32::from_rgb(0x25, 0x00, 0xa1),
            primary_container: Color32::from_rgb(0x38, 0x00, 0xe0),
            on_primary_container: Color32::from_rgb(0xe4, 0xdf, 0xff),
            secondary: Color32::from_rgb(0xd0, 0xbf, 0xe7),
            on_secondary: Color32::from_rgb(0x37, 0x2b, 0x4a),
            secondary_container: Color32::from_rgb(0x4e, 0x41, 0x62),
            on_secondary_container: Color32::from_rgb(0xec, 0xdc, 0xff),
            tertiary: Color32::from_rgb(0xe0, 0xb9, 0xed),
            on_tertiary: Color32::from_rgb(0x42, 0x24, 0x4f),
            tertiary_container: Color32::from_rgb(0x5a, 0x3b, 0x67),
            on_tertiary_container: Color32::from_rgb(0xf7, 0xd8, 0xff),
            error: Color32::from_rgb(0xff, 0xb4, 0xab),
            on_error: Color32::from_rgb(0x69, 0x00, 0x05),
            error_container: Color32::from_rgb(0x93, 0x00, 0x0a),
            on_error_container: Color32::from_rgb(0xff, 0xda, 0xd6),
            surface: Color32::from_rgb(0x13, 0x12, 0x1c),
            on_surface: Color32::from_rgb(0xe5, 0xe0, 0xef),
            surface_variant: Color32::from_rgb(0x47, 0x45, 0x51),
            on_surface_variant: Color32::from_rgb(0xc8, 0xc4, 0xd3),
            outline: Color32::from_rgb(0x92, 0x8f, 0x9c),
            outline_variant: Color32::from_rgb(0x47, 0x45, 0x51),
            scrim: Color32::from_rgb(0x00, 0x00, 0x00),
            inverse_surface: Color32::from_rgb(0xe5, 0xe0, 0xef),
            inverse_on_surface: Color32::from_rgb(0x30, 0x2f, 0x3a),
            inverse_primary: Color32::from_rgb(0x50, 0x32, 0xff),
            surface_container_lowest: Color32::from_rgb(0x0e, 0x0d, 0x17),
            surface_container_low: Color32::from_rgb(0x1b, 0x1a, 0x25),
            surface_container: Color32::from_rgb(0x1f, 0x1e, 0x29),
            surface_container_high: Color32::from_rgb(0x2a, 0x29, 0x34),
            surface_container_highest: Color32::from_rgb(0x35, 0x33, 0x3f),
        }
    }

    pub fn load(theme_js: &Path) -> Self {
        match std::fs::read_to_string(theme_js) {
            Ok(text) => Self::from_js(&text).unwrap_or_else(Self::fallback),
            Err(_) => Self::fallback(),
        }
    }

    pub fn from_js(text: &str) -> Option<Self> {
        let vars = parse_js_vars(text);
        if vars.is_empty() {
            return None;
        }
        let f = Self::fallback();
        let get = |name: &str, default: Color32| -> Color32 {
            vars.get(name)
                .and_then(|v| hex_color(v))
                .unwrap_or(default)
        };
        let mode = match vars.get("mode").map(|s| s.as_str()) {
            Some("light") => Mode::Light,
            Some("dark") => Mode::Dark,
            _ => match vars.get("isDark").map(|s| s.as_str()) {
                Some("false") => Mode::Light,
                _ => Mode::Dark,
            },
        };
        Some(Self {
            mode,
            primary: get("primary", f.primary),
            on_primary: get("onPrimary", f.on_primary),
            primary_container: get("primaryContainer", f.primary_container),
            on_primary_container: get("onPrimaryContainer", f.on_primary_container),
            secondary: get("secondary", f.secondary),
            on_secondary: get("onSecondary", f.on_secondary),
            secondary_container: get("secondaryContainer", f.secondary_container),
            on_secondary_container: get("onSecondaryContainer", f.on_secondary_container),
            tertiary: get("tertiary", f.tertiary),
            on_tertiary: get("onTertiary", f.on_tertiary),
            tertiary_container: get("tertiaryContainer", f.tertiary_container),
            on_tertiary_container: get("onTertiaryContainer", f.on_tertiary_container),
            error: get("error", f.error),
            on_error: get("onError", f.on_error),
            error_container: get("errorContainer", f.error_container),
            on_error_container: get("onErrorContainer", f.on_error_container),
            surface: get("surface", f.surface),
            on_surface: get("onSurface", f.on_surface),
            surface_variant: get("surfaceVariant", f.surface_variant),
            on_surface_variant: get("onSurfaceVariant", f.on_surface_variant),
            outline: get("outline", f.outline),
            outline_variant: get("outlineVariant", f.outline_variant),
            scrim: get("scrim", f.scrim),
            inverse_surface: get("inverseSurface", f.inverse_surface),
            inverse_on_surface: get("inverseOnSurface", f.inverse_on_surface),
            inverse_primary: get("inversePrimary", f.inverse_primary),
            surface_container_lowest: get("surfaceContainerLowest", f.surface_container_lowest),
            surface_container_low: get("surfaceContainerLow", f.surface_container_low),
            surface_container: get("surfaceContainer", f.surface_container),
            surface_container_high: get("surfaceContainerHigh", f.surface_container_high),
            surface_container_highest: get("surfaceContainerHighest", f.surface_container_highest),
        })
    }

    /// Pares (rótulo, cor) para a grade de amostras da paleta.
    pub fn swatches(&self) -> Vec<(&'static str, Color32)> {
        vec![
            ("Primary", self.primary),
            ("Primary Container", self.primary_container),
            ("Secondary", self.secondary),
            ("Secondary Container", self.secondary_container),
            ("Tertiary", self.tertiary),
            ("Tertiary Container", self.tertiary_container),
            ("Surface", self.surface),
            ("Container", self.surface_container_high),
            ("Container High", self.surface_container_highest),
            ("Outline", self.outline),
            ("Error", self.error),
            ("Error Container", self.error_container),
        ]
    }
}

/// Lê atribuições `var nome = "valor";` de um arquivo JS simples (Theme.js).
fn parse_js_vars(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("var ") else {
            continue;
        };
        let Some((key, value)) = rest.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_end_matches(';').trim();
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(value);
        map.insert(key.trim().to_string(), value.to_string());
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_theme_env() {
        let st = parse_theme_env(
            "WALLPAPER=/home/vulgom3/Pictures/wallpaper.png\nMODE=light\nSCHEME=scheme-expressive\n",
        )
        .unwrap();
        assert_eq!(st.wallpaper, PathBuf::from("/home/vulgom3/Pictures/wallpaper.png"));
        assert_eq!(st.mode, Mode::Light);
        assert_eq!(st.scheme, "scheme-expressive");
    }

    #[test]
    fn parses_shell_escaped_path() {
        let st = parse_theme_env("WALLPAPER=/home/user/my\\ wallpapers/foto.png\nMODE=dark\nSCHEME=scheme-vibrant\n").unwrap();
        assert_eq!(st.wallpaper, PathBuf::from("/home/user/my wallpapers/foto.png"));
    }

    #[test]
    fn parses_palette_from_theme_js() {
        let js = "var mode = \"light\";\nvar primary = \"#112233\";\nvar surface = \"#fafafa\";\n";
        let p = Palette::from_js(js).unwrap();
        assert_eq!(p.mode, Mode::Light);
        assert_eq!(p.primary, Color32::from_rgb(0x11, 0x22, 0x33));
        assert_eq!(p.surface, Color32::from_rgb(0xfa, 0xfa, 0xfa));
    }
}
