local renderer = require("ui.renderer")
local theme = require("ui.theme")
local config = require("config")

local panel = {}

function panel.draw()
    if not config.desktop.show_panel then
        return
    end

    local width = renderer.size()

    renderer.rect(0, 0, width, 38, theme.get("surface_dark"))
    renderer.line(0, 37, width, theme.get("border"))

    renderer.text(16, 12, "diafragma", theme.accent())
    renderer.text(110, 12, "desktop", theme.get("muted"))
    renderer.text(width - 100, 12, "â™¡  :3", theme.get("muted"))
end

return panel
