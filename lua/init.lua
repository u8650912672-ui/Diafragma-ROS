local config = require("config")
local state = require("core.state")
local events = require("core.events")

local renderer = require("ui.renderer")
local panel = require("ui.panel")
local sidebar = require("ui.sidebar")

local terminal = require("apps.terminal")
local files = require("apps.files")
local settings = require("apps.settings")
local about = require("apps.about")

state.register_app("terminal", terminal)
state.register_app("files", files)
state.register_app("settings", settings)
state.register_app("about", about)

local function draw_desktop()
    renderer.clear(config.theme.background)

    panel.draw()
    sidebar.draw()

    local app = state.get_active_app()

    if app and app.draw then
        app.draw()
    end

    renderer.present()
end

local function handle_key(key)
    if key == "ESCAPE" then
        state.open_app("about")
        return
    end

    if key == "F1" then
        state.open_app("terminal")
        return
    end

    if key == "F2" then
        state.open_app("files")
        return
    end

    if key == "F3" then
        state.open_app("settings")
        return
    end

    if key == "F4" then
        state.open_app("about")
        return
    end

    if state.active_app == "terminal" then
        terminal.on_key(key)
    end
end

events.on("key", handle_key)

state.open_app("about")

while state.running do
    events.poll()
    draw_desktop()

    if dia and dia.system and dia.system.wait_event then
        dia.system.wait_event()
    end
end
