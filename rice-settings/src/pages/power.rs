//! Página de energia: idle, bloqueio de tela, apagar tela (DPMS), redução de
//! brilho e suspensão automática — edita `~/.config/hypr/hypridle.conf`.

use crate::app::{App, Page};
use crate::config::HyprIdleValues;
use crate::pages::{apply_footer, page_title, status_pill, FooterState};
use crate::theme::Palette;
use crate::widgets::{self, icons};
use eframe::egui::{Label, RichText, Ui, Vec2};

fn fmt_duration(seconds: i64) -> String {
    let s = seconds.max(0);
    if s < 60 {
        format!("{} s", s)
    } else {
        let m = s / 60;
        let rest = s % 60;
        if rest == 0 {
            format!("{} min", m)
        } else {
            format!("{} min {} s", m, rest)
        }
    }
}

fn summary(v: &HyprIdleValues) -> String {
    let mut parts: Vec<String> = Vec::new();
    if v.dim_enabled {
        parts.push(format!("brilho {}% em {}", v.dim_brightness, fmt_duration(v.dim_timeout)));
    }
    if v.lock_enabled {
        parts.push(format!("bloqueia em {}", fmt_duration(v.lock_timeout)));
    }
    if v.dpms_enabled {
        parts.push(format!("tela em {}", fmt_duration(v.dpms_timeout)));
    }
    if v.suspend_enabled {
        parts.push(format!("suspende em {}", fmt_duration(v.suspend_timeout)));
    }
    if parts.is_empty() {
        "nada automático (tudo desligado)".to_string()
    } else {
        parts.join(" · ")
    }
}

fn timeout_slider(
    ui: &mut Ui,
    p: &Palette,
    app: &mut App,
    label: &str,
    desc: &str,
    lo: i64,
    hi: i64,
    step: i64,
    get: impl Fn(&HyprIdleValues) -> i64,
    set: impl Fn(&mut HyprIdleValues, i64),
) {
    let mut value = get(&app.idle) as f64;
    let changed = widgets::slider_row(
        ui,
        p,
        label,
        &mut value,
        lo as f64..=hi as f64,
        step as f64,
        |x| fmt_duration(x.round() as i64),
        Some(desc),
    );
    if changed {
        let snapped = ((value / step as f64).round() * step as f64) as i64;
        app.update_idle(|v| set(v, snapped));
    }
}

pub fn draw(app: &mut App, ui: &mut Ui, p: &Palette) {
    page_title(ui, p, Page::Power.title(), Page::Power.subtitle());

    // ----- Serviço -----
    let running = app.services.hypridle;
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::LIGHTNING),
            "hypridle",
            Some("O daemon de idle do Hyprland é iniciado junto com a sessão (autostart.lua). As regras abaixo ficam em ~/.config/hypr/hypridle.conf."),
        );
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            status_pill(ui, p, "hypridle", running);
            ui.add(
                Label::new(
                    RichText::new(if running {
                        "Rodando — os tempos são recarregados ao aplicar."
                    } else {
                        "Parado — ao aplicar, o Rice Settings inicia o hypridle."
                    })
                    .size(12.0)
                    .color(p.on_surface_variant),
                )
                .wrap(),
            );
        });
    });
    ui.add_space(12.0);

    // ----- Presets -----
    let presets: [(&str, &str, &str, HyprIdleValues); 3] = [
        (
            "Padrão do rice",
            "bloqueia 5 min · apaga 5:30",
            icons::BALANCE,
            HyprIdleValues::default(),
        ),
        (
            "Economia de energia",
            "brilho 2 min · tela 5 · dorme 15",
            icons::LIGHTNING,
            HyprIdleValues {
                dim_enabled: true,
                dim_timeout: 120,
                dim_brightness: 10,
                lock_enabled: true,
                lock_timeout: 180,
                dpms_enabled: true,
                dpms_timeout: 300,
                suspend_enabled: true,
                suspend_timeout: 900,
            },
        ),
        (
            "Só bloquear",
            "bloqueia 5 · apaga 10 min",
            icons::LOCK,
            HyprIdleValues {
                dim_enabled: false,
                dim_timeout: 150,
                dim_brightness: 10,
                lock_enabled: true,
                lock_timeout: 300,
                dpms_enabled: true,
                dpms_timeout: 600,
                suspend_enabled: false,
                suspend_timeout: 1800,
            },
        ),
    ];
    let mut chosen: Option<HyprIdleValues> = None;
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::SPARK),
            "Presets rápidos",
            Some("Combinações comuns em rices (HyDE, JaKooLit, ML4W): um clique ajusta todos os tempos e você pode refinar abaixo."),
        );
        let avail = ui.available_width();
        let gap = 8.0;
        let cols = if avail >= 960.0 { 3 } else if avail >= 620.0 { 2 } else { 1 };
        let w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(180.0);
        let mut idx = 0usize;
        while idx < presets.len() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for j in 0..cols {
                    let k = idx + j;
                    if k >= presets.len() {
                        break;
                    }
                    let (name, desc, icon, vals) = &presets[k];
                    let selected = app.idle == *vals;
                    let tip = format!("{}: {}", name, summary(vals));
                    if widgets::option_tile(ui, p, name, desc, icon, selected, Vec2::new(w, 60.0))
                        .on_hover_text(tip)
                        .clicked()
                        && !selected
                    {
                        chosen = Some(vals.clone());
                    }
                }
            });
            ui.add_space(4.0);
            idx += cols;
        }
        ui.add(
            Label::new(
                RichText::new(format!("Agora: {}.", summary(&app.idle)))
                    .size(11.5)
                    .color(p.on_surface_variant),
            )
            .wrap(),
        );
    });
    ui.add_space(12.0);
    if let Some(vals) = chosen {
        app.update_idle(|v| *v = vals);
    }

    // ----- Ações automáticas -----
    widgets::card(ui, p, |ui| {
        widgets::card_header(
            ui,
            p,
            Some(icons::LIGHTNING),
            "Ações por inatividade",
            Some("Cada ação tem um tempo próprio (em segundos de inatividade) e pode ser ligada ou desligada. A ordem recomendada é reduzir o brilho antes de bloquear e apagar a tela depois de bloquear."),
        );

        // Reduzir brilho
        let mut on = app.idle.dim_enabled;
        if widgets::toggle_row(
            ui,
            p,
            "Reduzir o brilho antes de bloquear",
            Some("Útil em notebooks: usa brightnessctl para baixar o brilho e restaura ao voltar a atividade."),
            &mut on,
        ) {
            app.update_idle(|v| v.dim_enabled = on);
        }
        if app.idle.dim_enabled {
            ui.add_space(2.0);
            timeout_slider(
                ui,
                p,
                app,
                "Tempo para reduzir o brilho",
                "Inatividade necessária antes de diminuir o brilho (listener com brightnessctl).",
                30,
                3600,
                30,
                |v| v.dim_timeout,
                |v, x| v.dim_timeout = x,
            );
            let mut brightness = app.idle.dim_brightness as f64;
            if widgets::slider_row(
                ui,
                p,
                "Brilho ao reduzir",
                &mut brightness,
                5.0..=50.0,
                1.0,
                |x| format!("{}%", x.round() as i64),
                Some("Brilho aplicado por brightnessctl -s set N% (restaurado com brightnessctl -r)."),
            ) {
                let b = brightness.round() as i64;
                app.update_idle(|v| v.dim_brightness = b);
            }
        }
        ui.add_space(4.0);
        widgets::divider(ui, p);
        ui.add_space(4.0);

        // Bloquear
        let mut on = app.idle.lock_enabled;
        if widgets::toggle_row(
            ui,
            p,
            "Bloquear a tela",
            Some("Trava a sessão com loginctl lock-session (hyprlock). Evita que alguém use o computador enquanto você está fora."),
            &mut on,
        ) {
            app.update_idle(|v| v.lock_enabled = on);
        }
        if app.idle.lock_enabled {
            ui.add_space(2.0);
            timeout_slider(
                ui,
                p,
                app,
                "Tempo para bloquear",
                "Inatividade necessária antes de bloquear a sessão.",
                30,
                3600,
                30,
                |v| v.lock_timeout,
                |v, x| v.lock_timeout = x,
            );
        }
        ui.add_space(4.0);
        widgets::divider(ui, p);
        ui.add_space(4.0);

        // Apagar tela
        let mut on = app.idle.dpms_enabled;
        if widgets::toggle_row(
            ui,
            p,
            "Apagar a tela (DPMS)",
            Some("Desliga o vídeo do monitor após o tempo escolhido e religa ao mexer no mouse/teclado — a sessão e os apps continuam rodando."),
            &mut on,
        ) {
            app.update_idle(|v| v.dpms_enabled = on);
        }
        if app.idle.dpms_enabled {
            ui.add_space(2.0);
            timeout_slider(
                ui,
                p,
                app,
                "Tempo para apagar a tela",
                "Inatividade necessária antes de desligar o vídeo (hyprctl dispatch dpms off).",
                30,
                3600,
                30,
                |v| v.dpms_timeout,
                |v, x| v.dpms_timeout = x,
            );
        }
        ui.add_space(4.0);
        widgets::divider(ui, p);
        ui.add_space(4.0);

        // Suspender
        let mut on = app.idle.suspend_enabled;
        if widgets::toggle_row(
            ui,
            p,
            "Suspender o computador",
            Some("Roda systemctl suspend (a tela é bloqueada antes de dormir). Desligado por padrão para não interromper downloads ou música."),
            &mut on,
        ) {
            app.update_idle(|v| v.suspend_enabled = on);
        }
        if app.idle.suspend_enabled {
            ui.add_space(2.0);
            timeout_slider(
                ui,
                p,
                app,
                "Tempo para suspender",
                "Inatividade necessária antes de suspender a máquina (systemctl suspend).",
                60,
                14400,
                60,
                |v| v.suspend_timeout,
                |v, x| v.suspend_timeout = x,
            );
        }
    });
    ui.add_space(12.0);

    // ----- Rodapé: salvar / aplicar -----
    let dirty = app.idle_dirty();
    let waiting = app.idle_waiting_reload();
    let reloading = app.idle_reloading;
    let saved_flash = app.idle_saved_flash();
    let mut auto = app.auto_reload_idle;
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
                label: "hypridle",
            },
        );
        ui.add_space(8.0);
        ui.add(
            Label::new(
                RichText::new(
                    "Salvo em ~/.config/hypr/hypridle.conf: o bloco general e listeners personalizados são preservados; os listeners gerenciados usam o comando de DPMS do Hyprland 0.57. Ao aplicar, o hypridle é reiniciado para reler o arquivo.",
                )
                .size(11.0)
                .color(p.on_surface_variant),
            )
            .wrap(),
        );
    });

    app.auto_reload_idle = auto;
    if apply_clicked {
        app.idle_apply_now();
    }
}
