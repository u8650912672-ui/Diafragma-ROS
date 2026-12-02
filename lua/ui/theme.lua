local config = require("config")
local state = require("core.state")

local theme = {}

theme.colors = config.theme

function theme.get(name)
    return theme.colors[name] or theme.colors.text
end

function theme.set_accent(name)
    local accents = {
        pink = 0xE8A9C8,
        lavender = 0xBDA9E8,
        teal = 0xA5D6CE
    }

    if accents[name] then
        theme.colors.accent = accents[name]
        state.settings.accent = name
    end
end

function theme.accent()
    return theme.colors.accent or theme.colors.pink
end

return theme
