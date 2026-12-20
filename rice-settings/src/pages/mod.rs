//! Páginas do aplicativo.

mod appearance;
mod app_themes;
mod home;
mod hyprland;
mod power;
mod shell;
mod shortcuts;
mod system;
mod wallpaper;
mod wallpaper_online;

use crate::app::{App, AppMode, Page};
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, icons, BtnKind};
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Label, Layout, RichText, Sense, Ui, Vec2,
};

pub fn draw_page(app: &mut App, ui: &mut Ui) {
    let p = app.palette.clone();
    if app.mode == AppMode::Wallpaper {
        draw_wallpaper_topbar(app, ui, &p);
        ui.add_space(10.0);
    }
    let page = app.page;
    if page == Page::Wallpaper {
        wallpaper::draw(app, ui, &p);
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt(("page-scroll", page.arg()))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            match page {
                Page::Home => home::draw(app, ui, &p),
                Page::Appearance => appearance::draw(app, ui, &p),
                Page::AppThemes => app_themes::draw(app, ui, &p),
                Page::Wallpaper => wallpaper::draw(app, ui, &p),
                Page::Shortcuts => shortcuts::draw(app, ui, &p),
                Page::Shell => shell::draw(app, ui, &p),
                Page::Hyprland => hyprland::draw(app, ui, &p),
                Page::Power => power::draw(app, ui, &p),
                Page::System => system::draw(app, ui, &p),
            }
            ui.add_space(18.0);
        });
}

fn draw_wallpaper_topbar(app: &mut App, ui: &mut Ui, p: &Palette) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(11), p.primary_container);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            icons::WALLPAPER,
            widgets::icon_font(18.0),
            p.on_primary_container,
        );
        ui.add_space(2.0);
        ui.add(Label::new(
            RichText::new("Rice Wallpapers")
                .size(16.5)
                .strong()
                .color(p.on_surface),
        ));
        ui.add(Label::new(
            RichText::new("· troca em tempo real")
                .size(11.5)
                .color(p.on_surface_variant),
        ));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::icon_button(ui, p, icons::POWER, "Fechar janela (Ctrl+Q)").clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if widgets::icon_button(ui, p, icons::COG, "Abrir Rice Settings").clicked() {
                app.open_settings();
            }
        });
    });
}

pub fn page_title(ui: &mut Ui, p: &Palette, title: &str, subtitle: &str) {
    ui.add(Label::new(
        RichText::new(title).size(24.0).strong().color(p.on_surface),
    ));
    ui.add_space(1.0);
    ui.add(
        Label::new(
            RichText::new(subtitle)
                .size(12.5)
                .color(p.on_surface_variant),
        )
        .wrap(),
    );
    ui.add_space(12.0);
}

/// Rodapé padrão dos cards de configuração (auto-aplicar + aplicar agora).
pub struct FooterState<'a> {
    pub auto: &'a mut bool,
    pub dirty: bool,
    pub waiting_reload: bool,
    pub reloading: bool,
    pub saved_flash: bool,
    pub label: &'a str,
}

/// Retorna true se o usuário clicou em "Aplicar agora".
pub fn apply_footer(ui: &mut Ui, p: &Palette, st: FooterState<'_>) -> bool {
    let mut clicked = false;
    let (text, dot_color) = if st.reloading {
        (format!("Recarregando {}…", st.label), p.primary)
    } else if st.dirty {
        (
            "Alterações pendentes — salvando…".to_string(),
            widgets::warn_color(p),
        )
    } else if st.waiting_reload {
        (
            format!("Salvo — recarregando {}…", st.label),
            p.primary,
        )
    } else if st.saved_flash {
        (
            format!("Salvo e aplicado em {}", st.label),
            widgets::ok_color(p),
        )
    } else {
        (
            format!("Tudo sincronizado com {}", st.label),
            widgets::ok_color(p),
        )
    };
    let total_w = ui.available_width();
    let controls_w = 300.0f32;
    ui.allocate_ui_with_layout(
        Vec2::new(total_w, 36.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new((total_w - controls_w).max(140.0), 36.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    widgets::dot(ui.painter(), r.center(), 4.5, dot_color);
                    ui.add(
                        Label::new(RichText::new(text).size(12.0).color(p.on_surface_variant))
                            .truncate(),
                    );
                },
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let kind = if st.dirty || st.waiting_reload || st.reloading {
                    BtnKind::Tonal
                } else {
                    BtnKind::Outlined
                };
                if widgets::button(ui, p, "Aplicar agora", Some(icons::RELOAD), kind).clicked() {
                    clicked = true;
                }
                ui.add_space(8.0);
                let mut auto_val = *st.auto;
                if widgets::toggle(ui, p, &mut auto_val).changed() {
                    *st.auto = auto_val;
                }
                ui.add(Label::new(
                    RichText::new("Auto-aplicar")
                        .size(12.0)
                        .color(p.on_surface_variant),
                ));
            });
        },
    );
    clicked
}

/// Chip arredondado com ícone + texto (usado para modo/esquema).
pub fn chip(
    ui: &mut Ui,
    _p: &Palette,
    icon: &str,
    text: &str,
    bg: Color32,
    fg: Color32,
) -> egui::Response {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(20))
        .inner_margin(egui::Margin::symmetric(9, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.add(Label::new(widgets::icon_rich(icon, 12.5, fg)));
                ui.add(Label::new(RichText::new(text).size(11.0).strong().color(fg)));
            });
        })
        .response
}

/// Grade responsiva de amostras de cor da paleta.
pub fn swatch_grid(ui: &mut Ui, p: &Palette, swatches: &[(&'static str, Color32)]) {
    let avail = ui.available_width();
    let gap = 10.0;
    let cols = (((avail + gap) / (104.0 + gap)).floor() as usize).clamp(2, 6);
    let w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(60.0);
    for row in swatches.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (label, color) in row {
                widgets::color_swatch(ui, p, label, *color, w);
            }
        });
        ui.add_space(4.0);
    }
}

/// Largura aproximada de um botão customizado (para centralizar fileiras de botões).
pub fn button_width(ui: &Ui, label: &str, glyph: Option<&str>) -> f32 {
    let text = ui
        .painter()
        .layout_no_wrap(
            label.to_string(),
            FontId::proportional(13.0),
            Color32::WHITE,
        )
        .size()
        .x;
    let icon = glyph
        .map(|g| {
            ui.painter()
                .layout_no_wrap(g.to_string(), widgets::icon_font(14.0), Color32::WHITE)
                .size()
                .x
                + 6.0
        })
        .unwrap_or(0.0);
    text + icon + 26.0
}

/// Cartão de status com bolinha + texto.
pub fn status_pill(ui: &mut Ui, p: &Palette, text: &str, ok: bool) {
    let (fg, bg) = if ok {
        (widgets::ok_color(p), with_alpha(widgets::ok_color(p), 0.14))
    } else {
        (p.on_surface_variant, p.surface_container_high)
    };
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(18))
        .inner_margin(egui::Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                widgets::dot(ui.painter(), r.center(), 3.5, fg);
                ui.add(Label::new(RichText::new(text).size(11.5).color(p.on_surface)));
                ui.add(Label::new(
                    RichText::new(if ok { "ativo" } else { "parado" })
                        .size(10.5)
                        .color(fg),
                ));
            });
        });
}
