-- Aparência, animações, input e opções de render.
-- Cores e perfil de performance vêm de config/theme.lua.
local T = require("config.theme")
local fx = T.fx
local c = T.colors

hl.config({
    general = {
        gaps_in = T.gaps_in,
        gaps_out = T.gaps_out,
        border_size = T.border_size,
        col = {
            active_border = T.border_active,
            inactive_border = T.border_inactive,
        },
        resize_on_border = true,
        allow_tearing = false,
        layout = "dwindle",
    },

    decoration = {
        rounding = T.rounding,
        rounding_power = T.rounding_power,
        active_opacity = 1.0,
        inactive_opacity = 1.0,

        shadow = {
            enabled = fx.shadow,
            range = fx.shadow_range,
            render_power = 3,
            color = T.shadow_color,
        },

        blur = {
            enabled = fx.blur,
            variant = 0,             -- 0 = blur clássico (variantes novas custam GPU/CPU)
            size = fx.blur_size,
            passes = fx.blur_passes,
            vibrancy = 0.1696,
            xray = true,             -- flutuantes não re-borram janelas tileadas atrás
            ignore_opacity = false,  -- só borra onde a superfície é realmente translúcida
            special = false,         -- blur no workspace especial é caro
            popups = false,
            new_optimizations = true,
        },
        -- motion_blur / wobble ficam no padrão (desligados): efeitos caros
    },

    animations = {
        enabled = true,
    },

    input = {
        kb_layout = "br",
        kb_variant = "",
        kb_model = "",
        kb_options = "",
        kb_rules = "",
        follow_mouse = 1,
        sensitivity = 0,
        touchpad = {
            natural_scroll = false,
        },
    },

    dwindle = {
        preserve_split = true,
    },

    master = {
        new_status = "master",
    },

    misc = {
        force_default_wallpaper = 0,
        disable_hyprland_logo = true,
        disable_splash_rendering = true,
    },

    render = {
        direct_scanout = 1,           -- scanout direto em fullscreen (vídeo/jogo)
        new_render_scheduling = true, -- descrição oficial: melhora FPS em hardware fraco
    },
})

-- Curvas das animações
hl.curve("easeOutQuint", { type = "bezier", points = { { 0.23, 1 }, { 0.32, 1 } } })
hl.curve("almostLinear", { type = "bezier", points = { { 0.5, 0.5 }, { 0.75, 1 } } })
hl.curve("quick",        { type = "bezier", points = { { 0.15, 0 }, { 0.1, 1 } } })

hl.animation({ leaf = "global",     enabled = true, speed = 10,   bezier = "default" })
hl.animation({ leaf = "border",     enabled = true, speed = 5.39, bezier = "easeOutQuint" })
hl.animation({ leaf = "windows",    enabled = true, speed = 4.79, bezier = "easeOutQuint" })
hl.animation({ leaf = "windowsIn",  enabled = true, speed = 4.1,  bezier = "easeOutQuint", style = "popin 87%" })
hl.animation({ leaf = "windowsOut", enabled = true, speed = 1.49, bezier = "quick",        style = "popin 87%" })
hl.animation({ leaf = "fadeIn",     enabled = true, speed = 1.73, bezier = "almostLinear" })
hl.animation({ leaf = "fadeOut",    enabled = true, speed = 1.46, bezier = "almostLinear" })
hl.animation({ leaf = "layers",     enabled = true, speed = 3.81, bezier = "easeOutQuint" })
hl.animation({ leaf = "workspaces", enabled = true, speed = 1.94, bezier = "almostLinear", style = "fade" })

-- Gestos do touchpad: 3 dedos na horizontal troca de workspace
hl.gesture({
    fingers   = 3,
    direction = "horizontal",
    action    = "workspace",
})
