-- Tema visual: cores + constantes de layout + perfil de performance.
local colors = require("config.colors")

local T = {
    colors = colors,

    -- Perfil de performance:
    --   "max"       -> prioriza FPS/latência (sem blur, sem sombra)
    --   "balanced"  -> blur leve + sombras (padrão)
    --   "eye-candy" -> blur mais forte + sombras maiores
    perf = "eye_candy",

    gaps_in = 5,
    gaps_out = 12,
    border_size = 2,
    rounding = 10,
    rounding_power = 2,
}

local profiles = {
    max = {
        blur = false,
        shadow = false,
        blur_size = 3,
        blur_passes = 1,
        shadow_range = 4,
    },
    balanced = {
        blur = true,
        shadow = true,
        blur_size = 4,
        blur_passes = 1,
        shadow_range = 8,
    },
    eye_candy = {
        blur = true,
        shadow = true,
        blur_size = 5,
        blur_passes = 2,
        shadow_range = 12,
    },
}

T.fx = profiles[T.perf] or profiles.balanced

-- #rrggbb + alpha ("aa") -> rgba(rrggbbaa), formato aceito pelo Hyprland
function T.rgba(hex, alpha)
    local h = tostring(hex):gsub("#", "")
    return "rgba(" .. h .. (alpha or "ff") .. ")"
end

T.border_active = { colors = { colors.primary, colors.tertiary }, angle = 45 }
T.border_inactive = T.rgba(colors.outline_variant, "aa")
T.shadow_color = T.rgba(colors.surface_container_lowest or colors.surface, "ee")

return T
