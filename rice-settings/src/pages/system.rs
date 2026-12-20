//! Página de sistema: versões, arquivos de configuração, manutenção e sobre.

use crate::app::{App, Page};
use crate::backend::format_size;
use crate::config::shorten_home;
use crate::pages::{button_width, chip, page_title};
use crate::theme::{scheme_name, with_alpha, Mode, Palette};
use crate::widgets::{self, icons, BtnKind};
use eframe::egui::{
    self, Align, Align2, CornerRadius, FontFamily, FontId, Label, Layout, RichText, Sense, Ui,
    Vec2,
};
use std::path::{Path, PathBuf};

fn cache_info(dir: &Path) -> (usize, u64) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return (0, 0);
    };
    let mut count = 0usize;
    let mut size = 0u64;
    for entry in rd.flatten() {
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                count += 1;
                size += meta.len();
            }
        }
    }
    (count, size)
}

fn card_header_action(
    ui: &mut Ui,
    p: &Palette,
    icon: &str,
    title: &str,
    subtitle: &str,
    glyph: &str,
    tooltip: &str,
) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(10),
            with_alpha(p.primary, 0.16),
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            icon,
            widgets::icon_font(17.0),
            p.primary,
        );
        ui.add_space(2.0);
        ui.vertical(|ui| {
            ui.add(Label::new(
                RichText::new(title).size(14.5).strong().color(p.on_surface),
            ));
            ui.add(
                Label::new(RichText::new(subtitle).size(11.5).color(p.on_surface_variant))
                    .truncate(),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::icon_button(ui, p, glyph, tooltip).clicked() {
                clicked = true;
            }
        });
    });
    ui.add_space(10.0);
    clicked
}

fn stat_card(
    ui: &mut Ui,
    p: &Palette,
    icon: &str,
    label: &str,
    value: &str,
    sub: &str,
    w: f32,
) {
    ui.allocate_ui_with_layout(
        Vec2::new(w, 88.0),
        Layout::top_down(Align::Min),
        |ui| {
            widgets::card_small(ui, p, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                    ui.painter().rect_filled(
                        rect,
                        CornerRadius::same(10),
                        with_alpha(p.primary, 0.16),
                    );
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        icon,
                        widgets::icon_font(17.0),
                        p.primary,
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(
                            Label::new(
                                RichText::new(label)
                                    .size(10.5)
                                    .color(p.on_surface_variant),
                            )
                            .truncate(),
                        );
                        ui.add(
                            Label::new(
                                RichText::new(value)
                                    .size(13.0)
                                    .strong()
                                    .color(p.on_surface),
                            )
                            .truncate(),
                        );
                        if !sub.is_empty() {
                            ui.add(
                                Label::new(
                                    RichText::new(sub)
                                        .size(10.5)
                                        .color(p.on_surface_variant),
                                )
                                .truncate(),
                            );
                        }
                    });
                });
            });
        },
    );
}

fn action_row(
    ui: &mut Ui,
    p: &Palette,
    title: &str,
    desc: &str,
    btn_label: &str,
    glyph: &str,
    kind: BtnKind,
) -> bool {
    let mut clicked = false;
    let avail = ui.available_width();
    let btn_w = button_width(ui, btn_label, Some(glyph));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let left_w = (avail - btn_w - 16.0).max(120.0);
        ui.allocate_ui_with_layout(
            Vec2::new(left_w, 40.0),
            Layout::top_down(Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add(
                    Label::new(RichText::new(title).size(13.0).color(p.on_surface)).truncate(),
                );
                ui.add(
                    Label::new(RichText::new(desc).size(11.0).color(p.on_surface_variant))
                        .truncate(),
                );
            },
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::button(ui, p, btn_label, Some(glyph), kind).clicked() {
                clicked = true;
            }
        });
    });
    clicked
}

pub fn draw(app: &mut App, ui: &mut Ui, p: &Palette) {
    page_title(ui, p, Page::System.title(), Page::System.subtitle());

    // ----- Resumo -----
    let mode_txt = match app.state.mode {
        Mode::Dark => "Escuro",
        Mode::Light => "Claro",
    };
    let theme_val = format!("{} · {}", mode_txt, scheme_name(&app.state.scheme));
    let total_imgs = app.wallpapers.len();
    let folders_n = app.folders.len();
    let (cache_n, cache_bytes) = cache_info(&app.paths.thumbs_dir);

    let avail = ui.available_width();
    let gap = 10.0;
    let cols = if avail >= 640.0 { 3.0 } else { 1.0 };
    let card_w = ((avail - gap * (cols - 1.0)) / cols).max(160.0);
    let wallpapers_sub = format!(
        "em {} {}",
        folders_n,
        if folders_n == 1 { "pasta" } else { "pastas" }
    );
    let cache_val = format!(
        "{} {} · {}",
        cache_n,
        if cache_n == 1 { "miniatura" } else { "miniaturas" },
        if cache_n == 0 {
            "0 KB".to_string()
        } else {
            format_size(cache_bytes)
        }
    );
    let stats: [(&str, &str, String, String); 3] = [
        (
            icons::THEME,
            "Tema atual",
            theme_val.clone(),
            "matugen · Theme.js".to_string(),
        ),
        (
            icons::WALLPAPER,
            "Wallpapers indexados",
            format!(
                "{} {}",
                total_imgs,
                if total_imgs == 1 { "imagem" } else { "imagens" }
            ),
            wallpapers_sub,
        ),
        (
            icons::IMAGE_MULTI,
            "Cache de miniaturas",
            cache_val,
            "384×216 em ~/.cache/rice-settings".to_string(),
        ),
    ];
    if cols >= 3.0 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (icon, label, value, sub) in &stats {
                stat_card(ui, p, icon, label, value, sub, card_w);
            }
        });
    } else {
        for (icon, label, value, sub) in &stats {
            stat_card(ui, p, icon, label, value, sub, card_w);
            ui.add_space(6.0);
        }
    }
    ui.add_space(12.0);

    // ----- Versões -----
    let versions = app.versions.clone();
    let mut do_refresh = false;
    widgets::card(ui, p, |ui| {
        if card_header_action(
            ui,
            p,
            icons::INFO,
            "Versões",
            "Coletadas dos binários instalados e do próprio aplicativo.",
            icons::REFRESH,
            "Atualizar versões e serviços",
        ) {
            do_refresh = true;
        }
        let rows: [(&str, String); 4] = [
            ("Rice Settings", versions.app.clone()),
            ("Hyprland", versions.hyprland.clone()),
            ("Quickshell", versions.quickshell.clone()),
            ("Matugen", versions.matugen.clone()),
        ];
        for (name, ver) in rows {
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(rect, CornerRadius::same(9), p.surface_container_low);
            painter.text(
                egui::pos2(rect.left() + 12.0, rect.center().y),
                Align2::LEFT_CENTER,
                name,
                FontId::proportional(12.5),
                p.on_surface_variant,
            );
            let missing = ver == "não encontrado";
            let g = painter.layout_no_wrap(
                ver,
                FontId::new(12.0, FontFamily::Monospace),
                if missing { p.error } else { p.on_surface },
            );
            painter.galley(
                egui::pos2(
                    rect.right() - 12.0 - g.size().x,
                    rect.center().y - g.size().y / 2.0,
                ),
                g,
                if missing { p.error } else { p.on_surface },
            );
        }
    });
    ui.add_space(12.0);
    if do_refresh {
        app.refresh_versions();
    }

    // ----- Arquivos de configuração -----
    let paths = app.paths.clone();
    let home = paths.home.clone();
    let folder_of = |p: &Path| -> PathBuf {
        p.parent().map(|d| d.to_path_buf()).unwrap_or_default()
    };
    let files: Vec<(&str, &str, PathBuf, PathBuf)> = vec![
        (
            "Config.js",
            "Shell: barra, launcher, OSD, notificações",
            paths.config_js.clone(),
            paths.quickshell_dir.clone(),
        ),
        (
            "Theme.js",
            "Paleta Material You gerada pelo matugen",
            paths.theme_js.clone(),
            paths.quickshell_dir.clone(),
        ),
        (
            "theme.lua",
            "Hyprland: perfil de performance e geometria",
            paths.theme_lua.clone(),
            paths.hypr_config_dir.clone(),
        ),
        (
            "general.lua",
            "Hyprland: aparência, animações e input",
            paths.general_lua.clone(),
            paths.hypr_config_dir.clone(),
        ),
        (
            "binds.lua",
            "Hyprland: atalhos de teclado",
            paths.binds_lua.clone(),
            paths.hypr_config_dir.clone(),
        ),
        (
            "programs.lua",
            "Hyprland: programas usados pelos atalhos",
            paths.programs_lua.clone(),
            paths.hypr_config_dir.clone(),
        ),
        (
            "colors.lua",
            "Hyprland: cores geradas pelo matugen",
            paths.colors_lua.clone(),
            paths.hypr_config_dir.clone(),
        ),
        (
            "theme.env",
            "Estado atual: wallpaper, modo e esquema",
            paths.state_file.clone(),
            folder_of(&paths.state_file),
        ),
        (
            "rice/theme",
            "CLI que aplica wallpaper, modo e esquema",
            paths.theme_script.clone(),
            folder_of(&paths.theme_script),
        ),
        (
            "wallpaper-folders.conf",
            "Pastas escaneadas pelo app de wallpapers",
            paths.folders_file.clone(),
            folder_of(&paths.folders_file),
        ),
    ];
    let mut pending_open: Option<(PathBuf, bool)> = None;
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::FOLDER),
            "Arquivos de configuração",
            Some("Abra o arquivo no app padrão ou a pasta no gerenciador de arquivos."),
        );
        for (name, desc, path, folder) in &files {
            let exists = path.exists();
            let path_short = shorten_home(path, &home);
            let row_w = ui.available_width();
            let mut open_file = false;
            let mut open_folder = false;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let left_w = (row_w - 82.0).max(120.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(left_w, 40.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::hover());
                        let (bg, fg) = if exists {
                            (with_alpha(p.primary, 0.14), p.primary)
                        } else {
                            (with_alpha(p.error, 0.14), p.error)
                        };
                        ui.painter().rect_filled(rect, CornerRadius::same(9), bg);
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            icons::FILE,
                            widgets::icon_font(15.0),
                            fg,
                        );
                        ui.add_space(2.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.add(Label::new(
                                    RichText::new(*name)
                                        .size(12.5)
                                        .strong()
                                        .color(p.on_surface),
                                ));
                                if !exists {
                                    widgets::badge(
                                        ui,
                                        "ausente",
                                        p.error,
                                        with_alpha(p.error, 0.14),
                                    );
                                }
                                ui.add(
                                    Label::new(
                                        RichText::new(*desc)
                                            .size(10.5)
                                            .color(p.on_surface_variant),
                                    )
                                    .truncate(),
                                );
                            });
                            ui.add(
                                Label::new(
                                    RichText::new(&path_short)
                                        .size(10.5)
                                        .family(FontFamily::Monospace)
                                        .color(p.on_surface_variant),
                                )
                                .truncate(),
                            );
                        });
                    },
                );
                if widgets::icon_button(ui, p, icons::OPEN_NEW, "Abrir arquivo").clicked() {
                    open_file = true;
                }
                if widgets::icon_button(ui, p, icons::FOLDER_OPEN, "Abrir pasta").clicked() {
                    open_folder = true;
                }
            });
            if open_file {
                pending_open = Some((path.clone(), false));
            } else if open_folder {
                pending_open = Some((folder.clone(), true));
            }
            ui.add_space(2.0);
        }
    });
    ui.add_space(12.0);
    if let Some((path, dir)) = pending_open {
        app.open_path(path, dir);
    }

    // ----- Manutenção -----
    let mut act_reload_shell = false;
    let mut act_reload_hypr = false;
    let mut act_rescan = false;
    let mut act_clear_cache = false;
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::TUNE),
            "Manutenção",
            Some("Ações rápidas para recarregar serviços e reconstruir caches."),
        );
        if action_row(
            ui,
            p,
            "Recarregar Quickshell",
            "Aplica Config.js e Theme.js (qs -c rice ipc call theme reload)",
            "Recarregar",
            icons::RELOAD,
            BtnKind::Outlined,
        ) {
            act_reload_shell = true;
        }
        if action_row(
            ui,
            p,
            "Recarregar Hyprland",
            "Aplica theme.lua e general.lua e valida com hyprctl configerrors",
            "Recarregar",
            icons::REFRESH,
            BtnKind::Outlined,
        ) {
            act_reload_hypr = true;
        }
        if action_row(
            ui,
            p,
            "Reescanear wallpapers",
            "Procura imagens novamente em todas as pastas configuradas",
            "Reescanear",
            icons::SEARCH,
            BtnKind::Outlined,
        ) {
            act_rescan = true;
        }
        if action_row(
            ui,
            p,
            "Limpar cache de miniaturas",
            "Remove ~/.cache/rice-settings/thumbs e gera as prévias novamente",
            "Limpar cache",
            icons::TRASH,
            BtnKind::Danger,
        ) {
            act_clear_cache = true;
        }
    });
    ui.add_space(12.0);
    if act_reload_shell {
        app.send_shell_reload(true);
    }
    if act_reload_hypr {
        app.send_hypr_reload(true);
    }
    if act_rescan {
        app.rescan();
        app.info("Reescaneando pastas de wallpapers…");
    }
    if act_clear_cache {
        app.clear_thumb_cache();
    }

    // ----- Sobre -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::SPARK),
            "Sobre o Rice Settings",
            None,
        );
        ui.add(
            Label::new(
                RichText::new(
                    "Gerenciador de configuração e wallpapers para o rice Hyprland + Quickshell + matugen. Reaproveita o script rice/theme para aplicar mudanças em tempo real e edita os arquivos de configuração preservando comentários e o restante do conteúdo.",
                )
                .size(12.0)
                .color(p.on_surface_variant),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.spacing_mut().item_spacing.y = 6.0;
            chip(
                ui,
                p,
                icons::LIGHTNING,
                "Rust",
                p.primary_container,
                p.on_primary_container,
            );
            chip(
                ui,
                p,
                icons::LAYERS,
                "egui / eframe 0.38",
                p.secondary_container,
                p.on_secondary_container,
            );
            chip(
                ui,
                p,
                icons::MONITOR,
                "glow · Wayland nativo",
                p.tertiary_container,
                p.on_tertiary_container,
            );
            chip(
                ui,
                p,
                icons::PALETTE,
                "matugen 4",
                p.surface_container_highest,
                p.on_surface,
            );
        });
        ui.add_space(8.0);
        widgets::divider(ui, p);
        ui.add(
            Label::new(
                RichText::new(
                    "Atalhos: Ctrl+Q fecha a janela · Esc limpa a busca · clique direito em um wallpaper abre o menu de contexto. CLI: rice-settings --page <home|appearance|wallpaper|shortcuts|shell|hyprland|power|system> · rice-wallpaper abre direto os wallpapers.",
                )
                .size(11.0)
                .color(p.on_surface_variant),
            )
            .wrap(),
        );
    });
}
