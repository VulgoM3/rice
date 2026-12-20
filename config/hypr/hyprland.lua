-- Hyprland 0.57 — entrypoint mínimo.
-- Tudo vive em ~/.config/hypr/config/*.lua
-- O require() do Hyprland resolve relativo ao diretório de config:
--   require("config.theme")  ->  ~/.config/hypr/config/theme.lua

require("config.theme")      -- cores (geradas) + perfil de performance
require("config.programs")   -- comandos padrão (terminal, launcher, scripts)
require("config.monitors")
require("config.env")        -- variáveis de ambiente
require("config.general")    -- visual, animações, input, render
require("config.binds")      -- atalhos
require("config.rules")      -- regras de janela
require("config.autostart")  -- programas ao iniciar
-- require("config.permissions") -- só necessário com ecossystem.enforce_permissions
