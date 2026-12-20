//! Página de wallpapers (também usada pelo app dedicado `rice-wallpaper`).

use crate::app::{App, AppMode, Page};
use crate::backend::{format_size, WallpaperEntry};
use crate::config::shorten_home;
use crate::pages::{button_width, chip, page_title};
use crate::theme::{scheme_name, with_alpha, Mode, Palette};
use crate::widgets::{self, icons, BtnKind};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Label, Layout, RichText, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};

pub fn draw(app: &mut App, ui: &mut Ui, p: &Palette) {
    if app.mode == AppMode::Settings {
        page_title(
            ui,
            p,
            Page::Wallpaper.title(),
            Page::Wallpaper.subtitle(),
        );
    }
    let tab_opts = [
        (icons::IMAGE_MULTI, "Meus wallpapers"),
        (icons::GLOBE, "Baixar da internet"),
    ];
    let mut tab = app.wallpaper_tab.min(1);
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        let _ = widgets::segmented(ui, p, "wallpaper-tab", &tab_opts, &mut tab, 0.0);
    });
    app.wallpaper_tab = tab;
    ui.add_space(10.0);
    if app.wallpaper_tab == 1 {
        crate::pages::wallpaper_online::draw(app, ui, p);
        return;
    }
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) && !app.search.is_empty() {
        app.search.clear();
    }

    current_strip(app, ui, p);
    ui.add_space(10.0);
    if app.folders_open {
        folders_card(app, ui, p);
        ui.add_space(10.0);
    }
    toolbar(app, ui, p);
    ui.add_space(10.0);
    grid(app, ui, p);
}

// ---------------------------------------------------------------------------
// Faixa do tema atual
// ---------------------------------------------------------------------------

fn current_strip(app: &mut App, ui: &mut Ui, p: &Palette) {
    let wp = app.state.wallpaper.clone();
    app.ensure_thumb(&wp);
    let name = wp
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Nenhum wallpaper definido".to_string());
    let path_txt = shorten_home(&wp, &app.paths.home);
    let mode = app.state.mode;
    let scheme = scheme_name(&app.state.scheme).to_string();
    let applying = app.is_applying();
    let mut mode_idx = match mode {
        Mode::Dark => 0,
        Mode::Light => 1,
    };
    let mut new_mode: Option<Mode> = None;
    let options = [(icons::MOON, "Escuro"), (icons::SUN, "Claro")];

    let frame = egui::Frame::new()
        .fill(p.surface_container_low)
        .corner_radius(CornerRadius::same(16))
        .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.40)))
        .inner_margin(egui::Margin::same(12));
    frame.show(ui, |ui| {
        let full_w = ui.available_width();
        let seg_w = widgets::segmented_width(ui, &options, 0.0);
        let applying_w = if applying { 104.0 } else { 0.0 };
        let controls_w = seg_w + applying_w;
        let info_w = (full_w - 112.0 - 24.0 - controls_w).max(120.0);
        ui.set_min_width(full_w);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(112.0, 63.0), Sense::hover());
            match app.thumb(&wp) {
                Some(tex) => widgets::image_rounded(ui, tex, rect, CornerRadius::same(11)),
                None => widgets::cover_image(ui, None, rect, CornerRadius::same(11), p),
            }
            ui.allocate_ui_with_layout(
                Vec2::new(info_w, 63.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_min_width(info_w);
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.add(
                        Label::new(RichText::new(&name).size(14.0).strong().color(p.on_surface))
                            .truncate(),
                    );
                    ui.add(
                        Label::new(
                            RichText::new(&path_txt)
                                .size(10.5)
                                .family(egui::FontFamily::Monospace)
                                .color(p.on_surface_variant),
                        )
                        .truncate(),
                    );
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        chip(
                            ui,
                            p,
                            icons::SWATCH,
                            &scheme,
                            p.secondary_container,
                            p.on_secondary_container,
                        );
                    });
                },
            );
            ui.allocate_ui_with_layout(
                Vec2::new(controls_w, 63.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_min_width(controls_w);
                    if widgets::segmented(
                        ui,
                        p,
                        "strip-mode",
                        &options,
                        &mut mode_idx,
                        0.0,
                    ) {
                        new_mode = Some(if mode_idx == 0 { Mode::Dark } else { Mode::Light });
                    }
                    if applying {
                        ui.add_space(4.0);
                        ui.add(egui::Spinner::new().size(14.0).color(p.primary));
                        ui.add(Label::new(
                            RichText::new("Aplicando…")
                                .size(11.5)
                                .color(p.on_surface_variant),
                        ));
                    }
                },
            );
        });
    });

    if let Some(m) = new_mode {
        app.set_mode(m);
    }
}

// ---------------------------------------------------------------------------
// Gerenciador de pastas
// ---------------------------------------------------------------------------

fn folders_card(app: &mut App, ui: &mut Ui, p: &Palette) {
    let folders_snapshot: Vec<(String, usize)> = app
        .folders
        .iter()
        .map(|f| {
            let count = app.wallpapers.iter().filter(|w| w.folder == *f).count();
            (shorten_home(f, &app.paths.home), count)
        })
        .collect();
    let mut new_folder = std::mem::take(&mut app.new_folder);
    let mut remove_idx: Option<usize> = None;
    let mut add_now = false;
    let add_w = button_width(ui, "Adicionar", Some(icons::PLUS));

    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::FOLDER),
            "Pastas de wallpapers",
            Some("Varredura recursiva (até 4 níveis). Formatos: PNG, JPG, WebP, BMP e GIF."),
        );
        if folders_snapshot.is_empty() {
            ui.add(
                Label::new(
                    RichText::new("Nenhuma pasta na lista — adicione uma abaixo.")
                        .size(12.0)
                        .color(p.on_surface_variant),
                )
                .wrap(),
            );
            ui.add_space(4.0);
        }
        for (i, (path_txt, count)) in folders_snapshot.iter().enumerate() {
            let row_w = ui.available_width();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let w = (row_w - 40.0).max(100.0);
                let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(rect, CornerRadius::same(9), p.surface_container_low);
                painter.text(
                    egui::pos2(rect.left() + 12.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    icons::FOLDER,
                    widgets::icon_font(15.0),
                    p.primary,
                );
                let count_txt = format!(
                    "{} {}",
                    count,
                    if *count == 1 { "imagem" } else { "imagens" }
                );
                let cg = painter.layout_no_wrap(
                    count_txt,
                    FontId::proportional(10.5),
                    p.on_surface_variant,
                );
                let count_x = rect.right() - 10.0 - cg.size().x;
                painter.galley(
                    egui::pos2(count_x, rect.center().y - cg.size().y / 2.0),
                    cg,
                    p.on_surface_variant,
                );
                let text_x = rect.left() + 34.0;
                let max_w = (count_x - 10.0 - text_x).max(40.0);
                let g = widgets::truncate_galley(
                    ui,
                    path_txt,
                    FontId::monospace(11.5),
                    p.on_surface,
                    max_w,
                );
                painter.galley(
                    egui::pos2(text_x, rect.center().y - g.size().y / 2.0),
                    g,
                    p.on_surface,
                );
                if widgets::icon_button_danger(ui, p, icons::TRASH, "Remover pasta").clicked() {
                    remove_idx = Some(i);
                }
            });
        }
        ui.add_space(6.0);
        let total_w = ui.available_width();
        let input_w = (total_w - add_w - 8.0).max(140.0);
        let mut enter = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let resp = widgets::text_input(
                ui,
                p,
                &mut new_folder,
                "Adicionar pasta (ex.: ~/Pictures/walls ou /caminho/absoluto)",
                Some(icons::FOLDER_PLUS),
                input_w,
            );
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                enter = true;
            }
            if widgets::button(ui, p, "Adicionar", Some(icons::PLUS), BtnKind::Filled).clicked() {
                enter = true;
            }
        });
        if enter {
            add_now = true;
        }
    });

    app.new_folder = new_folder;
    if let Some(i) = remove_idx {
        app.remove_folder(i);
    } else if add_now {
        let input = app.new_folder.clone();
        app.add_folder(&input);
    }
}

// ---------------------------------------------------------------------------
// Barra de busca e controles
// ---------------------------------------------------------------------------

fn toolbar(app: &mut App, ui: &mut Ui, p: &Palette) {
    let mut do_rescan = false;
    let mut toggle_folders = false;

    let total = ui.available_width();
    let clear_w = if app.search.is_empty() { 0.0 } else { 38.0 };
    let right_w = 150.0;
    let search_w = (total * 0.36).clamp(190.0, 340.0);
    let count_w = (total - search_w - clear_w - right_w - 28.0).max(70.0);
    let shown = app.filtered_wallpapers().len();
    let total_imgs = app.wallpapers.len();
    let count_txt = if app.search.trim().is_empty() {
        format!(
            "{} {} · {} {}",
            total_imgs,
            if total_imgs == 1 { "imagem" } else { "imagens" },
            app.folders.len(),
            if app.folders.len() == 1 { "pasta" } else { "pastas" }
        )
    } else {
        format!("{} de {} imagens", shown, total_imgs)
    };
    let folders_open = app.folders_open;
    let scanning = app.scanning;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        widgets::text_input(
            ui,
            p,
            &mut app.search,
            "Buscar por nome ou pasta…",
            Some(icons::SEARCH),
            search_w,
        );
        let mut clear = false;
        if !app.search.is_empty()
            && widgets::icon_button(ui, p, icons::CLOSE, "Limpar busca (Esc)").clicked()
        {
            clear = true;
        }
        if clear {
            app.search.clear();
        }
        ui.allocate_ui_with_layout(
            Vec2::new(count_w, 34.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add(
                    Label::new(
                        RichText::new(&count_txt)
                            .size(11.5)
                            .color(p.on_surface_variant),
                    )
                    .truncate(),
                );
            },
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if widgets::icon_button(ui, p, icons::REFRESH, "Reescanear pastas").clicked() {
                do_rescan = true;
            }
            let kind = if folders_open {
                BtnKind::Tonal
            } else {
                BtnKind::Outlined
            };
            if widgets::button(ui, p, "Pastas", Some(icons::FOLDER), kind).clicked() {
                toggle_folders = true;
            }
            if scanning {
                ui.add(Label::new(
                    RichText::new("Procurando…")
                        .size(11.0)
                        .color(p.on_surface_variant),
                ));
                ui.add(egui::Spinner::new().size(13.0).color(p.primary));
            }
        });
    });

    if do_rescan {
        app.rescan();
    }
    if toggle_folders {
        app.folders_open = !app.folders_open;
    }
}

// ---------------------------------------------------------------------------
// Grade de wallpapers
// ---------------------------------------------------------------------------

fn grid(app: &mut App, ui: &mut Ui, p: &Palette) {
    let list: Vec<WallpaperEntry> = app
        .filtered_wallpapers()
        .into_iter()
        .cloned()
        .collect();
    let scanning = app.scanning;
    let total_all = app.wallpapers.len();
    let folder_count = app.folders.len();
    let query = app.search.trim().to_string();

    if list.is_empty() {
        empty_state(app, ui, p, scanning, total_all, folder_count, &query);
        return;
    }

    let avail_w = ui.available_width();
    let gap = 14.0;
    let min_w = 210.0;
    let cols = (((avail_w + gap) / (min_w + gap)).floor() as usize).clamp(1, 6);
    let card_w = ((avail_w - gap * (cols as f32 - 1.0)) / cols as f32)
        .floor()
        .max(120.0);
    let img_h = ((card_w - 14.0) * 9.0 / 16.0).round();
    let card_h = img_h + 58.0;
    let total_rows = list.len().div_ceil(cols);

    ui.spacing_mut().item_spacing.y = gap;
    let avail_h = ui.available_height().max(card_h + 6.0);
    egui::ScrollArea::vertical()
        .id_salt("wallpaper-grid")
        .auto_shrink([false, false])
        .max_height(avail_h)
        .show_rows(ui, card_h, total_rows, |ui, row_range| {
            for row in row_range {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for col in 0..cols {
                        let idx = row * cols + col;
                        if idx >= list.len() {
                            break;
                        }
                        let entry = &list[idx];
                        app.ensure_thumb(&entry.path);
                        draw_card(app, ui, p, entry, card_w, card_h, img_h);
                    }
                });
            }
        });
}

fn draw_card(
    app: &mut App,
    ui: &mut Ui,
    p: &Palette,
    entry: &WallpaperEntry,
    card_w: f32,
    card_h: f32,
    img_h: f32,
) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
    let hovered = resp.hovered();
    let active = app.is_wallpaper_active(entry);
    let applying = app.is_wallpaper_applying(entry);
    let resp = resp.on_hover_cursor(if active {
        CursorIcon::Default
    } else {
        CursorIcon::PointingHand
    });

    let mut menu_apply = false;
    let mut menu_open_folder = false;
    let mut menu_copy = false;
    let menu_resp = resp.context_menu(|ui| {
        ui.set_min_width(200.0);
        if ui.button("Aplicar wallpaper").clicked() {
            menu_apply = true;
            ui.close();
        }
        if ui.button("Abrir local do arquivo").clicked() {
            menu_open_folder = true;
            ui.close();
        }
        if ui.button("Copiar caminho").clicked() {
            menu_copy = true;
            ui.close();
        }
    });

    let _ = &menu_resp;
    let painter = ui.painter().clone();
    let bg = if active {
        widgets::blend(p.surface_container_low, p.primary_container, 0.22)
    } else if hovered {
        widgets::blend(p.surface_container_low, p.primary, 0.07)
    } else {
        p.surface_container_low
    };
    painter.rect_filled(rect, CornerRadius::same(16), bg);
    let border = if active {
        p.primary
    } else if applying {
        with_alpha(p.primary, 0.75)
    } else if hovered {
        with_alpha(p.primary, 0.55)
    } else {
        with_alpha(p.outline_variant, 0.35)
    };
    painter.rect_stroke(
        rect,
        CornerRadius::same(16),
        Stroke::new(if active { 2.0 } else { 1.0 }, border),
        StrokeKind::Inside,
    );

    let img_rect = egui::Rect::from_min_size(
        rect.min + Vec2::new(7.0, 7.0),
        Vec2::new((card_w - 14.0).max(20.0), img_h),
    );
    let radius = CornerRadius::same(11);

    let failed = app.thumb_failed(&entry.path);
    match app.thumb(&entry.path) {
        Some(tex) => {
            widgets::image_rounded(ui, tex, img_rect, radius);
        }
        None => {
            painter.rect_filled(img_rect, radius, p.surface_container_highest);
            let (glyph, color) = if failed {
                (icons::ALERT, with_alpha(p.on_surface_variant, 0.65))
            } else {
                (icons::IMAGE, with_alpha(p.on_surface_variant, 0.45))
            };
            painter.text(
                img_rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                widgets::icon_font(24.0),
                color,
            );
        }
    }

    if hovered && !active {
        painter.rect_filled(img_rect, radius, Color32::from_black_alpha(96));
        let (label, bg_pill, fg) = if applying {
            ("Aplicando…", p.primary_container, p.on_primary_container)
        } else {
            ("Aplicar wallpaper", p.primary, p.on_primary)
        };
        let g = painter.layout_no_wrap(label.to_string(), FontId::proportional(12.0), fg);
        let pill_w = g.size().x + 28.0;
        let pill = egui::Rect::from_center_size(img_rect.center(), Vec2::new(pill_w, 30.0));
        painter.rect_filled(pill, CornerRadius::same(15), bg_pill);
        painter.galley(
            egui::pos2(
                pill.center().x - g.size().x / 2.0,
                pill.center().y - g.size().y / 2.0,
            ),
            g,
            fg,
        );
    }

    if active || applying {
        let (txt, bg_b, fg_b) = if active {
            let fg = match p.mode {
                Mode::Dark => Color32::from_rgb(0x0a, 0x22, 0x12),
                Mode::Light => Color32::WHITE,
            };
            ("Ativo", widgets::ok_color(p), fg)
        } else {
            ("Aplicando…", p.primary, p.on_primary)
        };
        let g = painter.layout_no_wrap(txt.to_string(), FontId::proportional(10.5), fg_b);
        let w = g.size().x + 16.0;
        let r = egui::Rect::from_min_size(
            egui::pos2(img_rect.right() - 8.0 - w, img_rect.top() + 8.0),
            Vec2::new(w, 20.0),
        );
        painter.rect_filled(r, CornerRadius::same(10), bg_b);
        painter.galley(
            egui::pos2(r.left() + 8.0, r.center().y - g.size().y / 2.0),
            g,
            fg_b,
        );
    }

    let text_x = rect.left() + 11.0;
    let max_text_w = (card_w - 22.0).max(40.0);
    let name_galley = widgets::truncate_galley(
        ui,
        &entry.name,
        FontId::proportional(13.0),
        p.on_surface,
        max_text_w,
    );
    painter.galley(
        egui::pos2(text_x, img_rect.bottom() + 9.0),
        name_galley,
        p.on_surface,
    );
    let folder_name = entry
        .path
        .parent()
        .and_then(|d| d.file_name())
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut meta_parts: Vec<String> = Vec::new();
    if let Some((w, h)) = entry.dimensions {
        meta_parts.push(format!("{}×{}", w, h));
    }
    meta_parts.push(format_size(entry.size));
    if !folder_name.is_empty() {
        meta_parts.push(folder_name);
    }
    let meta = meta_parts.join(" · ");
    let meta_galley = widgets::truncate_galley(
        ui,
        &meta,
        FontId::proportional(10.5),
        p.on_surface_variant,
        max_text_w,
    );
    painter.galley(
        egui::pos2(text_x, img_rect.bottom() + 27.0),
        meta_galley,
        p.on_surface_variant,
    );

    if menu_apply {
        app.apply_wallpaper(&entry.path);
    } else if menu_open_folder {
        if let Some(parent) = entry.path.parent() {
            app.open_path(parent.to_path_buf(), true);
        }
    } else if menu_copy {
        ui.ctx().copy_text(entry.path.display().to_string());
        app.info("Caminho copiado para a área de transferência");
    } else if resp.clicked() && !active && !applying {
        app.apply_wallpaper(&entry.path);
    }
}

fn empty_state(
    app: &mut App,
    ui: &mut Ui,
    p: &Palette,
    scanning: bool,
    total_all: usize,
    folder_count: usize,
    query: &str,
) {
    let mut open_folders = false;
    let mut rescan = false;
    let mut clear_search = false;

    widgets::card(ui, p, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(8.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(62.0), Sense::hover());
            ui.painter()
                .circle_filled(rect.center(), 31.0, with_alpha(p.primary, 0.14));
            let glyph = if scanning && total_all == 0 {
                icons::WAIT
            } else if !query.is_empty() {
                icons::SEARCH
            } else {
                icons::FOLDER_IMAGE
            };
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                widgets::icon_font(27.0),
                p.primary,
            );
            ui.add_space(10.0);

            if scanning && total_all == 0 {
                ui.add(Label::new(
                    RichText::new("Procurando wallpapers…")
                        .size(16.0)
                        .strong()
                        .color(p.on_surface),
                ));
                ui.add_space(2.0);
                ui.add(Label::new(
                    RichText::new("Varrendo as pastas configuradas (até 4 níveis).")
                        .size(12.0)
                        .color(p.on_surface_variant),
                ));
                ui.add_space(10.0);
                ui.add(egui::Spinner::new().size(18.0).color(p.primary));
            } else if !query.is_empty() {
                ui.add(Label::new(
                    RichText::new(format!("Nada encontrado para “{}”", query))
                        .size(16.0)
                        .strong()
                        .color(p.on_surface),
                ));
                ui.add_space(2.0);
                ui.add(Label::new(
                    RichText::new("Tente outro termo ou limpe a busca.")
                        .size(12.0)
                        .color(p.on_surface_variant),
                ));
                ui.add_space(10.0);
                let w = button_width(ui, "Limpar busca", Some(icons::CLOSE));
                ui.horizontal(|ui| {
                    ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
                    if widgets::button(
                        ui,
                        p,
                        "Limpar busca",
                        Some(icons::CLOSE),
                        BtnKind::Tonal,
                    )
                    .clicked()
                    {
                        clear_search = true;
                    }
                });
            } else if folder_count == 0 {
                ui.add(Label::new(
                    RichText::new("Nenhuma pasta configurada")
                        .size(16.0)
                        .strong()
                        .color(p.on_surface),
                ));
                ui.add_space(2.0);
                ui.add(Label::new(
                    RichText::new("Adicione uma pasta com imagens para começar a trocar o wallpaper.")
                        .size(12.0)
                        .color(p.on_surface_variant),
                ));
                ui.add_space(10.0);
                let w = button_width(ui, "Adicionar pasta", Some(icons::FOLDER_PLUS));
                ui.horizontal(|ui| {
                    ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
                    if widgets::button(
                        ui,
                        p,
                        "Adicionar pasta",
                        Some(icons::FOLDER_PLUS),
                        BtnKind::Filled,
                    )
                    .clicked()
                    {
                        open_folders = true;
                    }
                });
            } else {
                ui.add(Label::new(
                    RichText::new("Nenhum wallpaper encontrado")
                        .size(16.0)
                        .strong()
                        .color(p.on_surface),
                ));
                ui.add_space(2.0);
                ui.add(
                    Label::new(
                        RichText::new(format!(
                            "As {} pastas configuradas não contêm imagens suportadas (PNG, JPG, WebP, BMP, GIF).",
                            folder_count
                        ))
                        .size(12.0)
                        .color(p.on_surface_variant),
                    )
                    .wrap(),
                );
                ui.add_space(10.0);
                let w1 = button_width(ui, "Gerenciar pastas", Some(icons::FOLDER));
                let w2 = button_width(ui, "Reescanear", Some(icons::REFRESH));
                ui.horizontal(|ui| {
                    ui.add_space(((ui.available_width() - (w1 + w2 + 8.0)) / 2.0).max(0.0));
                    if widgets::button(
                        ui,
                        p,
                        "Gerenciar pastas",
                        Some(icons::FOLDER),
                        BtnKind::Tonal,
                    )
                    .clicked()
                    {
                        open_folders = true;
                    }
                    if widgets::button(
                        ui,
                        p,
                        "Reescanear",
                        Some(icons::REFRESH),
                        BtnKind::Outlined,
                    )
                    .clicked()
                    {
                        rescan = true;
                    }
                });
            }
            ui.add_space(14.0);
        });
    });

    if open_folders {
        app.folders_open = true;
    }
    if rescan {
        app.rescan();
    }
    if clear_search {
        app.search.clear();
    }
}
