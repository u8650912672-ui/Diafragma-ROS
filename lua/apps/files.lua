local renderer = require("ui.renderer")
local theme = require("ui.theme")
local window = require("ui.window")

local files = {}

function files.draw()
    local width, height = renderer.size()

    local x = 230
    local y = 62
    local w = width - 250
    local h = height - 82

    window.draw(x, y, w, h, "Files")

    renderer.text(x + 16, y + 48, "System files", theme.get("muted"))

    if not dia or not dia.fs or not dia.fs.list then
        renderer.text(x + 16, y + 82, "Filesystem API unavailable.", theme.get("red"))
        return
    end

    local entries = dia.fs.list() or {}
    local current_y = y + 82

    if #entries == 0 then
        renderer.text(x + 16, current_y, "This directory is empty.", theme.get("muted"))
        return
    end

    for _, entry in ipairs(entries) do
        renderer.rect(x + 12, current_y - 4, w - 24, 28, theme.get("surface_light"))
        renderer.text(x + 22, current_y + 4, "[]  " .. tostring(entry))
        current_y = current_y + 36

        if current_y > y + h - 20 then
            break
        end
    end
end

return files
