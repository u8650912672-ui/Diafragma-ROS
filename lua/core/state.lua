local state = {
    running = true,
    active_app = "about",
    previous_app = nil,
    apps = {},
    windows = {},

    terminal = {
        input = "",
        output = {},
        history = {},
        history_index = 0
    },

    settings = {
        accent = "pink"
    },

    desktop = {
        mouse_x = 0,
        mouse_y = 0,
        focused = true
    }
}

function state.register_app(id, app)
    state.apps[id] = app
end

function state.open_app(id)
    if not state.apps[id] then
        return false
    end

    state.previous_app = state.active_app
    state.active_app = id

    if state.apps[id].on_open then
        state.apps[id].on_open()
    end

    return true
end

function state.close_app(id)
    id = id or state.active_app

    local app = state.apps[id]

    if app and app.on_close then
        app.on_close()
    end

    if state.active_app == id then
        state.active_app = "about"
    end
end

function state.get_active_app()
    return state.apps[state.active_app]
end

return state
