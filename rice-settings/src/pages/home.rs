//! Página inicial: visão geral do tema, paleta, serviços e ações rápidas.

use crate::app::{App, Page};
use crate::config::shorten_home;
use crate::pages::{chip, page_title, status_pill, swatch_grid};
use crate::theme::{scheme_name, with_alpha, Mode, Palette};
use crate::widgets::{self, icons, BtnKind};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Label, Layout, RichText, Sense, Ui, Vec2,
};

const PERF_IDS: [&str; 3] = ["max", "balanced", "eye_candy"];
const PERF_LABELS: [&str; 3] = ["Máximo", "Equilibrado", "Eye candy"];
const PERF_DESC: [&str; 3] = [
    "Sem blur e sem sombras — prioriza FPS e latência.",
    "Blur leve + sombras (padrão do rice).",
    "Blur mais forte + sombras maiores — mais bonito, mais custo.",
];

pub fn draw(app: &mut App, ui: &mut Ui, p: &Palette) {
    page_title(ui, p, Page::Home.title(), Page::Home.subtitle());

    let wp = app.state.wallpaper.clone();
    app.ensure_thumb(&wp);
    let wp_name = wp
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Nenhum wallpaper".to_string());
    let wp_path = shorten_home(&wp, &app.paths.home);
    let mode = app.state.mode;
    let scheme = scheme_name(&app.state.scheme).to_string();
    let applying = app.is_applying();

    let mut go_wallpaper = false;
    let mut toggle_mode = false;
    let mut go_appearance = false;

    widgets::card(ui, p, |ui| {
        let avail = ui.available_width();
        let thumb_w = (avail * 0.42).clamp(240.0, 440.0);
        let thumb_h = (thumb_w * 9.0 / 16.0).round();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(thumb_w, thumb_h), Sense::hover());
            let radius = CornerRadius::same(14);
            match app.thumb(&wp) {
                Some(tex) => widgets::image_rounded(ui, tex, rect, radius),
                None => {
                    widgets::cover_image(ui, None, rect, radius, p);
                }
            }
            // Etiqueta sobre a imagem
            let painter = ui.painter().clone();
            let g = painter.layout_no_wrap(
                "Wallpaper atual".to_string(),
                FontId::proportional(10.5),
                Color32::WHITE,
            );
            let bw = g.size().x + 18.0;
            let badge = egui::Rect::from_min_size(
                rect.left_top() + Vec2::new(10.0, 10.0),
                Vec2::new(bw, 22.0),
            );
            painter.rect_filled(badge, CornerRadius::same(11), Color32::from_black_alpha(130));
            painter.galley(
                egui::pos2(badge.left() + 9.0, badge.center().y - g.size().y / 2.0),
                g,
                Color32::WHITE,
            );

            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.add(
                    Label::new(
                        RichText::new("TEMA ATUAL")
                            .size(10.5)
                            .strong()
                            .color(with_alpha(p.on_surface_variant, 0.85)),
                    )
                    .truncate(),
                );
                ui.add(
                    Label::new(RichText::new(&wp_name).size(21.0).strong().color(p.on_surface))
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
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let (ic, m_txt) = match mode {
                        Mode::Dark => (icons::MOON, "Escuro"),
                        Mode::Light => (icons::SUN, "Claro"),
                    };
                    chip(
                        ui,
                        p,
                        ic,
                        m_txt,
                        p.primary_container,
                        p.on_primary_container,
                    );
                    chip(
                        ui,
                        p,
                        icons::SWATCH,
                        &scheme,
                        p.secondary_container,
                        p.on_secondary_container,
                    );
                });
                if applying {
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.add(egui::Spinner::new().size(13.0).color(p.primary));
                        ui.add(Label::new(
                            RichText::new("Aplicando tema…")
                                .size(11.5)
                                .color(p.on_surface_variant),
                        ));
                    });
                }
                ui.add_space(4.0);
                ui.add(
                    Label::new(
                        RichText::new(
                            "A paleta Material You é gerada pelo matugen a partir do wallpaper e aplicada em Hyprland, Quickshell, kitty, hyprlock, GTK e Qt.",
                        )
                        .size(11.5)
                        .color(p.on_surface_variant),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.spacing_mut().item_spacing.y = 6.0;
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
                    let (t_icon, t_label) = match mode {
                        Mode::Dark => (icons::SUN, "Modo claro"),
                        Mode::Light => (icons::MOON, "Modo escuro"),
                    };
                    if widgets::button(ui, p, t_label, Some(t_icon), BtnKind::Tonal).clicked() {
                        toggle_mode = true;
                    }
                    if widgets::button(
                        ui,
                        p,
                        "Aparência",
                        Some(icons::PALETTE),
                        BtnKind::Outlined,
                    )
                    .clicked()
                    {
                        go_appearance = true;
                    }
                });
            });
        });
    });
    ui.add_space(12.0);

    if go_wallpaper {
        app.page = Page::Wallpaper;
        return;
    }
    if toggle_mode {
        app.toggle_mode();
    }
    if go_appearance {
        app.page = Page::Appearance;
        return;
    }

    // ----- Paleta atual -----
    let swatches = p.swatches();
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::PALETTE),
            "Paleta atual",
            Some("Material You — 12 papéis principais lidos de Theme.js e atualizados ao vivo."),
        );
        swatch_grid(ui, p, &swatches);
    });
    ui.add_space(12.0);

    // ----- Serviços -----
    let svc = app.services.clone();
    let services: [(&str, bool); 6] = [
        ("Hyprland", svc.hyprland),
        ("Quickshell", svc.quickshell),
        ("hyprpaper", svc.hyprpaper),
        ("hypridle", svc.hypridle),
        ("Polkit agent", svc.polkit),
        ("Clipboard (cliphist)", svc.cliphist_ok()),
    ];
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::LAYERS),
            "Serviços do rice",
            Some("Processos verificados em tempo real (a cada segundo)."),
        );
        let avail = ui.available_width();
        let gap = 8.0;
        let cols = if avail >= 640.0 { 3 } else { 2 };
        let col_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(110.0);
        for row in services.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (name, ok) in row {
                    ui.allocate_ui_with_layout(
                        Vec2::new(col_w, 32.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            status_pill(ui, p, name, *ok);
                        },
                    );
                }
            });
            ui.add_space(2.0);
        }
    });
    ui.add_space(12.0);

    // ----- Performance + ações rápidas -----
    let perf = app.theme_lua.perf.clone();
    let mut sel = PERF_IDS.iter().position(|id| *id == perf).unwrap_or(1);
    let mut change_perf = false;
    let mut reload_shell = false;
    let mut reload_hypr = false;
    let mut open_configs = false;

    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::SPEED),
            "Perfil de performance e ações rápidas",
            Some("O perfil é salvo em theme.lua e recarregado no Hyprland automaticamente."),
        );
        if widgets::segmented(
            ui,
            p,
            "home-perf",
            &[
                (icons::ROCKET, PERF_LABELS[0]),
                (icons::BALANCE, PERF_LABELS[1]),
                (icons::CREATION, PERF_LABELS[2]),
            ],
            &mut sel,
            0.0,
        ) {
            change_perf = true;
        }
        ui.add_space(4.0);
        ui.add(
            Label::new(
                RichText::new(PERF_DESC[sel])
                    .size(12.0)
                    .color(p.on_surface_variant),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.spacing_mut().item_spacing.y = 8.0;
            if widgets::button(
                ui,
                p,
                "Recarregar shell",
                Some(icons::RELOAD),
                BtnKind::Outlined,
            )
            .clicked()
            {
                reload_shell = true;
            }
            if widgets::button(
                ui,
                p,
                "Recarregar Hyprland",
                Some(icons::REFRESH),
                BtnKind::Outlined,
            )
            .clicked()
            {
                reload_hypr = true;
            }
            if widgets::button(
                ui,
                p,
                "Abrir configs do Hyprland",
                Some(icons::FOLDER_OPEN),
                BtnKind::Ghost,
            )
            .clicked()
            {
                open_configs = true;
            }
        });
    });

    if change_perf {
        app.set_perf(PERF_IDS[sel]);
    }
    if reload_shell {
        app.send_shell_reload(true);
    }
    if reload_hypr {
        app.send_hypr_reload(true);
    }
    if open_configs {
        let dir = app.paths.hypr_config_dir.clone();
        app.open_path(dir, true);
    }
}
