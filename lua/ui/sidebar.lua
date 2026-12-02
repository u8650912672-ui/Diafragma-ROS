local renderer = require("ui.renderer")
local widgets = require("ui.widgets")
local theme = require("ui.theme")
local config = require("config")
local state = require("core.state")

local sidebar = {}

function sidebar.draw()
    if not config.desktop.show_sidebar then
        return
    end

    local _, height = renderer.size()

    local x = 16
    local y = 62
    local width = 190

    widgets.card(x, y, width, height - 82, "Applications")

    local app_y = y + 42

    for _, app in ipairs(config.apps) do
        local selected = state.active_app == app.id

        widgets.button(x + 10, app_y, width - 20, 34, app.icon .. "  " .. app.name, selected)

        app_y = app_y + 42
    end

    widgets.separator(x + 12, app_y + 4, width - 24)

    renderer.text(x + 14, app_y + 22, "Diafragma ROS", theme.get("muted"))
    renderer.text(x + 14, app_y + 42, "Have a nice day <3", theme.accent())
end

return sidebar
