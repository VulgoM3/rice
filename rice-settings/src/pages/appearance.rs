//! Página de aparência: modo, esquema de cores, paleta e wallpaper base.

use crate::app::{App, Page};
use crate::config::shorten_home;
use crate::pages::{page_title, swatch_grid};
use crate::theme::{scheme_name, Mode, Palette, SCHEMES};
use crate::widgets::{self, icons, BtnKind};
use eframe::egui::{self, CornerRadius, Label, RichText, Sense, Ui, Vec2};

const SCHEME_ICONS: [&str; 10] = [
    icons::SWATCH,
    icons::PALETTE,
    icons::IMAGE,
    icons::SPARK,
    icons::CREATION,
    icons::THEME,
    icons::SHAPE,
    icons::LAYERS,
    icons::BALANCE,
    icons::TUNE,
];

pub fn draw(app: &mut App, ui: &mut Ui, p: &Palette) {
    page_title(ui, p, Page::Appearance.title(), Page::Appearance.subtitle());

    let applying = app.is_applying();
    let state = app.state.clone();
    let mut go_app_themes = false;
    let mode_txt = match state.mode {
        Mode::Dark => "Escuro",
        Mode::Light => "Claro",
    };
    let scheme_cur = scheme_name(&state.scheme).to_string();

    // ----- Modo -----
    let mut mode_idx = match state.mode {
        Mode::Dark => 0,
        Mode::Light => 1,
    };
    let mut new_mode: Option<Mode> = None;
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::THEME),
            "Modo da interface",
            Some("Afeta toda a paleta Material You e os apps: Hyprland, Quickshell, GTK, Qt e kitty."),
        );
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if widgets::segmented(
                ui,
                p,
                "appearance-mode",
                &[(icons::MOON, "Escuro"), (icons::SUN, "Claro")],
                &mut mode_idx,
                128.0,
            ) {
                new_mode = Some(if mode_idx == 0 { Mode::Dark } else { Mode::Light });
            }
            if applying {
                ui.add_space(6.0);
                ui.add(egui::Spinner::new().size(15.0).color(p.primary));
                ui.add(Label::new(
                    RichText::new("Aplicando tema…")
                        .size(12.0)
                        .color(p.on_surface_variant),
                ));
            }
        });
        ui.add_space(6.0);
        ui.add(
            Label::new(
                RichText::new(format!(
                    "Tema atual: {} · {}. O script rice/theme roda o matugen e recarrega os aplicativos.",
                    mode_txt, scheme_cur
                ))
                .size(11.5)
                .color(p.on_surface_variant),
            )
            .wrap(),
        );
    });
    ui.add_space(12.0);
    if let Some(m) = new_mode {
        app.set_mode(m);
    }

    // ----- Esquemas -----
    let current_scheme = app.state.scheme.clone();
    let mut clicked_scheme: Option<&'static str> = None;
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::SWATCH),
            "Esquema de cores",
            Some("Escolha como o matugen extrai a paleta do wallpaper. A troca é aplicada na hora."),
        );
        let avail = ui.available_width();
        let gap = 10.0;
        let cols = if avail >= 600.0 { 2 } else { 1 };
        let tile_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(160.0);
        let tile_h = 58.0;
        let mut idx = 0usize;
        while idx < SCHEMES.len() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for j in 0..cols {
                    let k = idx + j;
                    if k >= SCHEMES.len() {
                        break;
                    }
                    let s = &SCHEMES[k];
                    let selected = s.id == current_scheme;
                    let icon = SCHEME_ICONS[k % SCHEME_ICONS.len()];
                    let resp = widgets::option_tile(
                        ui,
                        p,
                        s.name,
                        s.desc,
                        icon,
                        selected,
                        Vec2::new(tile_w, tile_h),
                    );
                    if resp.clicked() && !selected {
                        clicked_scheme = Some(s.id);
                    }
                }
            });
            ui.add_space(2.0);
            idx += cols;
        }
    });
    ui.add_space(12.0);
    if let Some(id) = clicked_scheme {
        app.set_scheme(id);
    }

    // ----- Paleta -----
    let swatches = p.swatches();
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::PALETTE),
            "Paleta Material You",
            Some("Cores atuais de Theme.js — atualizadas ao vivo a cada troca de wallpaper, modo ou esquema."),
        );
        swatch_grid(ui, p, &swatches);
    });
    ui.add_space(12.0);

    // ----- Atalho para os temas individuais dos apps -----
    let custom_apps = app
        .app_theme_state
        .values()
        .filter(|t| t.as_str() != crate::app_themes::MATERIAL)
        .count();
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::THEME),
            "Temas dos aplicativos",
            Some("Waybar, wofi, kitty, btop, fastfetch, Starship, fzf, hyprlock, GTK e Qt podem seguir o Material You ou usar um preset próprio."),
        );
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if widgets::button(
                ui,
                p,
                "Abrir Temas dos apps",
                Some(icons::THEME),
                BtnKind::Tonal,
            )
            .clicked()
            {
                go_app_themes = true;
            }
            let note = if custom_apps == 0 {
                "Todos os apps estão seguindo o Material You do wallpaper.".to_string()
            } else {
                format!(
                    "{} {} com tema próprio (o restante segue o Material You).",
                    custom_apps,
                    if custom_apps == 1 { "app" } else { "apps" }
                )
            };
            ui.add(
                Label::new(
                    RichText::new(note)
                        .size(11.5)
                        .color(p.on_surface_variant),
                )
                .wrap(),
            );
        });
    });
    ui.add_space(12.0);

    // ----- Wallpaper base -----
    let wp = app.state.wallpaper.clone();
    app.ensure_thumb(&wp);
    let wp_name = wp
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Nenhum wallpaper definido".to_string());
    let wp_path = shorten_home(&wp, &app.paths.home);
    let mut go_wallpaper = false;
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::WALLPAPER),
            "Wallpaper base",
            Some("A paleta é derivada desta imagem. Trocar o wallpaper gera uma nova paleta automaticamente."),
        );
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(148.0, 83.0), Sense::hover());
            match app.thumb(&wp) {
                Some(tex) => widgets::image_rounded(ui, tex, rect, CornerRadius::same(12)),
                None => widgets::cover_image(ui, None, rect, CornerRadius::same(12), p),
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.add(
                    Label::new(RichText::new(&wp_name).size(14.0).strong().color(p.on_surface))
                        .truncate(),
                );
                ui.add(
                    Label::new(
                        RichText::new(&wp_path)
                            .size(11.0)
                            .family(egui::FontFamily::Monospace)
                            .color(p.on_surface_variant),
                    )
                    .truncate(),
                );
                ui.add_space(4.0);
                if widgets::button(
                    ui,
                    p,
                    "Trocar wallpaper",
                    Some(icons::WALLPAPER),
                    BtnKind::Filled,
                )
                .clicked()
                {
                    go_wallpaper = true;
                }
            });
        });
    });

    if go_wallpaper {
        app.page = Page::Wallpaper;
    }
    if go_app_themes {
        app.page = Page::AppThemes;
    }
}
