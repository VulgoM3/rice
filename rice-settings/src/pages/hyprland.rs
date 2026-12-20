//! Página do Hyprland: perfil de performance, geometria e entrada.

use crate::app::{App, Page};
use crate::pages::{apply_footer, page_title, FooterState};
use crate::theme::Palette;
use crate::widgets::{self, icons};
use eframe::egui::{Label, RichText, Ui, Vec2};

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
