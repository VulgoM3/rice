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
