//! Página de temas individuais dos aplicativos do rice (Waybar, wofi, kitty,
//! btop, fastfetch, Starship, fzf, hyprlock, GTK 3/4 e Qt6CT).

use crate::app::{App, Page};
use crate::app_themes::{AppTheme, MATERIAL};
use crate::pages::page_title;
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, icons};
use eframe::egui::{
    self, Align, Align2, Color32, ComboBox, CornerRadius, Label, Layout, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

fn app_icon(icon: &str) -> &'static str {
    match icon {
        "shell" => icons::SHELL,
        "search" => icons::SEARCH,
        "script" => icons::SCRIPT,
        "memory" => icons::MEMORY,
        "spark" => icons::SPARK,
        "rocket" => icons::ROCKET,
        "tune" => icons::TUNE,
        "lock" => icons::LOCK,
        "layers" => icons::LAYERS,
        "grid" => icons::GRID,
        _ => icons::PALETTE,
    }
}

fn swatches_for(theme: &AppTheme, p: &Palette) -> [Color32; 6] {
    if theme.is_material() {
        [
            p.surface_container,
            p.primary,
            p.secondary,
            p.tertiary,
            p.error,
            p.surface_container_highest,
        ]
    } else {
        theme.swatches
    }
}

fn draw_swatches(ui: &mut Ui, p: &Palette, colors: &[Color32], size: f32) {
    let radius = CornerRadius::same((size * 0.28).round().clamp(2.0, 8.0) as u8);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = (size * 0.22).max(2.0);
        for &color in colors {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
            ui.painter().rect_filled(rect, radius, color);
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, with_alpha(p.outline_variant, 0.45)),
                StrokeKind::Inside,
            );
        }
    });
}

fn theme_option_label(theme: &AppTheme) -> String {
    if theme.is_material() {
        format!("{} — segue o wallpaper", theme.name)
    } else {
        format!("{} — {}", theme.name, theme.mode_label())
    }
}

pub fn draw(app: &mut App, ui: &mut Ui, p: &Palette) {
    page_title(ui, p, Page::AppThemes.title(), Page::AppThemes.subtitle());

    let themes = app.app_themes.themes.clone();
    let apps = app.app_themes.apps.clone();
    let state = app.app_theme_state.clone();
    let busy = app.app_theme_busy.clone();

    if themes.is_empty() || apps.is_empty() {
        widgets::card(ui, p, |ui| {
            widgets::card_header(
                ui,
                p,
                Some(icons::ALERT),
                "Catálogo de temas indisponível",
                Some("Não foi possível carregar ~/.config/rice/app-themes.json. Reinstale o rice (install.sh) para recuperar os presets e templates."),
            );
        });
        return;
    }

    if !themes.iter().any(|t| t.id == app.app_theme_bulk) {
        app.app_theme_bulk = MATERIAL.to_string();
    }
    let mut bulk_choice = app.app_theme_bulk.clone();
    let mut bulk_theme = themes
        .iter()
        .find(|t| t.id == bulk_choice)
        .cloned()
        .unwrap_or_else(|| themes[0].clone());
    let custom_count = apps
        .iter()
        .filter(|a| {
            state
                .get(&a.id)
                .map(|t| t != MATERIAL)
                .unwrap_or(false)
        })
        .count();
    let busy_here = busy.is_some();
    let busy_label = match &busy {
        Some(target) if target == "*" => "Aplicando tema em todos os apps…".to_string(),
        Some(target) => {
            let name = apps
                .iter()
                .find(|a| &a.id == target)
                .map(|a| a.name.clone())
                .unwrap_or_else(|| target.clone());
            format!("Aplicando tema em {}…", name)
        }
        None => String::new(),
    };
    let mut action_app: Option<(String, String)> = None;
    let mut action_all: Option<String> = None;

    // ----- Tema para todos -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::THEME),
            "Tema para todos os aplicativos",
            Some("Escolha um preset e aplique em todos de uma vez — depois você pode ajustar cada app individualmente."),
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add_enabled_ui(!busy_here, |ui| {
                ComboBox::from_id_salt("app-theme-bulk")
                    .width(260.0)
                    .selected_text(RichText::new(&bulk_theme.name).size(13.0).color(p.on_surface))
                    .show_ui(ui, |ui| {
                        for t in &themes {
                            let selected = t.id == bulk_choice;
                            if ui.selectable_label(selected, theme_option_label(t)).clicked() && !selected
                            {
                                bulk_choice = t.id.clone();
                                bulk_theme = t.clone();
                            }
                        }
                    });
            });
            if widgets::button(
                ui,
                p,
                "Aplicar a todos",
                Some(icons::CHECK),
                widgets::BtnKind::Filled,
            )
            .clicked()
                && !busy_here
            {
                action_all = Some(bulk_choice.clone());
            }
            if widgets::button(
                ui,
                p,
                "Material You em todos",
                Some(icons::RESTORE),
                widgets::BtnKind::Outlined,
            )
            .clicked()
                && !busy_here
            {
                action_all = Some(MATERIAL.to_string());
            }
        });
        ui.add_space(9.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            draw_swatches(ui, p, &swatches_for(&bulk_theme, p), 16.0);
            let mode_txt = if bulk_theme.is_material() {
                "Material You".to_string()
            } else {
                format!("{} · {}", bulk_theme.name, bulk_theme.mode_label())
            };
            ui.add(
                Label::new(
                    RichText::new(format!("{}: {}", mode_txt, bulk_theme.desc))
                        .size(11.5)
                        .color(p.on_surface_variant),
                )
                .wrap(),
            );
        });
        ui.add_space(9.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if busy_here {
                ui.add(egui::Spinner::new().size(14.0).color(p.primary));
                ui.add(Label::new(
                    RichText::new(&busy_label)
                        .size(12.0)
                        .color(p.on_surface_variant),
                ));
            } else {
                let badge_txt = format!("{} de {} apps com tema próprio", custom_count, apps.len());
                widgets::badge(ui, &badge_txt, p.primary, with_alpha(p.primary, 0.14));
                let note = if custom_count == 0 {
                    "Todos seguem a paleta do wallpaper via matugen."
                } else {
                    "Os demais seguem o Material You do wallpaper."
                };
                ui.add(
                    Label::new(RichText::new(note).size(11.5).color(p.on_surface_variant)).wrap(),
                );
            }
        });
    });
    ui.add_space(12.0);
    app.app_theme_bulk = bulk_choice;
    if let Some(theme_id) = action_all {
        app.set_all_app_themes(&theme_id);
    }

    // ----- Apps individuais -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::SWATCH),
            "Aplicativos tematizados",
            Some("Cada app usa seu próprio arquivo de tema. O reload é imediato quando o app suporta; nos demais, vale na próxima abertura."),
        );
        for (idx, a) in apps.iter().enumerate() {
            if idx > 0 {
                widgets::divider(ui, p);
            }
            let current_id = state.get(&a.id).map(String::as_str).unwrap_or(MATERIAL);
            let current_theme = themes
                .iter()
                .find(|t| t.id == current_id)
                .unwrap_or(&themes[0]);
            let tip = format!(
                "Arquivo: {}{}",
                if a.outputs.is_empty() {
                    "(não definido)".to_string()
                } else {
                    a.outputs.join(", ")
                },
                if a.reload == "none" {
                    " · aplica na próxima abertura"
                } else {
                    " · recarrega automaticamente"
                }
            );
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 18.0, with_alpha(p.primary, 0.14));
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    app_icon(&a.icon),
                    widgets::icon_font(17.0),
                    p.primary,
                );
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(Label::new(
                        RichText::new(&a.name).size(13.5).strong().color(p.on_surface),
                    ));
                    ui.add(
                        Label::new(
                            RichText::new(&a.desc)
                                .size(11.0)
                                .color(p.on_surface_variant),
                        )
                        .truncate(),
                    );
                });
                let picked = ui
                    .with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut picked: Option<String> = None;
                        ui.add_enabled_ui(!busy_here, |ui| {
                            let combo = ComboBox::from_id_salt(("app-theme-row", &a.id))
                                .width(224.0)
                                .selected_text(
                                    RichText::new(&current_theme.name)
                                        .size(12.5)
                                        .color(p.on_surface),
                                )
                                .show_ui(ui, |ui| {
                                    for t in &themes {
                                        let selected = t.id == current_theme.id;
                                        if ui
                                            .selectable_label(selected, theme_option_label(t))
                                            .clicked()
                                            && !selected
                                        {
                                            picked = Some(t.id.clone());
                                        }
                                    }
                                });
                            combo.response.on_hover_text(tip.as_str());
                        });
                        ui.add_space(10.0);
                        draw_swatches(ui, p, &swatches_for(current_theme, p), 12.0);
                        picked
                    })
                    .inner;
                if let Some(theme_id) = picked {
                    if !busy_here {
                        action_app = Some((a.id.clone(), theme_id));
                    }
                }
            });
            ui.add_space(2.0);
        }
    });
    ui.add_space(12.0);
    if let Some((app_id, theme_id)) = action_app {
        app.set_app_theme(&app_id, &theme_id);
    }
}
