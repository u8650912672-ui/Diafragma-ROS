local renderer = require("ui.renderer")
local widgets = require("ui.widgets")
local theme = require("ui.theme")
local state = require("core.state")

local settings = {}

function settings.draw()
    local width, height = renderer.size()

    local x = 230
    local y = 62
    local w = width - 250
    local h = height - 82

    widgets.card(x, y, w, h, "Settings")

    renderer.text(x + 16, y + 48, "Appearance", theme.get("muted"))
    renderer.text(x + 16, y + 82, "Accent color", theme.get("text"))

    widgets.button(x + 16, y + 112, 120, 34, "Pink", state.settings.accent == "pink")
    widgets.button(x + 148, y + 112, 120, 34, "Lavender", state.settings.accent == "lavender")
    widgets.button(x + 280, y + 112, 120, 34, "Teal", state.settings.accent == "teal")

    renderer.text(x + 16, y + 184, "Current accent: " .. state.settings.accent, theme.get("muted"))
    renderer.text(x + 16, y + 220, "Settings interaction requires mouse input support.", theme.get("muted"))
end

return settings
