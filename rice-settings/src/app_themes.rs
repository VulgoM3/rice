//! Catálogo e estado dos temas individuais dos aplicativos do rice
//! (Waybar, wofi, kitty, btop, fastfetch, Starship, fzf, hyprlock, GTK e Qt).
//!
//! O catálogo em `~/.config/rice/app-themes.json` lista os presets de cores e
//! os apps/templates; o estado em `~/.local/state/rice/app-themes.json` guarda
//! só os apps que saíram do Material You (chave = id do app, valor = id do tema).

use eframe::egui::Color32;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

pub const MATERIAL: &str = "material";

const EMBEDDED_CATALOG: &str = include_str!("../../config/rice/app-themes.json");

#[derive(Clone, Debug)]
pub struct AppTheme {
    pub id: String,
    pub name: String,
    pub desc: String,
    /// "auto" (Material You), "dark" ou "light".
    pub mode: String,
    /// [surface_container, primary, secondary, tertiary, error, surface_container_highest]
    pub swatches: [Color32; 6],
}

impl AppTheme {
    pub fn is_material(&self) -> bool {
        self.id == MATERIAL
    }

    pub fn mode_label(&self) -> &'static str {
        match self.mode.as_str() {
            "dark" => "escuro",
            "light" => "claro",
            _ => "segue o wallpaper",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ThemedApp {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub icon: String,
    pub outputs: Vec<String>,
    pub reload: String,
}

#[derive(Clone, Debug, Default)]
pub struct AppThemeCatalog {
    pub themes: Vec<AppTheme>,
    pub apps: Vec<ThemedApp>,
}

impl AppThemeCatalog {
    pub fn theme(&self, id: &str) -> Option<&AppTheme> {
        self.themes.iter().find(|t| t.id == id)
    }

    pub fn app(&self, id: &str) -> Option<&ThemedApp> {
        self.apps.iter().find(|a| a.id == id)
    }
}

fn parse_hex(s: &str) -> Option<Color32> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

fn theme_color(colors: &Value, role: &str) -> Color32 {
    colors
        .get(role)
        .and_then(|v| v.as_str())
        .and_then(parse_hex)
        .unwrap_or(Color32::from_rgb(60, 60, 60))
}

fn str_field(obj: &Value, key: &str) -> String {
    obj.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string()
}

fn parse_catalog(json: &str) -> Result<AppThemeCatalog, String> {
    let root: Value = serde_json::from_str(json).map_err(|e| format!("JSON inválido: {e}"))?;
    let mut themes = Vec::new();
    for t in root
        .get("themes")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
    {
        let id = str_field(t, "id");
        if id.is_empty() {
            continue;
        }
        let colors = t.get("colors").unwrap_or(&Value::Null);
        let mode = match str_field(t, "mode").as_str() {
            "dark" => "dark",
            "light" => "light",
            _ => "auto",
        };
        themes.push(AppTheme {
            id,
            name: str_field(t, "name"),
            desc: str_field(t, "desc"),
            mode: mode.to_string(),
            swatches: [
                theme_color(colors, "surface_container"),
                theme_color(colors, "primary"),
                theme_color(colors, "secondary"),
                theme_color(colors, "tertiary"),
                theme_color(colors, "error"),
                theme_color(colors, "surface_container_highest"),
            ],
        });
    }
    let mut apps = Vec::new();
    for a in root
        .get("apps")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
    {
        let id = str_field(a, "id");
        if id.is_empty() {
            continue;
        }
        let outputs = a
            .get("outputs")
            .and_then(|v| v.as_array())
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect();
        apps.push(ThemedApp {
            id,
            name: str_field(a, "name"),
            desc: str_field(a, "desc"),
            icon: str_field(a, "icon"),
            outputs,
            reload: str_field(a, "reload"),
        });
    }
    if themes.is_empty() || apps.is_empty() {
        return Err("catálogo sem temas ou apps".to_string());
    }
    Ok(AppThemeCatalog { themes, apps })
}

/// Lê o catálogo instalado; se ainda não existir, usa a cópia embutida no binário.
pub fn load_catalog(path: &Path) -> AppThemeCatalog {
    if let Ok(text) = fs::read_to_string(path) {
        if let Ok(catalog) = parse_catalog(&text) {
            return catalog;
        }
    }
    parse_catalog(EMBEDDED_CATALOG).unwrap_or_default()
}

/// Lê só os overrides válidos (apps desconhecidos ou tema "material" são ignorados).
pub fn load_state(path: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Ok(text) = fs::read_to_string(path) else {
        return out;
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return out;
    };
    let Some(obj) = value.as_object() else {
        return out;
    };
    for (app, theme) in obj {
        if let Some(theme) = theme.as_str() {
            if !theme.is_empty() && theme != MATERIAL {
                out.insert(app.clone(), theme.to_string());
            }
        }
    }
    out
}

/// Mantém só os pares que existem no catálogo atual (para quando o app carrega
/// um catálogo e um estado possivelmente editados por fora).
pub fn sanitize_state(
    catalog: &AppThemeCatalog,
    state: BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let app_ids: HashSet<&str> = catalog.apps.iter().map(|a| a.id.as_str()).collect();
    let theme_ids: HashSet<&str> = catalog.themes.iter().map(|t| t.id.as_str()).collect();
    state
        .into_iter()
        .filter(|(a, t)| app_ids.contains(a.as_str()) && theme_ids.contains(t.as_str()) && t != MATERIAL)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_catalog_has_material_and_presets() {
        let cat = parse_catalog(EMBEDDED_CATALOG).expect("catálogo embutido válido");
        assert!(cat.themes.len() >= 10);
        assert_eq!(cat.apps.len(), 10);
        assert!(cat.theme(MATERIAL).is_some());
        for app in &cat.apps {
            assert!(!app.outputs.is_empty(), "app sem saída: {}", app.id);
        }
        for theme in &cat.themes {
            if !theme.is_material() {
                assert!(theme.mode == "dark" || theme.mode == "light");
            }
        }
    }

    #[test]
    fn parse_hex_and_state_filter() {
        assert_eq!(parse_hex("#cba6f7"), Some(Color32::from_rgb(0xcb, 0xa6, 0xf7)));
        assert_eq!(parse_hex("inválido"), None);
        let cat = parse_catalog(EMBEDDED_CATALOG).unwrap();
        let mut state = BTreeMap::new();
        state.insert("waybar".to_string(), "catppuccin-mocha".to_string());
        state.insert("wofi".to_string(), MATERIAL.to_string());
        state.insert("inexistente".to_string(), "nord".to_string());
        state.insert("kitty".to_string(), "tema-inexistente".to_string());
        let clean = sanitize_state(&cat, state);
        assert_eq!(clean.len(), 1);
        assert_eq!(clean.get("waybar").map(String::as_str), Some("catppuccin-mocha"));
    }
}
