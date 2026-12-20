-- Comandos padrão do rice. Mude aqui e todos os módulos acompanham.
local home = "__HOME__"

return {
    terminal = "kitty",
    fileManager = "dolphin",
    -- Launcher padrão: wofi (SUPER + R / SUPER + D). Para voltar ao launcher
    -- interno do Quickshell, use home .. "/.local/bin/rice/launcher" e defina
    -- launcherUseWofi = false em ~/.config/quickshell/rice/Config.js.
    launcher = "wofi --show drun",
    clipboard = home .. "/.local/bin/rice/clipboard",
    powermenu = home .. "/.local/bin/rice/powermenu",
    notifications = home .. "/.local/bin/rice/notifications",
    theme = home .. "/.local/bin/rice/theme",
    screenshot = home .. "/.local/bin/rice/screenshot",
    settings = home .. "/.local/bin/rice-settings",
    wallpapers = home .. "/.local/bin/rice-wallpaper",
}
