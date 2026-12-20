//! Componentes visuais customizados no estilo Material You do rice.

use crate::theme::{with_alpha, Palette};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Label, Layout,
    Margin, Painter, Response, RichText, Sense, Stroke, StrokeKind, TextEdit, TextureHandle, Ui,
    Vec2,
};
use std::sync::Arc;

/// Glifos Material Design Icons (Nerd Fonts v3, presentes na JetBrainsMono Nerd Font).
pub mod icons {
    pub const HOME: &str = "\u{f02dc}";
    pub const PALETTE: &str = "\u{f03d8}";
    pub const WALLPAPER: &str = "\u{f0e09}";
    pub const SHELL: &str = "\u{f056e}";
    pub const MONITOR: &str = "\u{f0379}";
    pub const COG: &str = "\u{f0493}";
    pub const INFO: &str = "\u{f02fc}";
    pub const CHECK: &str = "\u{f012c}";
    pub const CLOSE: &str = "\u{f0156}";
    pub const REFRESH: &str = "\u{f0450}";
    pub const RELOAD: &str = "\u{f0453}";
    pub const FOLDER: &str = "\u{f024b}";
    pub const FOLDER_OPEN: &str = "\u{f0770}";
    pub const FOLDER_PLUS: &str = "\u{f0257}";
    pub const FOLDER_REMOVE: &str = "\u{f0258}";
    pub const FOLDER_IMAGE: &str = "\u{f024f}";
    pub const PLUS: &str = "\u{f0415}";
    pub const TRASH: &str = "\u{f0a7a}";
    pub const SUN: &str = "\u{f0599}";
    pub const MOON: &str = "\u{f0594}";
    pub const SEARCH: &str = "\u{f0349}";
    pub const BELL: &str = "\u{f009a}";
    pub const POWER: &str = "\u{f0425}";
    pub const LOCK: &str = "\u{f033e}";
    pub const BRIGHTNESS: &str = "\u{f00df}";
    pub const VOLUME: &str = "\u{f057e}";
    pub const ROCKET: &str = "\u{f14de}";
    pub const BALANCE: &str = "\u{f05d1}";
    pub const CREATION: &str = "\u{f0674}";
    pub const TUNE: &str = "\u{f062e}";
    pub const KEYBOARD: &str = "\u{f030c}";
    pub const LAYERS: &str = "\u{f0328}";
    pub const CHIP: &str = "\u{f061a}";
    pub const MEMORY: &str = "\u{f035b}";
    pub const SHAPE: &str = "\u{f0831}";
    pub const ASPECT: &str = "\u{f0a24}";
    pub const DOTS: &str = "\u{f01d8}";
    pub const OPEN_NEW: &str = "\u{f03cc}";
    pub const PENCIL: &str = "\u{f03eb}";
    pub const CHECK_CIRCLE: &str = "\u{f05e0}";
    pub const ALERT: &str = "\u{f05d6}";
    pub const IMAGE: &str = "\u{f02e9}";
    pub const IMAGE_MULTI: &str = "\u{f02f9}";
    pub const THEME: &str = "\u{f050e}";
    pub const MOUSE: &str = "\u{f037d}";
    pub const SPEED: &str = "\u{f04c5}";
    pub const SWATCH: &str = "\u{f08b5}";
    pub const CHEVRON_DOWN: &str = "\u{f0140}";
    pub const CIRCLE_SMALL: &str = "\u{f09df}";
    pub const SCRIPT: &str = "\u{f0bc3}";
    pub const FILE: &str = "\u{f0219}";
    pub const WAIT: &str = "\u{f0772}";
    pub const RESTORE: &str = "\u{f099b}";
    pub const RULER: &str = "\u{f046d}";
    pub const WIFI: &str = "\u{f0928}";
    pub const BLUETOOTH: &str = "\u{f00af}";
    pub const SPARK: &str = "\u{f0ae2}";
    pub const LIGHTNING: &str = "\u{f140b}";
    pub const GRID: &str = "\u{f0570}";
    pub const GLOBE: &str = "\u{f01e7}";
    pub const WEB: &str = "\u{f059f}";
    pub const DOWNLOAD: &str = "\u{f01da}";
    pub const CHEVRON_LEFT: &str = "\u{f0141}";
    pub const CHEVRON_RIGHT: &str = "\u{f0142}";
    pub const PAGE_FIRST: &str = "\u{f0600}";
    pub const PAGE_LAST: &str = "\u{f0601}";
    pub const RECORD: &str = "\u{f044a}";
    pub const FOLDER_DOWNLOAD: &str = "\u{f024d}";
    pub const LINK: &str = "\u{f0337}";
    pub const STAR: &str = "\u{f04ce}";
    pub const IMAGE_SEARCH: &str = "\u{f0977}";
}

pub const ICON_FAMILY: &str = "icons";

pub fn icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(ICON_FAMILY.into()))
}

pub fn icon_rich(glyph: &str, size: f32, color: Color32) -> RichText {
    RichText::new(glyph)
        .family(FontFamily::Name(ICON_FAMILY.into()))
        .size(size)
        .color(color)
}

pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| ((x as f32) * (1.0 - t) + (y as f32) * t).round() as u8;
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

/// Cor de "sucesso" neutra para indicadores de serviço.
pub fn ok_color(p: &Palette) -> Color32 {
    match p.mode {
        crate::theme::Mode::Dark => Color32::from_rgb(0x86, 0xdb, 0x9a),
        crate::theme::Mode::Light => Color32::from_rgb(0x1b, 0x7f, 0x4b),
    }
}

pub fn warn_color(p: &Palette) -> Color32 {
    p.tertiary
}

// ---------------------------------------------------------------------------
// Cards / estrutura
// ---------------------------------------------------------------------------

pub fn card<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(p.surface_container)
        .corner_radius(CornerRadius::same(18))
        .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.40)))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            let w = ui.available_width();
            if w.is_finite() && w > 0.0 {
                ui.set_min_width(w);
            }
            add(ui)
        })
        .inner
}

pub fn card_small<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(p.surface_container_low)
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.35)))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            let w = ui.available_width();
            if w.is_finite() && w > 0.0 {
                ui.set_min_width(w);
            }
            add(ui)
        })
        .inner
}

/// Cabeçalho de card: ícone (opcional) + título + subtítulo.
pub fn card_header(ui: &mut Ui, p: &Palette, icon: Option<&str>, title: &str, subtitle: Option<&str>) {
    ui.horizontal(|ui| {
        if let Some(glyph) = icon {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
            ui.painter()
                .rect_filled(rect, CornerRadius::same(10), with_alpha(p.primary, 0.16));
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                icon_font(17.0),
                p.primary,
            );
            ui.add_space(2.0);
        }
        ui.vertical(|ui| {
            ui.add(Label::new(
                RichText::new(title).size(14.5).strong().color(p.on_surface),
            ));
            if let Some(sub) = subtitle {
                ui.add(
                    Label::new(RichText::new(sub).size(11.5).color(p.on_surface_variant))
                        .wrap(),
                );
            }
        });
    });
    ui.add_space(10.0);
}

pub fn section_label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(4.0);
    ui.label(
        RichText::new(text.to_uppercase())
            .size(10.5)
            .strong()
            .color(with_alpha(p.on_surface_variant, 0.85)),
    );
    ui.add_space(2.0);
}

pub fn divider(ui: &mut Ui, p: &Palette) {
    ui.add_space(2.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, with_alpha(p.outline_variant, 0.45));
    ui.add_space(2.0);
}

pub fn badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.add(Label::new(RichText::new(text).size(11.0).strong().color(fg)));
        })
        .response
}

pub fn dot(painter: &Painter, center: egui::Pos2, radius: f32, color: Color32) {
    painter.circle_filled(center, radius, color);
}

/// Galeria de texto truncado com reticências (uma linha).
pub fn truncate_galley(
    ui: &Ui,
    text: &str,
    font: FontId,
    color: Color32,
    max_width: f32,
) -> Arc<egui::Galley> {
    let painter = ui.painter();
    let full = painter.layout_no_wrap(text.to_string(), font.clone(), color);
    if full.size().x <= max_width || max_width <= 0.0 {
        return full;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let s: String = chars[..mid].iter().collect::<String>() + "…";
        let g = painter.layout_no_wrap(s, font.clone(), color);
        if g.size().x <= max_width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let s: String = chars[..lo].iter().collect::<String>() + "…";
    painter.layout_no_wrap(s, font, color)
}

// ---------------------------------------------------------------------------
// Imagens
// ---------------------------------------------------------------------------

pub fn image_rounded(ui: &Ui, tex: &TextureHandle, rect: egui::Rect, radius: CornerRadius) {
    egui::Image::new(egui::load::SizedTexture::new(tex.id(), rect.size()))
        .corner_radius(radius)
        .paint_at(ui, rect);
}

/// Retângulo com imagem de capa (ou placeholder com ícone) preenchendo `rect`.
pub fn cover_image(
    ui: &mut Ui,
    tex: Option<&TextureHandle>,
    rect: egui::Rect,
    radius: CornerRadius,
    p: &Palette,
) {
    match tex {
        Some(tex) => image_rounded(ui, tex, rect, radius),
        None => {
            let painter = ui.painter();
            painter.rect_filled(rect, radius, p.surface_container_highest);
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                icons::IMAGE,
                icon_font((rect.height() * 0.28).clamp(16.0, 40.0)),
                with_alpha(p.on_surface_variant, 0.55),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Controles
// ---------------------------------------------------------------------------

/// Interruptor (toggle) desenhado à mão, com animação.
pub fn toggle(ui: &mut Ui, p: &Palette, on: &mut bool) -> Response {
    let desired = Vec2::new(44.0, 24.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click());
    let id = resp.id;
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let t = ui.ctx().animate_bool_with_time(id, *on, 0.12);
    let track = if *on {
        p.primary
    } else {
        p.surface_container_highest
    };
    let track_stroke = if *on {
        Stroke::NONE
    } else {
        Stroke::new(1.0, with_alpha(p.outline, 0.6))
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(12), track);
    if track_stroke != Stroke::NONE {
        painter.rect_stroke(
            rect,
            CornerRadius::same(12),
            track_stroke,
            StrokeKind::Inside,
        );
    }
    let knob_r = 9.0;
    let x = egui::lerp((rect.left() + 3.0 + knob_r)..=(rect.right() - 3.0 - knob_r), t);
    let center = egui::pos2(x, rect.center().y);
    let knob = if *on {
        p.on_primary
    } else {
        blend(p.surface_container_highest, p.outline, 0.85)
    };
    painter.circle_filled(center, knob_r, blend(p.outline, knob, t));
    if resp.has_focus() {
        painter.circle_stroke(center, knob_r + 3.0, Stroke::new(1.5, with_alpha(p.primary, 0.5)));
    }
    resp
}

/// Linha com rótulo/descrição à esquerda e toggle à direita.
pub fn toggle_row(ui: &mut Ui, p: &Palette, label: &str, desc: Option<&str>, on: &mut bool) -> bool {
    let mut changed = false;
    let width = ui.available_width();
    ui.allocate_ui_with_layout(
        Vec2::new(width, if desc.is_some() { 42.0 } else { 30.0 }),
        Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.vertical(|ui| {
                ui.set_width((width - 64.0).max(40.0));
                ui.add(Label::new(RichText::new(label).size(13.0).color(p.on_surface)).truncate());
                if let Some(d) = desc {
                    ui.add(
                        Label::new(RichText::new(d).size(11.0).color(p.on_surface_variant))
                            .truncate(),
                    );
                }
            });
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if toggle(ui, p, on).changed() {
                    changed = true;
                }
            });
        },
    );
    changed
}

/// Controle segmentado (ex.: Escuro/Claro). `options`: pares (glifo opcional, rótulo).
pub fn segmented(
    ui: &mut Ui,
    p: &Palette,
    id_salt: &str,
    options: &[(&str, &str)],
    selected: &mut usize,
    min_width: f32,
) -> bool {
    let mut changed = false;
    ui.push_id(id_salt, |ui| {
        ui.with_layout(Layout::left_to_right(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let font = FontId::proportional(13.0);
            let ifont = icon_font(14.0);
            for (i, (glyph, label)) in options.iter().enumerate() {
                let is_sel = *selected == i;
                let fg = if is_sel {
                    p.on_primary_container
                } else {
                    p.on_surface_variant
                };
                let text_galley = ui
                    .painter()
                    .layout_no_wrap((*label).to_string(), font.clone(), fg);
                let text_w = text_galley.size().x;
                let icon_w = if glyph.is_empty() {
                    0.0
                } else {
                    let g = ui
                        .painter()
                        .layout_no_wrap((*glyph).to_string(), ifont.clone(), fg);
                    g.size().x + 6.0
                };
                let w = (text_w + icon_w + 26.0).max(min_width);
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
                let hovered = resp.hovered();
                if resp.clicked() && *selected != i {
                    *selected = i;
                    changed = true;
                }
                let bg = if is_sel {
                    p.primary_container
                } else if hovered {
                    with_alpha(p.primary, 0.12)
                } else {
                    p.surface_container_high
                };
                let painter = ui.painter();
                painter.rect_filled(rect, CornerRadius::same(11), bg);
                if !is_sel && hovered {
                    painter.rect_stroke(
                        rect,
                        CornerRadius::same(11),
                        Stroke::new(1.0, with_alpha(p.primary, 0.4)),
                        StrokeKind::Inside,
                    );
                }
                let content_w = text_w + icon_w;
                let start_x = rect.center().x - content_w / 2.0;
                if !glyph.is_empty() {
                    painter.text(
                        egui::pos2(start_x, rect.center().y),
                        Align2::LEFT_CENTER,
                        *glyph,
                        ifont.clone(),
                        fg,
                    );
                }
                painter.text(
                    egui::pos2(start_x + icon_w, rect.center().y),
                    Align2::LEFT_CENTER,
                    *label,
                    font.clone(),
                    fg,
                );
                resp.on_hover_cursor(CursorIcon::PointingHand);
            }
        });
    });
    changed
}

/// Largura total que `segmented` ocupará com estas opções (para alinhar controles à direita).
pub fn segmented_width(ui: &Ui, options: &[(&str, &str)], min_width: f32) -> f32 {
    let font = FontId::proportional(13.0);
    let ifont = icon_font(14.0);
    let mut total = 0.0;
    for (i, (glyph, label)) in options.iter().enumerate() {
        let text_w = ui
            .painter()
            .layout_no_wrap((*label).to_string(), font.clone(), Color32::WHITE)
            .size()
            .x;
        let icon_w = if glyph.is_empty() {
            0.0
        } else {
            ui.painter()
                .layout_no_wrap((*glyph).to_string(), ifont.clone(), Color32::WHITE)
                .size()
                .x
                + 6.0
        };
        total += (text_w + icon_w + 26.0).max(min_width);
        if i > 0 {
            total += 4.0;
        }
    }
    total
}

/// Cartão selecionável com ícone, título, descrição e indicador de seleção.
pub fn option_tile(
    ui: &mut Ui,
    p: &Palette,
    title: &str,
    desc: &str,
    icon: &str,
    selected: bool,
    size: Vec2,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hovered = resp.hovered();
    let bg = if selected {
        p.primary_container
    } else if hovered {
        blend(p.surface_container_high, p.primary, 0.10)
    } else {
        p.surface_container_high
    };
    let fg = if selected {
        p.on_primary_container
    } else {
        p.on_surface
    };
    let fg2 = if selected {
        with_alpha(p.on_primary_container, 0.78)
    } else {
        p.on_surface_variant
    };
    let border = if selected {
        p.primary
    } else if hovered {
        with_alpha(p.primary, 0.45)
    } else {
        with_alpha(p.outline_variant, 0.35)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(14), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(if selected { 1.5 } else { 1.0 }, border),
        StrokeKind::Inside,
    );
    let disc_c = egui::pos2(rect.left() + 14.0 + 17.0, rect.center().y);
    painter.circle_filled(
        disc_c,
        17.0,
        if selected {
            with_alpha(p.on_primary_container, 0.14)
        } else {
            with_alpha(p.primary, 0.14)
        },
    );
    painter.text(
        disc_c,
        Align2::CENTER_CENTER,
        icon,
        icon_font(17.0),
        if selected {
            p.on_primary_container
        } else {
            p.primary
        },
    );
    let text_x = rect.left() + 14.0 + 34.0 + 12.0;
    let right_reserved = 14.0 + 16.0 + 12.0;
    let max_w = (rect.right() - right_reserved - text_x).max(20.0);
    let has_desc = !desc.is_empty();
    let title_y = if has_desc {
        rect.center().y - 9.5
    } else {
        rect.center().y
    };
    painter.text(
        egui::pos2(text_x, title_y),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.5),
        fg,
    );
    if has_desc {
        let g = truncate_galley(ui, desc, FontId::proportional(11.5), fg2, max_w);
        let y = rect.center().y + 9.5 - g.size().y / 2.0;
        painter.galley(egui::pos2(text_x, y), g, fg2);
    }
    let cx = rect.right() - 14.0 - 9.0;
    if selected {
        painter.text(
            egui::pos2(cx, rect.center().y),
            Align2::CENTER_CENTER,
            icons::CHECK_CIRCLE,
            icon_font(19.0),
            p.on_primary_container,
        );
    } else {
        painter.text(
            egui::pos2(cx, rect.center().y),
            Align2::CENTER_CENTER,
            icons::CIRCLE_SMALL,
            icon_font(19.0),
            with_alpha(p.outline, 0.85),
        );
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Filled,
    Tonal,
    Outlined,
    Ghost,
    Danger,
    OnSurface,
}

/// Botão customizado com ícone opcional.
pub fn button(ui: &mut Ui, p: &Palette, label: &str, glyph: Option<&str>, kind: BtnKind) -> Response {
    let font = FontId::proportional(13.0);
    let ifont = icon_font(14.0);
    let fg = match kind {
        BtnKind::Filled | BtnKind::OnSurface => p.on_primary,
        BtnKind::Tonal => p.on_primary_container,
        BtnKind::Outlined | BtnKind::Ghost => p.on_surface,
        BtnKind::Danger => p.error,
    };
    let text_galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), fg);
    let text_w = text_galley.size().x;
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
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    let hovered = resp.hovered();
    let bg = match kind {
        BtnKind::Filled => {
            if hovered {
                blend(p.primary, Color32::WHITE, 0.12)
            } else {
                p.primary
            }
        }
        BtnKind::OnSurface => {
            if hovered {
                blend(p.on_surface, Color32::WHITE, 0.15)
            } else {
                p.on_surface
            }
        }
        BtnKind::Tonal => {
            if hovered {
                blend(p.primary_container, Color32::WHITE, 0.10)
            } else {
                p.primary_container
            }
        }
        BtnKind::Outlined => {
            if hovered {
                with_alpha(p.primary, 0.12)
            } else {
                Color32::TRANSPARENT
            }
        }
        BtnKind::Ghost => {
            if hovered {
                with_alpha(p.primary, 0.12)
            } else {
                Color32::TRANSPARENT
            }
        }
        BtnKind::Danger => {
            if hovered {
                with_alpha(p.error, 0.24)
            } else {
                with_alpha(p.error, 0.14)
            }
        }
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(11), bg);
    if kind == BtnKind::Outlined {
        painter.rect_stroke(
            rect,
            CornerRadius::same(11),
            Stroke::new(1.0, with_alpha(p.outline_variant, 0.85)),
            StrokeKind::Inside,
        );
    }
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
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn icon_button(ui: &mut Ui, p: &Palette, glyph: &str, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    let bg = if resp.hovered() {
        with_alpha(p.primary, 0.14)
    } else {
        p.surface_container_high
    };
    let fg = if resp.hovered() {
        p.primary
    } else {
        p.on_surface_variant
    };
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        icon_font(16.0),
        fg,
    );
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

pub fn icon_button_danger(ui: &mut Ui, p: &Palette, glyph: &str, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    let bg = if resp.hovered() {
        with_alpha(p.error, 0.22)
    } else {
        with_alpha(p.error, 0.10)
    };
    let fg = if resp.hovered() { p.error } else { p.error };
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        icon_font(16.0),
        fg,
    );
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// Slider com rótulo, valor formatado e descrição opcional. Retorna true se mudou.
pub fn slider_row(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    step: f64,
    fmt: impl Fn(f64) -> String,
    desc: Option<&str>,
) -> bool {
    let mut changed = false;
    ui.push_id(label, |ui| {
        ui.horizontal(|ui| {
            ui.add(Label::new(RichText::new(label).size(13.0).color(p.on_surface)));
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(Label::new(
                    RichText::new(fmt(*value))
                        .size(12.5)
                        .strong()
                        .color(p.primary),
                ));
            });
        });
        let full = (ui.available_width() - 4.0).max(80.0);
        ui.spacing_mut().slider_width = full;
        let resp = ui.add(egui::Slider::new(value, range).show_value(false).step_by(step));
        if resp.changed() {
            changed = true;
        }
        if let Some(d) = desc {
            ui.add(
                Label::new(RichText::new(d).size(11.0).color(p.on_surface_variant)).wrap(),
            );
        }
        ui.add_space(6.0);
    });
    changed
}

/// Campo de texto estilizado, opcionalmente com ícone à esquerda.
pub fn text_input<'a>(
    ui: &mut Ui,
    p: &Palette,
    value: &'a mut String,
    hint: &str,
    icon: Option<&str>,
    width: f32,
) -> egui::Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if let Some(g) = icon {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(26.0, 34.0), Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(10), p.surface_container_low);
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(10),
                Stroke::new(1.0, with_alpha(p.outline_variant, 0.55)),
                StrokeKind::Inside,
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                g,
                icon_font(15.0),
                p.on_surface_variant,
            );
        }
        let target = if width <= 0.0 {
            ui.available_width()
        } else {
            width
        };
        let reserved = if icon.is_some() { 32.0 } else { 0.0 };
        let frame = Frame::new()
            .fill(p.surface_container_low)
            .stroke(Stroke::new(1.0, with_alpha(p.outline_variant, 0.55)))
            .corner_radius(CornerRadius::same(11))
            .inner_margin(Margin::symmetric(10, 7));
        ui.add(
            TextEdit::singleline(value)
                .frame(frame)
                .desired_width((target - reserved - 4.0).max(60.0))
                .hint_text(RichText::new(hint).color(with_alpha(p.on_surface_variant, 0.65))),
        )
    })
    .inner
}

pub fn text_field_row(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    value: &mut String,
    hint: &str,
    desc: Option<&str>,
) -> bool {
    let mut changed = false;
    ui.push_id(label, |ui| {
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(160.0, 34.0),
                Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.add(Label::new(
                        RichText::new(label).size(13.0).color(p.on_surface),
                    ));
                },
            );
            let w = (ui.available_width() - 2.0).max(80.0);
            let resp = text_input(ui, p, value, hint, None, w);
            if resp.changed() {
                changed = true;
            }
        });
        if let Some(d) = desc {
            ui.add(Label::new(RichText::new(d).size(11.0).color(p.on_surface_variant)).wrap());
        }
        ui.add_space(6.0);
    });
    changed
}

/// Amostra de cor com nome e hex.
pub fn color_swatch(ui: &mut Ui, p: &Palette, label: &str, color: Color32, width: f32) {
    ui.allocate_ui_with_layout(
        Vec2::new(width, 84.0),
        Layout::top_down(egui::Align::Min),
        |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::new((width - 4.0).max(20.0), 46.0), Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(12), color);
            let lum = color.r() as u32 + color.g() as u32 + color.b() as u32;
            let border = if p.mode == crate::theme::Mode::Dark && lum < 180 {
                with_alpha(p.outline_variant, 0.8)
            } else {
                with_alpha(p.outline, 0.35)
            };
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(12),
                Stroke::new(1.0, border),
                StrokeKind::Inside,
            );
            ui.add(
                Label::new(
                    RichText::new(label)
                        .size(11.0)
                        .color(p.on_surface)
                        .strong(),
                )
                .truncate(),
            );
            ui.add(
                Label::new(
                    RichText::new(crate::theme::hex_of(color))
                        .size(10.0)
                        .family(FontFamily::Monospace)
                        .color(p.on_surface_variant),
                )
                .truncate(),
            );
        },
    );
}
