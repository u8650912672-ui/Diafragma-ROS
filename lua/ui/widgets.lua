local renderer = require("ui.renderer")
local theme = require("ui.theme")

local widgets = {}

function widgets.label(x, y, value, color)
    renderer.text(x, y, value, color)
end

function widgets.heading(x, y, value)
    renderer.text(x, y, value, theme.get("text"))
end

function widgets.card(x, y, width, height, title)
    renderer.rect(x, y, width, height, theme.get("surface"))
    renderer.outline(x, y, width, height, theme.get("border"))

    if title then
        renderer.text(x + 12, y + 10, title, theme.get("text"))
    end
end

function widgets.button(x, y, width, height, label, selected)
    local color = selected and theme.accent() or theme.get("surface_light")

    renderer.rect(x, y, width, height, color)
    renderer.outline(x, y, width, height, theme.get("border"))
    renderer.text(x + 10, y + 8, label, theme.get("text"))
end

function widgets.separator(x, y, width)
    renderer.line(x, y, width)
end

return widgets
