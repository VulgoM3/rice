//! Página do Quickshell: edição amigável das variáveis de Config.js.

use crate::app::{App, Page};
use crate::pages::{apply_footer, page_title, FooterState};
use crate::theme::Palette;
use crate::widgets::{self, icons};
use eframe::egui::{Align, Label, Layout, RichText, Ui, Vec2};

const MODULES: &[(&str, &str)] = &[
    ("showLauncherButton", "Botão do launcher"),
    ("showWorkspaces", "Workspaces"),
    ("showActiveWindow", "Janela ativa"),
    ("showMedia", "Mídia"),
    ("showClock", "Relógio"),
    ("showNotifications", "Notificações"),
    ("showTray", "Bandeja do sistema"),
    ("showNetwork", "Rede"),
    ("showBluetooth", "Bluetooth"),
    ("showVolume", "Volume"),
    ("showSystemStats", "Stats do sistema"),
    ("showPowerButton", "Botão de energia"),
];

#[allow(clippy::too_many_arguments)]
fn int_slider(
    ui: &mut Ui,
    p: &Palette,
    app: &mut App,
    key: &str,
    label: &str,
    default: f64,
    lo: i64,
    hi: i64,
    suffix: &str,
    desc: &str,
) {
    let mut v = app.shell_num(key, default);
    let changed = widgets::slider_row(
        ui,
        p,
        label,
        &mut v,
        lo as f64..=hi as f64,
        1.0,
        |x| format!("{}{}", x.round() as i64, suffix),
        Some(desc),
    );
    if changed {
        app.set_shell_num(key, v.round());
    }
}

#[allow(clippy::too_many_arguments)]
fn float_slider(
    ui: &mut Ui,
    p: &Palette,
    app: &mut App,
    key: &str,
    label: &str,
    default: f64,
    lo: f64,
    hi: f64,
    step: f64,
    fmt: impl Fn(f64) -> String,
    desc: &str,
) {
    let mut v = app.shell_num(key, default);
    let changed = widgets::slider_row(
        ui,
        p,
        label,
        &mut v,
        lo..=hi,
        step,
        fmt,
        Some(desc),
    );
    if changed {
        let snapped = ((v / step).round() * step * 1000.0).round() / 1000.0;
        app.set_shell_num(key, snapped);
    }
}

#[allow(clippy::too_many_arguments)]
fn text_row(
    ui: &mut Ui,
    p: &Palette,
    app: &mut App,
    key: &str,
    label: &str,
    default: &str,
    hint: &str,
    desc: &str,
) {
    let mut v = app.shell_str(key, default);
    if widgets::text_field_row(ui, p, label, &mut v, hint, Some(desc)) {
        app.set_shell_str(key, v.trim().to_string());
    }
}

pub fn draw(app: &mut App, ui: &mut Ui, p: &Palette) {
    page_title(ui, p, Page::Shell.title(), Page::Shell.subtitle());

    // ----- Tipografia e forma -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::SHAPE),
            "Tipografia e ícones",
            Some("Tamanhos em pixels e famílias de fonte usadas pelos widgets do shell."),
        );
        int_slider(
            ui,
            p,
            app,
            "fontSize",
            "Tamanho da fonte",
            13.0,
            9,
            20,
            " px",
            "Fonte padrão dos textos (Config.js: fontSize).",
        );
        int_slider(
            ui,
            p,
            app,
            "iconSize",
            "Tamanho dos ícones",
            15.0,
            9,
            24,
            " px",
            "Tamanho dos ícones da barra e dos widgets (iconSize).",
        );
        text_row(
            ui,
            p,
            app,
            "fontFamily",
            "Fonte da interface",
            "Inter",
            "Inter",
            "Família de fonte para textos (fontFamily).",
        );
        text_row(
            ui,
            p,
            app,
            "iconFontFamily",
            "Fonte dos ícones",
            "JetBrainsMono Nerd Font",
            "JetBrainsMono Nerd Font",
            "Família Nerd Font para os glifos (iconFontFamily).",
        );
    });
    ui.add_space(12.0);

    // ----- Barra -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::SHELL),
            "Barra",
            Some("Dimensões, margem, cantos e opacidade do fundo da barra superior."),
        );
        int_slider(
            ui,
            p,
            app,
            "barHeight",
            "Altura",
            38.0,
            24,
            64,
            " px",
            "Altura da barra (barHeight).",
        );
        int_slider(
            ui,
            p,
            app,
            "barMargin",
            "Margem da tela",
            8.0,
            0,
            24,
            " px",
            "Distância da barra até as bordas da tela (barMargin).",
        );
        int_slider(
            ui,
            p,
            app,
            "barRadius",
            "Arredondamento",
            13.0,
            0,
            32,
            " px",
            "Cantos arredondados da barra (barRadius).",
        );
        float_slider(
            ui,
            p,
            app,
            "barBackgroundOpacity",
            "Opacidade do fundo",
            0.94,
            0.30,
            1.0,
            0.01,
            |v| format!("{:.0}%", v * 100.0),
            "Opacidade do fundo da barra (barBackgroundOpacity).",
        );
        int_slider(
            ui,
            p,
            app,
            "barSpacing",
            "Espaçamento entre módulos",
            2.0,
            0,
            12,
            " px",
            "Espaço entre os módulos da barra (barSpacing).",
        );
        widgets::divider(ui, p);
        int_slider(
            ui,
            p,
            app,
            "workspaceCount",
            "Quantidade de workspaces",
            5.0,
            1,
            10,
            "",
            "Workspaces exibidos na barra (workspaceCount).",
        );
        ui.add_space(4.0);
        widgets::section_label(ui, p, "Módulos visíveis");
        let avail = ui.available_width();
        let cols = if avail >= 520.0 { 2 } else { 1 };
        let gap = 16.0;
        let col_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(160.0);
        let mut idx = 0usize;
        while idx < MODULES.len() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for j in 0..cols {
                    let k = idx + j;
                    if k >= MODULES.len() {
                        break;
                    }
                    let (key, label) = MODULES[k];
                    ui.allocate_ui_with_layout(
                        Vec2::new(col_w, 30.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            let mut on = app.shell_bool(key, true);
                            if widgets::toggle_row(ui, p, label, None, &mut on) {
                                app.set_shell_bool(key, on);
                            }
                        },
                    );
                }
            });
            ui.add_space(2.0);
            idx += cols;
        }
    });
    ui.add_space(12.0);

    // ----- Launcher -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::SEARCH),
            "Launcher",
            Some("Painel de busca de aplicativos (aberto com SUPER+R ou SUPER+D)."),
        );
        int_slider(
            ui,
            p,
            app,
            "launcherWidth",
            "Largura",
            640.0,
            400,
            1100,
            " px",
            "Largura do painel do launcher (launcherWidth).",
        );
        int_slider(
            ui,
            p,
            app,
            "launcherTopMargin",
            "Margem superior",
            130.0,
            40,
            420,
            " px",
            "Distância do topo da tela (launcherTopMargin).",
        );
        int_slider(
            ui,
            p,
            app,
            "launcherMaxResults",
            "Máximo de resultados",
            9.0,
            3,
            20,
            "",
            "Quantidade máxima de resultados exibidos (launcherMaxResults).",
        );
    });
    ui.add_space(12.0);

    // ----- Clipboard -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::LAYERS),
            "Histórico de clipboard",
            Some("Lista do cliphist (aberta com SUPER+SHIFT+V)."),
        );
        int_slider(
            ui,
            p,
            app,
            "clipboardWidth",
            "Largura",
            600.0,
            400,
            1100,
            " px",
            "Largura do painel de clipboard (clipboardWidth).",
        );
        int_slider(
            ui,
            p,
            app,
            "clipboardTopMargin",
            "Margem superior",
            120.0,
            40,
            420,
            " px",
            "Distância do topo da tela (clipboardTopMargin).",
        );
        int_slider(
            ui,
            p,
            app,
            "clipboardMaxEntries",
            "Máximo de entradas",
            150.0,
            20,
            500,
            "",
            "Itens carregados do histórico (clipboardMaxEntries).",
        );
    });
    ui.add_space(12.0);

    // ----- OSD -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::BRIGHTNESS),
            "OSD",
            Some("Indicador na tela ao ajustar volume, brilho etc."),
        );
        int_slider(
            ui,
            p,
            app,
            "osdWidth",
            "Largura",
            300.0,
            200,
            600,
            " px",
            "Largura do OSD (osdWidth).",
        );
        int_slider(
            ui,
            p,
            app,
            "osdHeight",
            "Altura",
            46.0,
            30,
            90,
            " px",
            "Altura do OSD (osdHeight).",
        );
        int_slider(
            ui,
            p,
            app,
            "osdTimeout",
            "Tempo visível",
            1500.0,
            500,
            5000,
            " ms",
            "Tempo até o OSD sumir (osdTimeout).",
        );
        float_slider(
            ui,
            p,
            app,
            "volumeStep",
            "Passo do volume",
            0.05,
            0.01,
            0.20,
            0.01,
            |v| format!("{:.0}%", v * 100.0),
            "Quanto o volume muda por acionamento (volumeStep; 0.05 = 5%).",
        );
    });
    ui.add_space(12.0);

    // ----- Notificações -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::BELL),
            "Notificações",
            Some("Posição, tamanho e tempo de vida dos toasts (abertas com SUPER+N)."),
        );
        int_slider(
            ui,
            p,
            app,
            "notificationWidth",
            "Largura",
            380.0,
            280,
            700,
            " px",
            "Largura de cada notificação (notificationWidth).",
        );
        int_slider(
            ui,
            p,
            app,
            "notificationTimeout",
            "Duração na tela",
            5000.0,
            1000,
            15000,
            " ms",
            "Tempo antes de esconder um toast (notificationTimeout).",
        );
        int_slider(
            ui,
            p,
            app,
            "notificationMaxToasts",
            "Máximo de toasts",
            4.0,
            1,
            10,
            "",
            "Notificações visíveis ao mesmo tempo (notificationMaxToasts).",
        );
        int_slider(
            ui,
            p,
            app,
            "notificationHistoryMax",
            "Máximo no histórico",
            40.0,
            10,
            200,
            "",
            "Itens mantidos no histórico (notificationHistoryMax).",
        );
    });
    ui.add_space(12.0);

    // ----- Rodapé: salvar / aplicar -----
    let dirty = app.shell_dirty();
    let waiting = app.shell_waiting_reload();
    let reloading = app.shell_reloading;
    let saved_flash = app.shell_saved_flash();
    let mut auto = app.auto_reload_shell;
    let mut apply_clicked = false;
    widgets::card(ui, p, |ui| {
        apply_clicked = apply_footer(
            ui,
            p,
            FooterState {
                auto: &mut auto,
                dirty,
                waiting_reload: waiting,
                reloading,
                saved_flash,
                label: "Quickshell",
            },
        );
        ui.add_space(8.0);
        ui.add(
            Label::new(
                RichText::new(
                    "Edições são gravadas em ~/.config/quickshell/rice/Config.js preservando comentários e os scripts sysPollScript/statsScript. Alterações externas no arquivo aparecem aqui automaticamente.",
                )
                .size(11.0)
                .color(p.on_surface_variant),
            )
            .wrap(),
        );
    });

    app.auto_reload_shell = auto;
    if apply_clicked {
        app.shell_apply_now();
    }
}
