-- Variáveis de ambiente da sessão.
hl.env("XCURSOR_SIZE", "24")
hl.env("HYPRCURSOR_SIZE", "24")
hl.env("XCURSOR_THEME", "Vimix-cursors")
hl.env("HYPRCURSOR_THEME", "Vimix-cursors")

hl.env("GDK_BACKEND", "wayland,x11,*")
hl.env("QT_QPA_PLATFORM", "wayland;xcb")
hl.env("QT_QPA_PLATFORMTHEME", "qt6ct")
hl.env("SDL_VIDEODRIVER", "wayland,x11")
hl.env("ELECTRON_OZONE_PLATFORM_HINT", "auto")

-- RX 580 (RADV/radeonsi): decode de vídeo por hardware via VA-API
hl.env("LIBVA_DRIVER_NAME", "radeonsi")
