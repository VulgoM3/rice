//! Aba de wallpapers online (Wallhaven e Openverse) da página Wallpaper.

use crate::app::App;
use crate::backend::format_size;
use crate::online::{OnlineItem, OnlineSort, OnlineSource, RESOLUTIONS};
use crate::pages::button_width;
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, icons, BtnKind};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Label, Layout, RichText,
    Sense, Stroke, StrokeKind, Ui, Vec2,
};

pub fn draw(app: &mut App, ui: &mut Ui, p: &Palette) {
    egui::ScrollArea::vertical()
        .id_salt("wallpaper-online-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            draw_inner(app, ui, p);
        });
}

fn draw_inner(app: &mut App, ui: &mut Ui, p: &Palette) {
    let mut do_search: Option<u32> = None;
    let mut suggest_query: Option<String> = None;

    // ------------------------------------------------------------------
    // Card de busca / filtros
    // ------------------------------------------------------------------
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::GLOBE),
            "Baixar da internet",
            Some(
                "Pesquise wallpapers no Wallhaven ou no Openverse, baixe para a pasta de wallpapers e aplique na hora.",
            ),
        );

        // Linha 1: campo de busca + botão
        let search_w = 118.0;
        let btn_w = button_width(ui, "Buscar", Some(icons::SEARCH));
        let clear_w = if app.online.query.is_empty() { 0.0 } else { 38.0 };
        let input_w = (ui.available_width() - btn_w - clear_w - 22.0).max(160.0);
        let _ = search_w;
        let mut enter = false;
        let mut clear = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let resp = widgets::text_input(
                ui,
                p,
                &mut app.online.query,
                "Buscar wallpapers (ex.: cyberpunk, floresta, anime, espaço)…",
                Some(icons::SEARCH),
                input_w,
            );
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                enter = true;
            }
            if !app.online.query.is_empty()
                && widgets::icon_button(ui, p, icons::CLOSE, "Limpar busca").clicked()
            {
                clear = true;
            }
            let mut go = widgets::button(ui, p, "Buscar", Some(icons::SEARCH), BtnKind::Filled)
                .clicked();
            if enter {
                go = true;
            }
            if go {
                do_search = Some(1);
            }
        });
        if clear {
            app.online.query.clear();
            do_search = Some(1);
        }

        ui.add_space(10.0);

        // Linha 2: fonte + ordenação
        let source_opts: [(&str, &str); 2] = [
            ("", OnlineSource::Wallhaven.label()),
            ("", OnlineSource::Openverse.label()),
        ];
        let mut source_idx = match app.online.source {
            OnlineSource::Wallhaven => 0,
            OnlineSource::Openverse => 1,
        };
        let sort_opts: Vec<(&str, &str)> = OnlineSort::ALL
            .iter()
            .map(|s| ("", s.label()))
            .collect();
        let mut sort_idx = OnlineSort::ALL
            .iter()
            .position(|s| *s == app.online.sort)
            .unwrap_or(0);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.add(Label::new(
                RichText::new("Fonte")
                    .size(11.5)
                    .color(p.on_surface_variant),
            ));
            if widgets::segmented(ui, p, "online-source", &source_opts, &mut source_idx, 0.0) {
                app.online.source = OnlineSource::ALL[source_idx];
                do_search = Some(1);
            }
            ui.add_space(8.0);
            ui.add(Label::new(
                RichText::new("Ordenar")
                    .size(11.5)
                    .color(p.on_surface_variant),
            ));
            if widgets::segmented(ui, p, "online-sort", &sort_opts, &mut sort_idx, 0.0) {
                app.online.sort = OnlineSort::ALL[sort_idx];
                do_search = Some(1);
            }
        });

        ui.add_space(8.0);

        // Linha 3: resolução mínima
        let res_opts: Vec<(&str, &str)> = RESOLUTIONS.iter().map(|(l, _)| ("", *l)).collect();
        let mut res_idx = app.online.resolution_idx.min(RESOLUTIONS.len() - 1);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add(Label::new(
                RichText::new("Resolução mínima")
                    .size(11.5)
                    .color(p.on_surface_variant),
            ));
            if widgets::segmented(ui, p, "online-res", &res_opts, &mut res_idx, 0.0) {
                app.online.resolution_idx = res_idx;
                do_search = Some(1);
            }
        });

        ui.add_space(8.0);
        let dest = crate::config::shorten_home(&app.download_dir(), &app.paths.home);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add(Label::new(widgets::icon_rich(
                icons::FOLDER_DOWNLOAD,
                13.0,
                p.primary,
            )));
            ui.add(
                Label::new(
                    RichText::new(format!("Os downloads vão para {}", dest))
                        .size(11.0)
                        .color(p.on_surface_variant),
                )
                .wrap(),
            );
            ui.add(Label::new(
                RichText::new("·")
                    .size(11.0)
                    .color(p.on_surface_variant),
            ));
            ui.add(
                Label::new(
                    RichText::new(app.online.source.summary())
                        .size(11.0)
                        .color(p.on_surface_variant),
                )
                .wrap(),
            );
        });
    });

    if let Some(page) = do_search.take() {
        app.online_search(page);
    }

    ui.add_space(10.0);

    // ------------------------------------------------------------------
    // Cabeçalho dos resultados + grade
    // ------------------------------------------------------------------
    let snapshot: Vec<OnlineItem> = app.online.items.clone();
    let loading = app.online.loading;
    let loaded_once = app.online.loaded_once;
    let error = app.online.error.clone();
    let total = app.online.total;
    let page = app.online.page.max(1);
    let last_page = app.online.last_page.max(1);
    let query_empty = app.online.query.trim().is_empty();
    let source = app.online.source;

    if loaded_once && (!snapshot.is_empty() || loading) {
        let count_txt = if snapshot.is_empty() {
            "Buscando…".to_string()
        } else if total > 0 {
            format!(
                "{} {} encontrados · página {} de {}",
                total,
                if total == 1 { "wallpaper" } else { "wallpapers" },
                page,
                last_page
            )
        } else {
            format!("Página {} de {}", page, last_page)
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add(Label::new(
                RichText::new(count_txt)
                    .size(11.5)
                    .color(p.on_surface_variant),
            ));
            if loading {
                ui.add(egui::Spinner::new().size(13.0).color(p.primary));
                ui.add(Label::new(
                    RichText::new("Buscando…")
                        .size(11.0)
                        .color(p.on_surface_variant),
                ));
            }
        });
        ui.add_space(6.0);
    }

    let mut retry = false;
    if let Some(err) = &error {
        error_banner(ui, p, err, &mut retry);
    }
    if retry {
        app.online_search(1);
    }

    if snapshot.is_empty() {
        if loading && loaded_once {
            loading_state(ui, p);
        } else if loaded_once {
            empty_online_state(ui, p, query_empty, source, error.is_some(), last_page > 1);
        } else {
            initial_state(ui, p, &mut suggest_query);
        }
    } else {
        online_grid(app, ui, p, &snapshot);
        ui.add_space(10.0);
        pagination(app, ui, p);
    }

    // Sugestões do estado inicial disparam uma busca
    if let Some(q) = suggest_query {
        app.online.query = q;
        app.online_search(1);
    }
}

// ---------------------------------------------------------------------------
// Estados
// ---------------------------------------------------------------------------

fn initial_state(ui: &mut Ui, p: &Palette, suggest: &mut Option<String>) {
    widgets::card(ui, p, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(62.0), Sense::hover());
            ui.painter()
                .circle_filled(rect.center(), 31.0, with_alpha(p.primary, 0.14));
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                icons::WEB,
                widgets::icon_font(27.0),
                p.primary,
            );
            ui.add_space(10.0);
            ui.add(Label::new(
                RichText::new("Pesquise wallpapers na internet")
                    .size(16.0)
                    .strong()
                    .color(p.on_surface),
            ));
            ui.add_space(2.0);
            ui.add(
                Label::new(
                    RichText::new(
                        "Digite um termo acima e pressione Enter, ou escolha uma sugestão. Deixe o campo vazio e busque para ver os destaques.",
                    )
                    .size(12.0)
                    .color(p.on_surface_variant),
                )
                .wrap(),
            );
            ui.add_space(12.0);
        });
        let suggestions = [
            ("cyberpunk", "Cyberpunk"),
            ("natureza", "Natureza"),
            ("anime", "Anime"),
            ("espaço", "Espaço"),
            ("minimalista", "Minimalista"),
            ("carros", "Carros"),
        ];
        let gap = 8.0;
        let widths: Vec<f32> = suggestions
            .iter()
            .map(|(_, label)| button_width(ui, label, None))
            .collect();
        let _ = &widths;
        let total: f32 = widths.iter().sum::<f32>() + gap * (suggestions.len() as f32 - 1.0);
        let avail = ui.available_width();
        let rows: usize = if total > avail { 2 } else { 1 };
        let per_row = suggestions.len().div_ceil(rows);
        for chunk in suggestions.chunks(per_row) {
            let row_w: f32 = chunk
                .iter()
                .map(|(_, l)| button_width(ui, l, None) + gap)
                .sum::<f32>()
                - gap;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.add_space(((avail - row_w) / 2.0).max(0.0));
                for (term, label) in chunk {
                    if widgets::button(ui, p, label, None, BtnKind::Outlined).clicked() {
                        *suggest = Some((*term).to_string());
                    }
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(8.0);
    });
}

fn loading_state(ui: &mut Ui, p: &Palette) {
    widgets::card(ui, p, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(18.0);
            ui.add(egui::Spinner::new().size(22.0).color(p.primary));
            ui.add_space(10.0);
            ui.add(Label::new(
                RichText::new("Buscando wallpapers…")
                    .size(13.5)
                    .strong()
                    .color(p.on_surface),
            ));
            ui.add_space(2.0);
            ui.add(Label::new(
                RichText::new("Consultando os servidores e baixando as miniaturas.")
                    .size(11.5)
                    .color(p.on_surface_variant),
            ));
            ui.add_space(18.0);
        });
    });
}

fn empty_online_state(
    ui: &mut Ui,
    p: &Palette,
    query_empty: bool,
    source: OnlineSource,
    had_error: bool,
    multi_page: bool,
) {
    widgets::card(ui, p, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(58.0), Sense::hover());
            ui.painter()
                .circle_filled(rect.center(), 29.0, with_alpha(p.primary, 0.14));
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                icons::IMAGE_SEARCH,
                widgets::icon_font(25.0),
                p.primary,
            );
            ui.add_space(10.0);
            if had_error {
                ui.add(Label::new(
                    RichText::new("Não foi possível concluir a busca")
                        .size(15.0)
                        .strong()
                        .color(p.on_surface),
                ));
                ui.add_space(2.0);
                ui.add(
                    Label::new(
                        RichText::new("Veja a mensagem de erro acima e tente novamente.")
                            .size(12.0)
                            .color(p.on_surface_variant),
                    )
                    .wrap(),
                );
            } else if multi_page {
                ui.add(Label::new(
                    RichText::new("Nenhum resultado nesta página")
                        .size(15.0)
                        .strong()
                        .color(p.on_surface),
                ));
                ui.add_space(2.0);
                ui.add(
                    Label::new(
                        RichText::new("Volte para a página anterior ou faça uma nova busca.")
                            .size(12.0)
                            .color(p.on_surface_variant),
                    )
                    .wrap(),
                );
            } else {
                let title = if query_empty {
                    "Nenhum destaque disponível agora"
                } else {
                    "Nenhum wallpaper encontrado"
                };
                ui.add(Label::new(
                    RichText::new(title)
                        .size(15.0)
                        .strong()
                        .color(p.on_surface),
                ));
                ui.add_space(2.0);
                let hint = match source {
                    OnlineSource::Wallhaven => {
                        if query_empty {
                            "Tente digitar um termo ou mudar a ordenação e a resolução mínima."
                        } else {
                            "Tente outro termo, diminuir a resolução mínima ou mudar a ordenação."
                        }
                    }
                    OnlineSource::Openverse => {
                        "O Openverse funciona melhor com termos em inglês (ex.: forest, city, space) e imagens grandes. Tente outro termo ou o Wallhaven."
                    }
                };
                ui.add(
                    Label::new(
                        RichText::new(hint)
                            .size(12.0)
                            .color(p.on_surface_variant),
                    )
                    .wrap(),
                );
            }
            ui.add_space(14.0);
        });
    });
}

fn error_banner(ui: &mut Ui, p: &Palette, err: &str, retry: &mut bool) {
    egui::Frame::new()
        .fill(with_alpha(p.error, 0.10))
        .corner_radius(CornerRadius::same(12))
        .stroke(Stroke::new(1.0, with_alpha(p.error, 0.45)))
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.add(Label::new(widgets::icon_rich(icons::ALERT, 15.0, p.error)));
                let text_w = (ui.available_width() - 120.0).max(120.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_w, 30.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.add(
                            Label::new(RichText::new(err).size(12.0).color(p.error)).wrap(),
                        );
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, p, "Tentar de novo", Some(icons::REFRESH), BtnKind::Outlined)
                        .clicked()
                    {
                        *retry = true;
                    }
                });
            });
        });
    ui.add_space(8.0);
}

// ---------------------------------------------------------------------------
// Grade de resultados
// ---------------------------------------------------------------------------

fn online_grid(app: &mut App, ui: &mut Ui, p: &Palette, items: &[OnlineItem]) {
    let avail_w = ui.available_width();
    let gap = 14.0;
    let min_w = 246.0;
    let cols = (((avail_w + gap) / (min_w + gap)).floor() as usize).clamp(1, 6);
    let card_w = ((avail_w - gap * (cols as f32 - 1.0)) / cols as f32)
        .floor()
        .max(200.0);
    let img_h = ((card_w - 14.0) * 9.0 / 16.0).round();
    let card_h = img_h + 98.0;

    ui.spacing_mut().item_spacing.y = gap;
    let total_rows = items.len().div_ceil(cols);
    // A página já rola no ScrollArea externo (ou no container do app): sem scroll interno.
    for row in 0..total_rows {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for col in 0..cols {
                let idx = row * cols + col;
                if idx >= items.len() {
                    break;
                }
                let item = &items[idx];
                app.ensure_online_thumb(item);
                draw_online_card(app, ui, p, item, card_w, card_h, img_h);
            }
        });
    }
}

fn draw_online_card(
    app: &mut App,
    ui: &mut Ui,
    p: &Palette,
    item: &OnlineItem,
    card_w: f32,
    card_h: f32,
    img_h: f32,
) {
    let key = item.key();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::hover());
    let hovered = resp.hovered();
    let downloading = app.online.downloading.get(&key).copied();
    let painter = ui.painter().clone();
    let bg = if hovered {
        widgets::blend(p.surface_container_low, p.primary, 0.06)
    } else {
        p.surface_container_low
    };
    painter.rect_filled(rect, CornerRadius::same(16), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(16),
        Stroke::new(
            1.0,
            if hovered {
                with_alpha(p.primary, 0.45)
            } else {
                with_alpha(p.outline_variant, 0.35)
            },
        ),
        StrokeKind::Inside,
    );

    let img_rect = egui::Rect::from_min_size(
        rect.min + Vec2::new(7.0, 7.0),
        Vec2::new((card_w - 14.0).max(20.0), img_h),
    );
    let radius = CornerRadius::same(11);

    let failed = app.online_thumb_failed(&key);
    let tex_opt = app.online_thumb(&key);
    match tex_opt {
        Some(tex) => widgets::image_rounded(ui, tex, img_rect, radius),
        None => {
            painter.rect_filled(img_rect, radius, p.surface_container_highest);
            let (glyph, color) = if failed {
                (icons::ALERT, with_alpha(p.on_surface_variant, 0.6))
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
            if !failed && hovered {
                painter.text(
                    egui::pos2(img_rect.center().x, img_rect.center().y + 22.0),
                    Align2::CENTER_CENTER,
                    "carregando miniatura…",
                    FontId::proportional(10.5),
                    with_alpha(p.on_surface_variant, 0.8),
                );
            }
        }
    }

    // Selo de licença / fonte no canto superior esquerdo da imagem
    let badge_txt = match item.source {
        OnlineSource::Wallhaven => "Wallhaven".to_string(),
        OnlineSource::Openverse => item
            .license
            .clone()
            .unwrap_or_else(|| "Openverse".to_string()),
    };
    if !badge_txt.is_empty() {
        let g = painter.layout_no_wrap(badge_txt, FontId::proportional(9.5), Color32::WHITE);
        let w = g.size().x + 12.0;
        let r = egui::Rect::from_min_size(
            img_rect.min + Vec2::new(6.0, 6.0),
            Vec2::new(w, 18.0),
        );
        painter.rect_filled(r, CornerRadius::same(9), Color32::from_black_alpha(140));
        painter.galley(
            egui::pos2(r.left() + 6.0, r.center().y - g.size().y / 2.0),
            g,
            Color32::WHITE,
        );
    }

    // Overlay de download em andamento
    if let Some(apply) = downloading {
        painter.rect_filled(img_rect, radius, Color32::from_black_alpha(140));
        let label = if apply {
            "Baixando e aplicando…"
        } else {
            "Baixando…"
        };
        painter.text(
            egui::pos2(img_rect.center().x, img_rect.center().y - 4.0),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(12.0),
            Color32::WHITE,
        );
    }

    // Link para abrir a página original (canto superior direito da imagem)
    let link_rect = egui::Rect::from_min_size(
        egui::pos2(img_rect.right() - 30.0, img_rect.top() + 6.0),
        Vec2::splat(24.0),
    );
    let link_id = ui.scope_id().with(("online-link", &key));
    let link_resp = ui.interact(link_rect, link_id, Sense::click());
    if !item.page_url.is_empty() {
        painter.rect_filled(
            link_rect,
            CornerRadius::same(8),
            if link_resp.hovered() {
                with_alpha(p.primary, 0.95)
            } else {
                Color32::from_black_alpha(140)
            },
        );
        painter.text(
            link_rect.center(),
            Align2::CENTER_CENTER,
            icons::OPEN_NEW,
            widgets::icon_font(13.0),
            Color32::WHITE,
        );
        let link_resp = link_resp.on_hover_cursor(CursorIcon::PointingHand);
        if link_resp.clicked() {
            app.open_url(&item.page_url);
        }
        link_resp.on_hover_text("Abrir página original no navegador");
    }

    // Textos
    let text_x = rect.left() + 11.0;
    let max_text_w = (card_w - 22.0).max(40.0);
    let title_galley = widgets::truncate_galley(
        ui,
        &item.title,
        FontId::proportional(12.5),
        p.on_surface,
        max_text_w,
    );
    painter.galley(
        egui::pos2(text_x, img_rect.bottom() + 8.0),
        title_galley,
        p.on_surface,
    );

    let mut meta_parts: Vec<String> = Vec::new();
    if item.width > 0 && item.height > 0 {
        meta_parts.push(format!("{}×{}", item.width, item.height));
    }
    if let Some(sz) = item.file_size {
        if sz > 0 {
            meta_parts.push(format_size(sz));
        }
    }
    meta_parts.push(item.source.label().to_string());
    let meta = meta_parts.join(" · ");
    let meta_galley = widgets::truncate_galley(
        ui,
        &meta,
        FontId::proportional(10.5),
        p.on_surface_variant,
        max_text_w,
    );
    painter.galley(
        egui::pos2(text_x, img_rect.bottom() + 25.0),
        meta_galley,
        p.on_surface_variant,
    );

    let author = match &item.license {
        Some(lic) if !lic.is_empty() && item.source == OnlineSource::Openverse => {
            format!("{} · {}", item.author, lic)
        }
        _ => item.author.clone(),
    };
    let author_galley = widgets::truncate_galley(
        ui,
        &author,
        FontId::proportional(10.0),
        with_alpha(p.on_surface_variant, 0.85),
        max_text_w,
    );
    painter.galley(
        egui::pos2(text_x, img_rect.bottom() + 40.0),
        author_galley,
        with_alpha(p.on_surface_variant, 0.85),
    );

    // Botões
    let btn_h = 30.0;
    let btn_y = rect.bottom() - 7.0 - btn_h;
    let btn_area = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 8.0, btn_y),
        egui::pos2(rect.right() - 8.0, rect.bottom() - 7.0),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(btn_area)
            .layout(Layout::left_to_right(Align::Center)),
    );
    child.spacing_mut().item_spacing.x = 6.0;
    let mut dl_clicked = false;
    let mut dl_apply_clicked = false;
    let dl_w = button_width(&child, "Baixar", Some(icons::DOWNLOAD));
    let apply_w = button_width(&child, "Baixar e aplicar", Some(icons::CHECK));
    let fits = dl_w + apply_w + 6.0 <= btn_area.width();
    if let Some(apply) = downloading {
        let label = if apply { "Baixando e aplicando…" } else { "Baixando…" };
        let _ = child.add(
            Label::new(RichText::new(label).size(11.5).color(p.primary)),
        );
    } else if fits {
        if widgets::button(
            &mut child,
            p,
            "Baixar",
            Some(icons::DOWNLOAD),
            BtnKind::Outlined,
        )
        .clicked()
        {
            dl_clicked = true;
        }
        if widgets::button(
            &mut child,
            p,
            "Baixar e aplicar",
            Some(icons::CHECK),
            BtnKind::Filled,
        )
        .clicked()
        {
            dl_apply_clicked = true;
        }
    } else {
        // Cartões estreitos: botão de baixar + ícone de baixar e aplicar.
        if widgets::button(
            &mut child,
            p,
            "Baixar",
            Some(icons::DOWNLOAD),
            BtnKind::Outlined,
        )
        .clicked()
        {
            dl_clicked = true;
        }
        let apply_resp = widgets::icon_button(
            &mut child,
            p,
            icons::CHECK,
            "Baixar e aplicar como wallpaper",
        );
        if apply_resp.clicked() {
            dl_apply_clicked = true;
        }
    }
    let _ = btn_h;

    if dl_clicked {
        app.online_download(item, false);
    } else if dl_apply_clicked {
        app.online_download(item, true);
    }
}

// ---------------------------------------------------------------------------
// Paginação
// ---------------------------------------------------------------------------

fn pagination(app: &mut App, ui: &mut Ui, p: &Palette) {
    let page = app.online.page.max(1);
    let last_page = app.online.last_page.max(1);
    let loading = app.online.loading;
    let total = app.online.total;
    let mut go: Option<u32> = None;

    widgets::card_small(ui, p, |ui| {
        let total_w = ui.available_width();
        ui.allocate_ui_with_layout(
            Vec2::new(total_w, 34.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                let prev_enabled = page > 1 && !loading;
                let next_enabled = page < last_page && !loading;
                if nav_button(
                    ui,
                    p,
                    "Anterior",
                    Some(icons::CHEVRON_LEFT),
                    prev_enabled,
                ) {
                    go = Some(page.saturating_sub(1));
                }
                ui.add_space(6.0);
                ui.add(Label::new(
                    RichText::new(format!("Página {} de {}", page, last_page))
                        .size(12.5)
                        .color(p.on_surface),
                ));
                ui.add_space(6.0);
                if nav_button(
                    ui,
                    p,
                    "Próxima",
                    Some(icons::CHEVRON_RIGHT),
                    next_enabled,
                ) {
                    go = Some(page + 1);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if loading {
                        ui.add(egui::Spinner::new().size(14.0).color(p.primary));
                    } else if total > 0 {
                        ui.add(Label::new(
                            RichText::new(format!("{} resultados", total))
                                .size(11.5)
                                .color(p.on_surface_variant),
                        ));
                    }
                });
            },
        );
    });

    if let Some(pg) = go {
        app.online_search(pg);
    }
}

/// Botão de navegação com estado desabilitado visual.
fn nav_button(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    glyph: Option<&str>,
    enabled: bool,
) -> bool {
    let font = FontId::proportional(13.0);
    let ifont = widgets::icon_font(14.0);
    let fg = if enabled {
        p.on_surface
    } else {
        with_alpha(p.on_surface_variant, 0.5)
    };
    let text_w = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), fg)
        .size()
        .x;
    let icon_w = glyph
        .map(|g| {
            ui.painter()
                .layout_no_wrap(g.to_string(), ifont.clone(), fg)
                .size()
                .x
                + 6.0
        })
        .unwrap_or(0.0);
    let w = text_w + icon_w + 26.0;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), sense);
    let hovered = enabled && resp.hovered();
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(11),
        if hovered {
            with_alpha(p.primary, 0.12)
        } else {
            Color32::TRANSPARENT
        },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(11),
        Stroke::new(
            1.0,
            if enabled {
                with_alpha(p.outline_variant, 0.85)
            } else {
                with_alpha(p.outline_variant, 0.35)
            },
        ),
        StrokeKind::Inside,
    );
    let content_w = text_w + icon_w;
    let start_x = rect.center().x - content_w / 2.0;
    if let Some(g) = glyph {
        painter.text(
            egui::pos2(start_x, rect.center().y),
            Align2::LEFT_CENTER,
            g,
            ifont,
            fg,
        );
    }
    painter.text(
        egui::pos2(start_x + icon_w, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        fg,
    );
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
    } else {
        false
    }
}
