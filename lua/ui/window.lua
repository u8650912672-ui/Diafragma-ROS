local renderer = require("ui.renderer")
local theme = require("ui.theme")

local window = {}

function window.draw(x, y, width, height, title)
    renderer.rect(x, y, width, height, theme.get("surface"))
    renderer.outline(x, y, width, height, theme.get("border"))

    renderer.rect(x, y, width, 34, theme.get("surface_light"))
    renderer.text(x + 12, y + 11, title or "Window", theme.get("text"))

    renderer.rect(x + width - 25, y + 12, 8, 8, theme.get("red"))
end

function window.content(x, y, width, height)
    renderer.rect(x, y, width, height, theme.get("surface"))
end

return window
