//! Página do Hyprland: monitores/resolução, perfil de performance, geometria e entrada.

use crate::app::{App, Page};
use crate::backend::LiveMonitor;
use crate::pages::{apply_footer, page_title, FooterState};
use crate::theme::{with_alpha, Palette};
use crate::widgets::{self, icons};
use eframe::egui::{Align, ComboBox, Label, Layout, RichText, Ui, Vec2};

fn format_refresh(v: f64) -> String {
    let mut s = format!("{:.2}", v);
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    s
}

fn format_mode_label(mode: &str) -> String {
    let m = mode.trim();
    match m {
        "preferred" => "Preferido (nativo do monitor)".to_string(),
        "highres" => "Maior resolução (highres)".to_string(),
        "highrr" => "Maior taxa de atualização (highrr)".to_string(),
        "maxwidth" => "Maior largura (maxwidth)".to_string(),
        _ => {
            let (res, refresh) = match m.split_once('@') {
                Some((r, hz)) => (r, Some(hz)),
                None => (m, None),
            };
            let dims = res
                .split_once('x')
                .or_else(|| res.split_once('X'))
                .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)));
            match dims {
                Some((w, h)) => {
                    let base = format!("{} × {}", w, h);
                    match refresh {
                        Some(hz) => {
                            let hz = hz.trim_end_matches("Hz").trim();
                            match hz.parse::<f64>() {
                                Ok(v) => format!("{} @ {} Hz", base, format_refresh(v)),
                                Err(_) => format!("{} @ {}", base, hz),
                            }
                        }
                        None => base,
                    }
                }
                None => m.to_string(),
            }
        }
    }
}

fn parse_mode_dims(mode: &str) -> Option<(u32, u32, Option<f64>)> {
    let (res, refresh) = match mode.trim().split_once('@') {
        Some((r, hz)) => (
            r,
            hz.trim_end_matches("Hz").trim().parse::<f64>().ok(),
        ),
        None => (mode.trim(), None),
    };
    let (w, h) = res.split_once('x').or_else(|| res.split_once('X'))?;
    Some((w.parse().ok()?, h.parse().ok()?, refresh))
}

fn live_mode_label(mon: &LiveMonitor) -> String {
    if mon.width == 0 || mon.height == 0 {
        "modo desconhecido".to_string()
    } else {
        format!(
            "{} × {} @ {} Hz",
            mon.width,
            mon.height,
            format_refresh(mon.refresh)
        )
    }
}

/// True quando o modo configurado em `monitors.lua` claramente difere do modo ativo.
fn mode_differs_from_live(mode: &str, mon: &LiveMonitor) -> bool {
    let Some((w, h, refresh)) = parse_mode_dims(mode) else {
        return false;
    };
    if mon.width == 0 || mon.height == 0 {
        return false;
    }
    if w != mon.width || h != mon.height {
        return true;
    }
    match refresh {
        Some(r) => (r - mon.refresh).abs() > 0.5,
        None => false,
    }
}

const PERF_IDS: [&str; 3] = ["max", "balanced", "eye_candy"];
const PERF_NAMES: [&str; 3] = ["Máximo", "Equilibrado", "Eye candy"];
const PERF_DESCS: [&str; 3] = [
    "Sem blur e sem sombras — foco em FPS e latência",
    "Blur leve + sombras (padrão do rice)",
    "Blur mais forte + sombras maiores — mais bonito, mais custo",
];
const PERF_ICONS: [&str; 3] = [icons::ROCKET, icons::BALANCE, icons::CREATION];
const PERF_DETAILS: [&str; 3] = [
    "blur desligado · sombras desligadas · blur_size 3 · 1 passe · shadow_range 4",
    "blur ligado · sombras ligadas · blur_size 4 · 1 passe · shadow_range 8",
    "blur ligado · sombras ligadas · blur_size 5 · 2 passes · shadow_range 12",
];

pub fn draw(app: &mut App, ui: &mut Ui, p: &Palette) {
    page_title(ui, p, Page::Hyprland.title(), Page::Hyprland.subtitle());

    // ----- Monitores e resolução -----
    let mut refresh_monitors = false;
    let mut monitor_change: Option<(String, String)> = None;
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::MONITOR),
            "Monitores e resolução",
            Some("Escolha a resolução e a taxa de atualização de cada monitor. A alteração é salva em monitors.lua e aplicada com hyprctl reload."),
        );

        if app.monitors.is_empty() {
            let msg = app
                .monitors_error
                .clone()
                .unwrap_or_else(|| "Nenhum monitor ativo detectado pelo hyprctl.".to_string());
            ui.add(
                Label::new(RichText::new(msg).size(12.5).color(widgets::warn_color(p))).wrap(),
            );
            if !app.monitor_rules.is_empty() {
                ui.add_space(8.0);
                widgets::section_label(ui, p, "Regras em monitors.lua");
                for rule in &app.monitor_rules {
                    let label = if rule.output.is_empty() {
                        "(padrão / todos)".to_string()
                    } else {
                        rule.output.clone()
                    };
                    ui.add(
                        Label::new(
                            RichText::new(format!(
                                "{} · {}",
                                label,
                                format_mode_label(&rule.mode)
                            ))
                            .size(12.0)
                            .color(p.on_surface_variant),
                        )
                        .wrap(),
                    );
                }
            }
        } else {
            for (idx, mon) in app.monitors.iter().enumerate() {
                if idx > 0 {
                    ui.add_space(8.0);
                    widgets::divider(ui, p);
                    ui.add_space(8.0);
                }
                let configured = app.monitor_mode_for(&mon.name);
                ui.horizontal(|ui| {
                    ui.add(
                        Label::new(
                            RichText::new(&mon.name)
                                .size(15.0)
                                .strong()
                                .color(p.on_surface),
                        ),
                    );
                    if mon.disabled {
                        widgets::badge(
                            ui,
                            "desativado",
                            widgets::warn_color(p),
                            with_alpha(widgets::warn_color(p), 0.14),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add(Label::new(
                            RichText::new(format!("Em uso: {}", live_mode_label(mon)))
                                .size(11.5)
                                .color(p.primary),
                        ));
                    });
                });
                if !mon.description.is_empty() {
                    ui.add(
                        Label::new(
                            RichText::new(&mon.description)
                                .size(11.0)
                                .color(p.on_surface_variant),
                        )
                        .truncate(),
                    );
                }
                ui.add_space(6.0);

                let mut options: Vec<(String, String)> = vec![
                    ("preferred".to_string(), format_mode_label("preferred")),
                    ("highres".to_string(), format_mode_label("highres")),
                    ("highrr".to_string(), format_mode_label("highrr")),
                ];
                for m in &mon.modes {
                    options.push((m.clone(), format_mode_label(m)));
                }
                if !options.iter().any(|(v, _)| v == &configured) {
                    options.push((configured.clone(), format_mode_label(&configured)));
                }
                let selected_label = format_mode_label(&configured);

                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(250.0, 34.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add(
                                Label::new(
                                    RichText::new("Resolução e taxa de atualização")
                                        .size(13.0)
                                        .color(p.on_surface),
                                )
                                .wrap(),
                            );
                        },
                    );
                    ComboBox::from_id_salt(("monitor-mode", &mon.name))
                        .width(290.0)
                        .height(320.0)
                        .selected_text(
                            RichText::new(selected_label).size(13.0).color(p.on_surface),
                        )
                        .show_ui(ui, |ui| {
                            for (val, label) in &options {
                                let selected = *val == configured;
                                if ui.selectable_label(selected, label).clicked() && !selected {
                                    monitor_change = Some((mon.name.clone(), val.clone()));
                                }
                            }
                        });
                });
                ui.add_space(4.0);
                if mode_differs_from_live(&configured, mon) {
                    ui.add(
                        Label::new(
                            RichText::new(format!(
                                "Configurado em monitors.lua: {} — o modo ativo difere do configurado. Recarregue o Hyprland se necessário.",
                                format_mode_label(&configured)
                            ))
                            .size(11.0)
                            .color(widgets::warn_color(p)),
                        )
                        .wrap(),
                    );
                } else {
                    ui.add(
                        Label::new(
                            RichText::new(format!(
                                "Configurado em monitors.lua: {}",
                                format_mode_label(&configured)
                            ))
                            .size(11.0)
                            .color(p.on_surface_variant),
                        )
                        .wrap(),
                    );
                }
            }
        }

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if widgets::button(
                ui,
                p,
                "Atualizar monitores",
                Some(icons::REFRESH),
                widgets::BtnKind::Outlined,
            )
            .clicked()
            {
                refresh_monitors = true;
            }
            ui.add(
                Label::new(
                    RichText::new("Detectado via hyprctl monitors -j · alterações aplicadas na hora.")
                        .size(11.0)
                        .color(p.on_surface_variant),
                )
                .wrap(),
            );
        });
    });
    ui.add_space(12.0);
    if refresh_monitors {
        app.refresh_monitors();
    }
    if let Some((name, mode)) = monitor_change {
        if let Err(e) = app.set_monitor_mode(&name, &mode) {
            app.error(e);
        }
    }

    // ----- Perfil de performance -----
    let current = app.theme_lua.perf.clone();
    let sel = PERF_IDS.iter().position(|id| *id == current).unwrap_or(1);
    let mut clicked_perf: Option<&'static str> = None;
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::SPEED),
            "Perfil de performance",
            Some("Controla blur, sombras e passes em theme.lua. O Hyprland recarrega automaticamente."),
        );
        let avail = ui.available_width();
        for (i, id) in PERF_IDS.iter().enumerate() {
            let selected = current == *id;
            let resp = widgets::option_tile(
                ui,
                p,
                PERF_NAMES[i],
                PERF_DESCS[i],
                PERF_ICONS[i],
                selected,
                Vec2::new(avail, 54.0),
            );
            if resp.clicked() && !selected {
                clicked_perf = Some(*id);
            }
            ui.add_space(6.0);
        }
        ui.add_space(2.0);
        ui.add(
            Label::new(
                RichText::new(format!("Efeitos do perfil: {}.", PERF_DETAILS[sel]))
                    .size(11.0)
                    .color(p.on_surface_variant),
            )
            .wrap(),
        );
    });
    ui.add_space(12.0);
    if let Some(id) = clicked_perf {
        app.set_perf(id);
    }

    // ----- Geometria e bordas -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::ASPECT),
            "Geometria e bordas",
            Some("Valores aplicados pelo Hyprland a partir de theme.lua."),
        );
        let mut v = app.theme_lua.gaps_in as f64;
        if widgets::slider_row(
            ui,
            p,
            "Espaço interno (gaps_in)",
            &mut v,
            0.0..=20.0,
            1.0,
            |x| format!("{} px", x.round() as i64),
            Some("Espaço entre janelas no mesmo workspace."),
        ) {
            app.set_gaps_in(v.round() as i64);
        }
        let mut v = app.theme_lua.gaps_out as f64;
        if widgets::slider_row(
            ui,
            p,
            "Espaço externo (gaps_out)",
            &mut v,
            0.0..=40.0,
            1.0,
            |x| format!("{} px", x.round() as i64),
            Some("Margem entre as janelas e as bordas da tela."),
        ) {
            app.set_gaps_out(v.round() as i64);
        }
        let mut v = app.theme_lua.border_size as f64;
        if widgets::slider_row(
            ui,
            p,
            "Espessura da borda (border_size)",
            &mut v,
            0.0..=6.0,
            1.0,
            |x| format!("{} px", x.round() as i64),
            Some("Tamanho da borda das janelas (0 = sem borda)."),
        ) {
            app.set_border_size(v.round() as i64);
        }
        let mut v = app.theme_lua.rounding as f64;
        if widgets::slider_row(
            ui,
            p,
            "Arredondamento (rounding)",
            &mut v,
            0.0..=24.0,
            1.0,
            |x| format!("{} px", x.round() as i64),
            Some("Raio dos cantos das janelas."),
        ) {
            app.set_rounding(v.round() as i64);
        }
        let mut v = app.theme_lua.rounding_power;
        if widgets::slider_row(
            ui,
            p,
            "Curva do arredondamento (rounding_power)",
            &mut v,
            1.0..=3.0,
            0.1,
            |x| format!("{:.1}", x),
            Some("Suavidade da curva dos cantos (squircle em valores maiores)."),
        ) {
            let snapped = (v * 10.0).round() / 10.0;
            app.set_rounding_power(snapped);
        }
    });
    ui.add_space(12.0);

    // ----- Teclado e mouse -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::KEYBOARD),
            "Teclado e mouse",
            Some("Bloco input de general.lua — layout XKB e sensibilidade do mouse."),
        );
        let mut kb_layout = app.general_lua.kb_layout.clone();
        if widgets::text_field_row(
            ui,
            p,
            "Layout do teclado",
            &mut kb_layout,
            "br, us, de…",
            Some("Layout XKB (kb_layout). Ex.: br, us, de, es, fr."),
        ) {
            app.set_kb_layout(kb_layout.trim().to_string());
        }
        let mut kb_variant = app.general_lua.kb_variant.clone();
        if widgets::text_field_row(
            ui,
            p,
            "Variante",
            &mut kb_variant,
            "abnt2, intl… (vazio = padrão)",
            Some("Variante do layout (kb_variant). Ex.: abnt2 para teclado brasileiro ABNT2."),
        ) {
            app.set_kb_variant(kb_variant.trim().to_string());
        }
        let mut kb_options = app.general_lua.kb_options.clone();
        if widgets::text_field_row(
            ui,
            p,
            "Opções XKB",
            &mut kb_options,
            "caps:swapescape, grp:alt_shift_toggle…",
            Some("Opções separadas por vírgula (kb_options). Ex.: caps:swapescape, grp:alt_shift_toggle."),
        ) {
            app.set_kb_options(kb_options.trim().to_string());
        }
        let mut sens = app.general_lua.sensitivity;
        if widgets::slider_row(
            ui,
            p,
            "Sensibilidade do mouse",
            &mut sens,
            -1.0..=1.0,
            0.05,
            |x| format!("{:+.2}", x),
            Some("Sensibilidade do ponteiro (sensitivity). 0 é o padrão; negativo deixa mais lento."),
        ) {
            let snapped = (sens * 20.0).round() / 20.0;
            app.set_sensitivity(snapped);
        }
    });
    ui.add_space(12.0);

    // ----- Rodapé: salvar / aplicar -----
    let dirty = app.hypr_dirty();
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
                dirty,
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
                    "Salvo em ~/.config/hypr/config/theme.lua e general.lua (somente os campos editáveis; comentários são preservados). Após recarregar, o app verifica hyprctl configerrors.",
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
