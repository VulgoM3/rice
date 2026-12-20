//! Página de atalhos de teclado (binds.lua do Hyprland).

use crate::app::{App, CaptureTarget, Page};
use crate::pages::{apply_footer, page_title, FooterState};
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, icons, BtnKind};
use eframe::egui::{
    self, Align, Align2, CornerRadius, FontFamily, FontId, Label, Layout, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

pub fn draw(app: &mut App, ui: &mut Ui, p: &Palette) {
    page_title(ui, p, Page::Shortcuts.title(), Page::Shortcuts.subtitle());

    handle_capture(app, ui);

    let query = app.bind_filter.trim().to_lowercase();
    let filtered: Vec<usize> = app
        .binds
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            query.is_empty()
                || b.combo.to_lowercase().contains(&query)
                || b.label.to_lowercase().contains(&query)
                || b.detail.to_lowercase().contains(&query)
                || b.section.to_lowercase().contains(&query)
        })
        .map(|(i, _)| i)
        .collect();
    let total_binds = app.binds.len();

    // ------------------------------------------------------------------
    // Cabeçalho + editor + lista
    // ------------------------------------------------------------------
    let mut start_edit: Option<usize> = None;
    let mut ask_remove: Option<usize> = None;
    let mut confirm_remove_now: Option<usize> = None;
    let mut cancel_remove = false;
    let mut toggle_add = false;
    let mut save_edit = false;
    let mut cancel_edit = false;
    let mut save_new = false;
    let mut toggle_capture: Option<CaptureTarget> = None;

    widgets::card(ui, p, |ui| {
        // Cabeçalho da lista
        let avail = ui.available_width();
        let add_w = crate::pages::button_width(ui, "Adicionar atalho", Some(icons::PLUS));
        let count_txt = if query.is_empty() {
            format!(
                "{} {}",
                total_binds,
                if total_binds == 1 { "atalho" } else { "atalhos" }
            )
        } else {
            format!("{} de {} atalhos", filtered.len(), total_binds)
        };
        let count_w = 108.0;
        let clear_w = if app.bind_filter.is_empty() { 0.0 } else { 40.0 };
        let input_w = (avail - add_w - count_w - clear_w - 26.0).clamp(160.0, 380.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let _ = widgets::text_input(
                ui,
                p,
                &mut app.bind_filter,
                "Filtrar por tecla, ação ou comando…",
                Some(icons::SEARCH),
                input_w,
            );
            if !app.bind_filter.is_empty()
                && widgets::icon_button(ui, p, icons::CLOSE, "Limpar filtro").clicked()
            {
                app.bind_filter.clear();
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
                let kind = if app.adding_bind {
                    BtnKind::Tonal
                } else {
                    BtnKind::Filled
                };
                if widgets::button(ui, p, "Adicionar atalho", Some(icons::PLUS), kind).clicked() {
                    toggle_add = true;
                }
            });
        });

        ui.add_space(4.0);
        ui.add(
            Label::new(
                RichText::new(
                    "Os atalhos ficam em ~/.config/hypr/config/binds.lua. Atalhos gerados por loops (ex.: workspaces 1–10) não aparecem na lista e são preservados.",
                )
                .size(11.0)
                .color(p.on_surface_variant),
            )
            .wrap(),
        );

        // ----- Editor: editar atalho existente -----
        if let Some(line) = app.editing_bind {
            if let Some(bind) = app.binds.iter().find(|b| b.line == line).cloned() {
                ui.add_space(10.0);
                editor_frame(ui, p, |ui| {
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                        ui.painter().rect_filled(
                            rect,
                            CornerRadius::same(9),
                            with_alpha(p.primary, 0.16),
                        );
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            icons::PENCIL,
                            widgets::icon_font(15.0),
                            p.primary,
                        );
                        ui.add_space(2.0);
                        ui.vertical(|ui| {
                            ui.add(Label::new(
                                RichText::new("Editando atalho")
                                    .size(13.5)
                                    .strong()
                                    .color(p.on_surface),
                            ));
                            ui.add(
                                Label::new(
                                    RichText::new(format!("{} · {}", bind.label, bind.detail))
                                        .size(11.0)
                                        .color(p.on_surface_variant),
                                )
                                .truncate(),
                            );
                        });
                    });
                    ui.add_space(8.0);
                    combo_field_row(
                        app,
                        ui,
                        p,
                        "Combinação",
                        CaptureTarget::Edit,
                        &mut toggle_capture,
                        &mut save_edit,
                    );
                    if let Some(err) = &app.edit_error {
                        error_line(ui, p, err);
                    }
                    if app.capturing.map(|c| c.target) == Some(CaptureTarget::Edit) {
                        capture_hint(ui, p);
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if widgets::button(ui, p, "Salvar", Some(icons::CHECK), BtnKind::Filled)
                            .clicked()
                        {
                            save_edit = true;
                        }
                        if widgets::button(ui, p, "Cancelar", Some(icons::CLOSE), BtnKind::Outlined)
                            .clicked()
                        {
                            cancel_edit = true;
                        }
                    });
                });
            } else {
                app.editing_bind = None;
                app.capturing = None;
            }
        }

        // ----- Editor: adicionar novo atalho -----
        if app.adding_bind {
            ui.add_space(10.0);
            editor_frame(ui, p, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    ui.painter().rect_filled(
                        rect,
                        CornerRadius::same(9),
                        with_alpha(p.primary, 0.16),
                    );
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        icons::PLUS,
                        widgets::icon_font(15.0),
                        p.primary,
                    );
                    ui.add_space(2.0);
                    ui.add(Label::new(
                        RichText::new("Novo atalho")
                            .size(13.5)
                            .strong()
                            .color(p.on_surface),
                    ));
                });
                ui.add_space(8.0);
                combo_field_row(
                    app,
                    ui,
                    p,
                    "Combinação",
                    CaptureTarget::New,
                    &mut toggle_capture,
                    &mut save_new,
                );
                if app.capturing.map(|c| c.target) == Some(CaptureTarget::New) {
                    capture_hint(ui, p);
                }
                ui.add_space(6.0);
                let label_w = 132.0;
                let cmd_w = (ui.available_width() - label_w - 8.0).max(160.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.allocate_ui_with_layout(
                        Vec2::new(label_w, 34.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add(Label::new(
                                RichText::new("Comando").size(13.0).color(p.on_surface),
                            ));
                        },
                    );
                    let resp = widgets::text_input(
                        ui,
                        p,
                        &mut app.new_command,
                        "ex.: kitty btop, grim -g \"$(slurp)\"",
                        None,
                        cmd_w,
                    );
                    if resp.lost_focus()
                        && ui.input(|i| i.key_pressed(egui::Key::Enter))
                        && app.capturing.is_none()
                    {
                        save_new = true;
                    }
                });
                ui.add(
                    Label::new(
                        RichText::new(
                            "O comando roda pelo shell do Hyprland via hl.dsp.exec_cmd(\"...\").",
                        )
                        .size(11.0)
                        .color(p.on_surface_variant),
                    )
                    .wrap(),
                );
                if let Some(err) = &app.new_error {
                    error_line(ui, p, err);
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if widgets::button(ui, p, "Adicionar", Some(icons::CHECK), BtnKind::Filled)
                        .clicked()
                    {
                        save_new = true;
                    }
                    if widgets::button(ui, p, "Cancelar", Some(icons::CLOSE), BtnKind::Outlined)
                        .clicked()
                    {
                        cancel_edit = true;
                    }
                });
            });
        }

        ui.add_space(10.0);

        // ----- Lista de atalhos -----
        if app.binds.is_empty() {
            empty_note(
                ui,
                p,
                "Nenhum atalho simples encontrado em binds.lua.",
            );
        } else if filtered.is_empty() {
            empty_note(
                ui,
                p,
                &format!("Nenhum atalho corresponde ao filtro “{}”.", app.bind_filter.trim()),
            );
        } else {
            let mut last_section: Option<String> = None;
            for idx in &filtered {
                let Some(bind) = app.binds.get(*idx).cloned() else {
                    continue;
                };
                if query.is_empty() && last_section.as_deref() != Some(bind.section.as_str()) {
                    widgets::section_label(ui, p, &bind.section);
                    last_section = Some(bind.section.clone());
                }
                if app.confirm_remove == Some(bind.line) {
                    // confirmação inline
                    egui::Frame::new()
                        .fill(with_alpha(p.error, 0.10))
                        .corner_radius(CornerRadius::same(12))
                        .stroke(Stroke::new(1.0, with_alpha(p.error, 0.45)))
                        .inner_margin(egui::Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            let row_w = ui.available_width();
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                ui.allocate_ui_with_layout(
                                    Vec2::new(210.0, 32.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| draw_combo(ui, p, &bind.combo, 206.0),
                                );
                                let btns_w = 200.0;
                                let text_w = (row_w - 210.0 - btns_w - 22.0).max(100.0);
                                ui.allocate_ui_with_layout(
                                    Vec2::new(text_w, 36.0),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        ui.set_min_width(text_w);
                                        ui.spacing_mut().item_spacing.y = 1.0;
                                        ui.add(
                                            Label::new(
                                                RichText::new(format!(
                                                    "Remover “{}”?",
                                                    bind.label
                                                ))
                                                .size(12.5)
                                                .strong()
                                                .color(p.on_surface),
                                            )
                                            .truncate(),
                                        );
                                        ui.add(
                                            Label::new(
                                                RichText::new(&bind.combo)
                                                    .size(11.0)
                                                    .family(FontFamily::Monospace)
                                                    .color(p.on_surface_variant),
                                            )
                                            .truncate(),
                                        );
                                    },
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if widgets::button(
                                        ui,
                                        p,
                                        "Remover",
                                        Some(icons::TRASH),
                                        BtnKind::Danger,
                                    )
                                    .clicked()
                                    {
                                        confirm_remove_now = Some(bind.line);
                                    }
                                    if widgets::button(
                                        ui,
                                        p,
                                        "Cancelar",
                                        None,
                                        BtnKind::Outlined,
                                    )
                                    .clicked()
                                    {
                                        cancel_remove = true;
                                    }
                                });
                            });
                        });
                } else {
                    egui::Frame::new()
                        .fill(p.surface_container_low)
                        .corner_radius(CornerRadius::same(12))
                        .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.28)))
                        .inner_margin(egui::Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            let row_w = ui.available_width();
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                ui.allocate_ui_with_layout(
                                    Vec2::new(210.0, 34.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| draw_combo(ui, p, &bind.combo, 206.0),
                                );
                                let right_w = 76.0;
                                let text_w = (row_w - 210.0 - right_w - 22.0).max(100.0);
                                ui.allocate_ui_with_layout(
                                    Vec2::new(text_w, 36.0),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        ui.set_min_width(text_w);
                                        ui.spacing_mut().item_spacing.y = 1.0;
                                        ui.add(
                                            Label::new(
                                                RichText::new(&bind.label)
                                                    .size(12.5)
                                                    .strong()
                                                    .color(p.on_surface),
                                            )
                                            .truncate(),
                                        );
                                        ui.add(
                                            Label::new(
                                                RichText::new(&bind.detail)
                                                    .size(11.0)
                                                    .family(FontFamily::Monospace)
                                                    .color(p.on_surface_variant),
                                            )
                                            .truncate(),
                                        );
                                    },
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if widgets::icon_button_danger(
                                        ui,
                                        p,
                                        icons::TRASH,
                                        "Remover atalho",
                                    )
                                    .clicked()
                                    {
                                        ask_remove = Some(bind.line);
                                    }
                                    if widgets::icon_button(
                                        ui,
                                        p,
                                        icons::PENCIL,
                                        "Alterar combinação de teclas",
                                    )
                                    .clicked()
                                    {
                                        start_edit = Some(*idx);
                                    }
                                });
                            });
                        });
                }
                ui.add_space(5.0);
            }
        }
    });

    // ----- Ações da lista / editor -----
    if toggle_add {
        app.capturing = None;
        app.editing_bind = None;
        app.edit_error = None;
        app.adding_bind = !app.adding_bind;
        app.new_combo.clear();
        app.new_command.clear();
        app.new_error = None;
        app.confirm_remove = None;
    }
    if let Some(idx) = start_edit {
        if let Some(bind) = app.binds.get(idx).cloned() {
            app.capturing = None;
            app.adding_bind = false;
            app.new_error = None;
            app.editing_bind = Some(bind.line);
            app.edit_combo = bind.combo.clone();
            app.edit_error = None;
            app.confirm_remove = None;
        }
    }
    if let Some(t) = toggle_capture {
        if app.capturing.map(|c| c.target) == Some(t) {
            app.capturing = None;
        } else {
            app.capturing = Some(crate::app::CaptureState {
                target: t,
                super_down: false,
            });
        }
    }
    if cancel_edit {
        app.editing_bind = None;
        app.adding_bind = false;
        app.edit_error = None;
        app.new_error = None;
        app.capturing = None;
    }
    if save_edit {
        if let Some(line) = app.editing_bind {
            let combo = app.edit_combo.clone();
            match app.modify_bind_combo(line, &combo) {
                Ok(()) => {
                    app.editing_bind = None;
                    app.edit_error = None;
                    app.capturing = None;
                    // se o índice da linha mudou, fecha o editor
                    app.confirm_remove = None;
                }
                Err(e) => {
                    app.edit_error = Some(e);
                }
            }
        }
    }
    if save_new && app.capturing.is_none() {
        let combo = app.new_combo.clone();
        let cmd = app.new_command.clone();
        match app.create_bind(&combo, &cmd) {
            Ok(()) => {
                app.adding_bind = false;
                app.new_combo.clear();
                app.new_command.clear();
                app.new_error = None;
                app.capturing = None;
            }
            Err(e) => {
                app.new_error = Some(e);
            }
        }
    }
    if let Some(line) = ask_remove {
        app.confirm_remove = Some(line);
    }
    if cancel_remove {
        app.confirm_remove = None;
    }
    if let Some(line) = confirm_remove_now {
        match app.delete_bind(line) {
            Ok(()) => {
                app.confirm_remove = None;
                if app.editing_bind == Some(line) {
                    app.editing_bind = None;
                }
            }
            Err(e) => {
                app.confirm_remove = None;
                app.error(e);
            }
        }
    }
    // se o editor de edição sumiu (ex.: reload externo), limpa captura
    if app.editing_bind.is_none()
        && app.capturing.map(|c| c.target) == Some(CaptureTarget::Edit)
    {
        app.capturing = None;
    }

    ui.add_space(12.0);

    // ----- Rodapé: salvar / aplicar -----
    let waiting = app.hypr_waiting_reload();
    let reloading = app.hypr_reloading;
    let saved_flash = app.hypr_saved_flash();
    let mut auto = app.auto_reload_hypr;
    let mut apply_clicked = false;
    widgets::card(ui, p, |ui| {
        apply_clicked = apply_footer(
            ui,
            p,
            FooterState {
                auto: &mut auto,
                dirty: false,
                waiting_reload: waiting,
                reloading,
                saved_flash,
                label: "Hyprland",
            },
        );
        ui.add_space(8.0);
        ui.add(
            Label::new(
                RichText::new(
                    "Cada alteração é validada com luac -p e salva de forma atômica em ~/.config/hypr/config/binds.lua (o resto do arquivo é preservado). O Hyprland recarrega e o app confere hyprctl configerrors.",
                )
                .size(11.0)
                .color(p.on_surface_variant),
            )
            .wrap(),
        );
    });
    app.auto_reload_hypr = auto;
    if apply_clicked {
        app.hypr_apply_now();
    }
}

// ---------------------------------------------------------------------------
// Editor helpers
// ---------------------------------------------------------------------------

fn editor_frame<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(p.surface_container_low)
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(1.0, with_alpha(p.primary, 0.45)))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn combo_field_row(
    app: &mut App,
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    target: CaptureTarget,
    toggle_capture: &mut Option<CaptureTarget>,
    save_action: &mut bool,
) {
    let label_w = 132.0;
    let capture_w = crate::pages::button_width(ui, "Capturar teclas", Some(icons::RECORD));
    let input_w = (ui.available_width() - label_w - capture_w - 22.0).clamp(150.0, 360.0);
    let capturing = app.capturing.map(|c| c.target) == Some(target);
    let mut enter = false;
    let capture_was_active = app.capturing.is_some();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.allocate_ui_with_layout(
            Vec2::new(label_w, 34.0),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add(Label::new(
                    RichText::new(label).size(13.0).color(p.on_surface),
                ));
            },
        );
        let value = match target {
            CaptureTarget::Edit => &mut app.edit_combo,
            CaptureTarget::New => &mut app.new_combo,
        };
        let resp = widgets::text_input(
            ui,
            p,
            value,
            "ex.: SUPER + SHIFT + W",
            Some(icons::KEYBOARD),
            input_w,
        );
        if resp.lost_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter))
            && app.capturing.is_none()
        {
            enter = true;
        }
        let kind = if capturing {
            BtnKind::Tonal
        } else {
            BtnKind::Outlined
        };
        let btn_label = if capturing { "Capturando…" } else { "Capturar teclas" };
        if widgets::button(ui, p, btn_label, Some(icons::RECORD), kind).clicked() {
            *toggle_capture = Some(target);
        }
    });
    if enter && !capture_was_active {
        *save_action = true;
    }
}

fn capture_hint(ui: &mut Ui, p: &Palette) {
    egui::Frame::new()
        .fill(with_alpha(p.primary, 0.12))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                widgets::dot(ui.painter(), rect.center(), 4.5, p.primary);
                ui.add(
                    Label::new(
                        RichText::new(
                            "Pressione a combinação agora (Esc cancela). Se o Hyprland interceptar a combinação, digite-a manualmente no campo acima.",
                        )
                        .size(11.5)
                        .color(p.on_surface),
                    )
                    .wrap(),
                );
            });
        });
}

fn error_line(ui: &mut Ui, p: &Palette, msg: &str) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.add(Label::new(widgets::icon_rich(icons::ALERT, 13.0, p.error)));
        ui.add(
            Label::new(RichText::new(msg).size(11.5).color(p.error))
                .wrap(),
        );
    });
}

fn empty_note(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(6.0);
    ui.add(
        Label::new(
            RichText::new(text)
                .size(12.0)
                .color(p.on_surface_variant),
        )
        .wrap(),
    );
    ui.add_space(4.0);
}

/// Desenha a combinação como "keycaps" (SUPER + SHIFT + W).
fn draw_combo(ui: &mut Ui, p: &Palette, combo: &str, max_w: f32) {
    let tokens: Vec<&str> = combo
        .split('+')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let font = FontId::monospace(11.5);
    let (widths, total): (Vec<(f32, std::sync::Arc<egui::Galley>)>, f32) = {
        let painter = ui.painter();
        let mut widths = Vec::new();
        let mut total = 0.0f32;
        for (i, tok) in tokens.iter().enumerate() {
            let g = painter.layout_no_wrap((*tok).to_string(), font.clone(), p.on_surface);
            let w = (g.size().x + 16.0).max(26.0);
            widths.push((w, g));
            total += w;
            if i > 0 {
                total += 10.0;
            }
        }
        (widths, total)
    };
    if tokens.is_empty() {
        let _ = ui.allocate_exact_size(Vec2::new(1.0, 28.0), Sense::hover());
        return;
    }
    let w = total.min(max_w).max(1.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::hover());
    if total > max_w {
        let g = widgets::truncate_galley(
            ui,
            combo,
            FontId::proportional(12.5),
            p.on_surface,
            max_w,
        );
        let y = rect.center().y - g.size().y / 2.0;
        ui.painter().galley(egui::pos2(rect.left(), y), g, p.on_surface);
        return;
    }
    let painter = ui.painter().clone();
    let mut x = rect.left();
    for (i, (tok, (w, g))) in tokens.iter().zip(widths.into_iter()).enumerate() {
        let _ = tok;
        if i > 0 {
            let pg = painter.layout_no_wrap(
                "+".to_string(),
                FontId::proportional(11.0),
                p.on_surface_variant,
            );
            painter.galley(
                egui::pos2(x + 5.0 - pg.size().x / 2.0, rect.center().y - pg.size().y / 2.0),
                pg,
                p.on_surface_variant,
            );
            x += 10.0;
        }
        let r = egui::Rect::from_min_size(
            egui::pos2(x, rect.center().y - 12.0),
            Vec2::new(w, 24.0),
        );
        painter.rect_filled(r, CornerRadius::same(7), p.surface_container_highest);
        painter.rect_stroke(
            r,
            CornerRadius::same(7),
            Stroke::new(1.0, with_alpha(p.outline_variant, 0.65)),
            StrokeKind::Inside,
        );
        painter.galley(
            egui::pos2(
                r.center().x - g.size().x / 2.0,
                r.center().y - g.size().y / 2.0,
            ),
            g,
            p.on_surface,
        );
        x += w;
    }
}

// ---------------------------------------------------------------------------
// Captura de teclas
// ---------------------------------------------------------------------------

fn handle_capture(app: &mut App, ui: &Ui) {
    let Some(cap) = app.capturing else {
        return;
    };
    let events = ui.ctx().input(|i| i.events.clone());
    let mut super_down = cap.super_down;
    let mut result: Option<String> = None;
    let mut cancel = false;
    let mut changed = false;
    for ev in events {
        let egui::Event::Key {
            key,
            pressed,
            repeat,
            modifiers,
            ..
        } = ev
        else {
            continue;
        };
        match key {
            egui::Key::SuperLeft | egui::Key::SuperRight => {
                if !repeat && super_down != pressed {
                    super_down = pressed;
                    changed = true;
                }
                continue;
            }
            egui::Key::ShiftLeft
            | egui::Key::ShiftRight
            | egui::Key::ControlLeft
            | egui::Key::ControlRight
            | egui::Key::AltLeft
            | egui::Key::AltRight => continue,
            _ => {}
        }
        if !pressed || repeat {
            continue;
        }
        if key == egui::Key::Escape {
            cancel = true;
            break;
        }
        if let Some(combo) = combo_from_key(key, modifiers, super_down) {
            result = Some(combo);
            break;
        }
    }
    if changed {
        if let Some(c) = &mut app.capturing {
            c.super_down = super_down;
        }
    }
    if cancel {
        app.capturing = None;
        return;
    }
    if let Some(combo) = result {
        app.capturing = None;
        match cap.target {
            CaptureTarget::Edit => {
                if app.editing_bind.is_some() {
                    app.edit_combo = combo;
                    app.edit_error = None;
                }
            }
            CaptureTarget::New => {
                if app.adding_bind {
                    app.new_combo = combo;
                    app.new_error = None;
                }
            }
        }
    }
}

fn combo_from_key(key: egui::Key, modifiers: egui::Modifiers, super_down: bool) -> Option<String> {
    use egui::Key::*;
    let name = match key {
        ArrowDown => "down".to_string(),
        ArrowLeft => "left".to_string(),
        ArrowRight => "right".to_string(),
        ArrowUp => "up".to_string(),
        Tab => "Tab".to_string(),
        Backspace => "BackSpace".to_string(),
        Enter => "Return".to_string(),
        Space => "space".to_string(),
        Insert => "Insert".to_string(),
        Delete => "Delete".to_string(),
        Home => "Home".to_string(),
        End => "End".to_string(),
        PageUp => "Page_Up".to_string(),
        PageDown => "Page_Down".to_string(),
        Colon => "colon".to_string(),
        Comma => "comma".to_string(),
        Backslash => "backslash".to_string(),
        Slash => "slash".to_string(),
        Pipe => "bar".to_string(),
        Questionmark => "question".to_string(),
        Exclamationmark => "exclam".to_string(),
        OpenBracket => "bracketleft".to_string(),
        CloseBracket => "bracketright".to_string(),
        OpenCurlyBracket => "braceleft".to_string(),
        CloseCurlyBracket => "braceright".to_string(),
        Backtick => "grave".to_string(),
        Minus => "minus".to_string(),
        Period => "period".to_string(),
        Plus => "plus".to_string(),
        Equals => "equal".to_string(),
        Semicolon => "semicolon".to_string(),
        Quote => "apostrophe".to_string(),
        Num0 => "0".to_string(),
        Num1 => "1".to_string(),
        Num2 => "2".to_string(),
        Num3 => "3".to_string(),
        Num4 => "4".to_string(),
        Num5 => "5".to_string(),
        Num6 => "6".to_string(),
        Num7 => "7".to_string(),
        Num8 => "8".to_string(),
        Num9 => "9".to_string(),
        PrintScreen => "Print".to_string(),
        Pause => "Pause".to_string(),
        CapsLock => "Caps_Lock".to_string(),
        NumLock => "Num_Lock".to_string(),
        ScrollLock => "Scroll_Lock".to_string(),
        Menu => "Menu".to_string(),
        Help => "Help".to_string(),
        AudioVolumeUp => "XF86AudioRaiseVolume".to_string(),
        AudioVolumeDown => "XF86AudioLowerVolume".to_string(),
        AudioVolumeMute => "XF86AudioMute".to_string(),
        MediaPlayPause => "XF86AudioPlay".to_string(),
        MediaTrackNext => "XF86AudioNext".to_string(),
        MediaTrackPrevious => "XF86AudioPrev".to_string(),
        MediaStop => "XF86AudioStop".to_string(),
        A => "A".to_string(),
        B => "B".to_string(),
        C => "C".to_string(),
        D => "D".to_string(),
        E => "E".to_string(),
        F => "F".to_string(),
        G => "G".to_string(),
        H => "H".to_string(),
        I => "I".to_string(),
        J => "J".to_string(),
        K => "K".to_string(),
        L => "L".to_string(),
        M => "M".to_string(),
        N => "N".to_string(),
        O => "O".to_string(),
        P => "P".to_string(),
        Q => "Q".to_string(),
        R => "R".to_string(),
        S => "S".to_string(),
        T => "T".to_string(),
        U => "U".to_string(),
        V => "V".to_string(),
        W => "W".to_string(),
        X => "X".to_string(),
        Y => "Y".to_string(),
        Z => "Z".to_string(),
        F1 => "F1".to_string(),
        F2 => "F2".to_string(),
        F3 => "F3".to_string(),
        F4 => "F4".to_string(),
        F5 => "F5".to_string(),
        F6 => "F6".to_string(),
        F7 => "F7".to_string(),
        F8 => "F8".to_string(),
        F9 => "F9".to_string(),
        F10 => "F10".to_string(),
        F11 => "F11".to_string(),
        F12 => "F12".to_string(),
        _ => return None,
    };
    let mods = [
        super_down,
        modifiers.ctrl || modifiers.mac_cmd,
        modifiers.alt,
        modifiers.shift,
    ];
    Some(crate::config::combo_from_parts(mods, &name))
}
