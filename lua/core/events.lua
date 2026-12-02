local events = {
    listeners = {}
}

function events.on(name, callback)
    if not events.listeners[name] then
        events.listeners[name] = {}
    end

    table.insert(events.listeners[name], callback)
end

function events.emit(name, ...)
    local listeners = events.listeners[name]

    if not listeners then
        return
    end

    for _, callback in ipairs(listeners) do
        callback(...)
    end
end

function events.clear(name)
    events.listeners[name] = nil
end

function events.poll()
    if not dia or not dia.input then
        return
    end

    local key = dia.input.poll_key()

    if key then
        events.emit("key", key)
    end
end

return events
