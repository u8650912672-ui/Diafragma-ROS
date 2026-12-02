local renderer = require("ui.renderer")
local theme = require("ui.theme")
local widgets = require("ui.widgets")
local config = require("config")

local about = {}

function about.draw()
    local width, height = renderer.size()

    local x = 230
    local y = 62
    local w = width - 250
    local h = height - 82

    widgets.card(x, y, w, h, "Welcome")

    renderer.text(x + 24, y + 58, "diafragma", theme.accent())
    renderer.text(x + 24, y + 86, "A little space of your own.", theme.get("text"))

    renderer.text(x + 24, y + 138, "System", theme.get("muted"))
    renderer.text(x + 24, y + 164, config.name)
    renderer.text(x + 24, y + 188, "Version: " .. config.version)
    renderer.text(x + 24, y + 212, "Codename: " .. config.codename)
    renderer.text(x + 24, y + 236, "User: " .. config.username)

    renderer.text(x + 24, y + 292, "Made with care. Take a breath. <3", theme.accent())
end

return about
