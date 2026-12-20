-- Regras de janela.

hl.window_rule({
    name  = "suppress-maximize-events",
    match = { class = ".*" },
    suppress_event = "maximize",
})

hl.window_rule({
    name  = "fix-xwayland-drags",
    match = {
        class      = "^$",
        title      = "^$",
        xwayland   = true,
        float      = true,
        fullscreen = false,
        pin        = false,
    },
    no_focus = true,
})

hl.window_rule({
    name  = "move-hyprland-run",
    match = { class = "hyprland-run" },
    move  = "20 monitor_h-120",
    float = true,
})

-- Diálogos de configuração: flutuam e centralizam
hl.window_rule({
    name  = "float-dialogs",
    match = { class = "^(blueman-manager|org\\.pulseaudio\\.pavucontrol|nm-connection-editor)$" },
    float = true,
    center = true,
})

-- Rice Settings / Rice Wallpapers: janela flutuante centralizada
hl.window_rule({
    name  = "rice-tools",
    match = { class = "^(rice-settings|rice-wallpaper)$" },
    float = true,
    center = true,
})

-- Blur (efeito de vidro) dos painéis do Quickshell (barra, launcher, menus).
-- Só é aplicado quando o perfil de performance tem blur ligado (theme.lua).
local T = require("config.theme")
if T.fx and T.fx.blur then
    -- ignore_alpha faz o Hyprland borrar só as superfícies quase opacas
    -- (cartões e barra), deixando o scrim escuro de fundo sem blur.
    local glass_panels = {
        "rice-bar",
        "rice-launcher",
        "rice-clipboard",
        "rice-powermenu",
        "rice-dashboard",
        "rice-notification-center",
        "rice-notification-toasts",
        "rice-osd",
    }
    for _, ns in ipairs(glass_panels) do
        hl.layer_rule({
            name = "rice-glass-" .. ns,
            match = { namespace = "^" .. ns .. "$" },
            blur = true,
            ignore_alpha = 0.6,
        })
    end
end
