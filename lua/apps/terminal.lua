local renderer = require("ui.renderer")
local theme = require("ui.theme")
local window = require("ui.window")
local state = require("core.state")
local utils = require("core.utils")

local terminal = {}

local function print_line(value)
    table.insert(state.terminal.output, tostring(value))

    while #state.terminal.output > 18 do
        table.remove(state.terminal.output, 1)
    end
end

local function command_help()
    print_line("Available commands:")
    print_line("help       - Show this help")
    print_line("about      - System information")
    print_line("clear      - Clear terminal")
    print_line("ls         - List files")
    print_line("cat FILE   - Read a file")
    print_line("echo TEXT  - Print text")
    print_line("patpat     - A little happiness")
    print_line("exit       - Return to desktop")
end

local function execute(input)
    input = utils.trim(input)

    if input == "" then
        return
    end

    table.insert(state.terminal.history, input)
    state.terminal.history_index = #state.terminal.history

    print_line("guest@diafragma:~$ " .. input)

    local command, argument = utils.split_first(input)

    if command == "help" then
        command_help()

    elseif command == "about" then
        print_line("Diafragma ROS")
        print_line("A tiny independent operating system.")

    elseif command == "clear" then
        state.terminal.output = {}

    elseif command == "ls" then
        if dia and dia.fs and dia.fs.list then
            local files = dia.fs.list()

            for _, file in ipairs(files or {}) do
                print_line(file)
            end
        else
            print_line("Filesystem API unavailable.")
        end

    elseif command == "cat" then
        if argument == "" then
            print_line("Usage: cat FILE")
        elseif dia and dia.fs and dia.fs.read then
            local content = dia.fs.read(argument)

            if content then
                for _, line in ipairs(utils.lines(content)) do
                    print_line(line)
                end
            else
                print_line("File not found: " .. argument)
            end
        else
            print_line("Filesystem API unavailable.")
        end

    elseif command == "echo" then
        print_line(argument)

    elseif command == "patpat" then
        print_line("(ã¥ï½¡â€¢á´—â€¢ï½¡)ã¥")
        print_line("you are doing great <3")

    elseif command == "exit" then
        state.open_app("about")

    else
        print_line("Unknown command: " .. command)
        print_line("Try 'help'.")
    end
end

function terminal.on_key(key)
    local input = state.terminal.input

    if key == "ENTER" then
        execute(input)
        state.terminal.input = ""

    elseif key == "BACKSPACE" then
        state.terminal.input = input:sub(1, -2)

    elseif key == "SPACE" then
        state.terminal.input = input .. " "

    elseif type(key) == "string" and #key == 1 then
        state.terminal.input = input .. key:lower()
    end
end

function terminal.draw()
    local width, height = renderer.size()

    local x = 230
    local y = 62
    local w = width - 250
    local h = height - 82

    window.draw(x, y, w, h, "Terminal")

    local output_y = y + 48

    for _, line in ipairs(state.terminal.output) do
        renderer.text(x + 14, output_y, line, theme.get("text"))
        output_y = output_y + 20
    end

    renderer.text(x + 14, y + h - 32, "guest@diafragma:~$ " .. state.terminal.input .. "_", theme.accent())
end

function terminal.on_open()
    if #state.terminal.output == 0 then
        print_line("Diafragma Terminal [0.1.0]")
        print_line("Type 'help' for commands.")
        print_line("")
    end
end

return terminal
