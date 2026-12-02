local utils = {}

function utils.clamp(value, minimum, maximum)
    return math.max(minimum, math.min(maximum, value))
end

function utils.trim(value)
    return tostring(value):match("^%s*(.-)%s*$")
end

function utils.split_first(value)
    local command, argument = tostring(value):match("^(%S+)%s*(.-)$")
    return command or "", argument or ""
end

function utils.starts_with(value, prefix)
    return value:sub(1, #prefix) == prefix
end

function utils.lines(value)
    local result = {}

    for line in (tostring(value) .. "\n"):gmatch("(.-)\n") do
        result[#result + 1] = line
    end

    return result
end

function utils.center(value, width)
    value = tostring(value)
    local padding = math.max(0, math.floor((width - #value) / 2))
    return string.rep(" ", padding) .. value
end

function utils.copy_table(source)
    local result = {}

    for key, value in pairs(source) do
        if type(value) == "table" then
            result[key] = utils.copy_table(value)
        else
            result[key] = value
        end
    end

    return result
end

return utils
