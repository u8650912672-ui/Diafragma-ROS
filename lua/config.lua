local config = {}

config.name = "Diafragma Desktop"
config.version = "0.1.0"
config.codename = "soft static"
config.username = "guest"

config.display = {
    width = 800,
    height = 600,
    scale = 1
}

config.theme = {
    background = 0x14131B,
    surface = 0x1D1B27,
    surface_light = 0x262333,
    surface_dark = 0x111018,
    border = 0x393448,
    text = 0xF1EAF5,
    muted = 0xA49AAF,
    pink = 0xE8A9C8,
    pink_dark = 0x493044,
    lavender = 0xBDA9E8,
    teal = 0xA5D6CE,
    red = 0xE49AAB,
    yellow = 0xE8D5A6
}

config.desktop = {
    show_sidebar = true,
    show_panel = true,
    wallpaper = "default",
    clock = true
}

config.apps = {{
    id = "terminal",
    name = "Terminal",
    description = "A little command line",
    icon = ">_"
}, {
    id = "files",
    name = "Files",
    description = "Browse system files",
    icon = "[]"
}, {
    id = "settings",
    name = "Settings",
    description = "Customize your desktop",
    icon = "*"
}, {
    id = "about",
    name = "About",
    description = "System information",
    icon = "i"
}}

return config
