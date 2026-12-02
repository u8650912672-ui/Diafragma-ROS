local theme = require("ui.theme")

local renderer = {}

function renderer.size()
    if dia and dia.graphics and dia.graphics.size then
        return dia.graphics.size()
    end

    return 800, 600
end

function renderer.clear(color)
    dia.graphics.clear(color or theme.get("background"))
end

function renderer.rect(x, y, width, height, color)
    dia.graphics.fill_rect(x, y, width, height, color)
end

function renderer.outline(x, y, width, height, color)
    dia.graphics.stroke_rect(x, y, width, height, color)
end

function renderer.text(x, y, value, color)
    dia.graphics.text(x, y, tostring(value), color or theme.get("text"))
end

function renderer.line(x, y, width, color)
    renderer.rect(x, y, width, 1, color or theme.get("border"))
end

function renderer.present()
    dia.graphics.present()
end

return renderer
