//straigth port of config.lua but consts so no heap and no lua btw thanks pulse :3
#![allow(dead_code)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum AppId { Terminal, Files, Settings, About }

#[derive(Copy, Clone)]
pub struct AppDef {
    pub id: AppId,
    pub name: &'static str,
    pub desc: &'static str,
    pub icon: &'static str,
}

pub const NAME: &str = "Diafragma Desktop";
pub const VERISON: &str = "0.1.0";
pub const CODENAME: &str = "soft static";
pub const USERNAME: &str = "guest";

pub const WIDTH: u64 = 800;
pub const HEIGHT: u64 = 600;

pub const BACKGROUND: u32 = 0x14131B;
pub const SURFACE: u32 = 0x1D1B27;
pub const SURFACE_LIGHT: u32 = 0x262333;
pub const SURFACE_DARK: u32 = 0x111018;
pub const BORDER: u32 = 0x393448;
pub const TEXT: u32 = 0xF1EAF5;
pub const MUTED: u32 = 0xA49AAF;
pub const PINK: u32 = 0xE8A9C8;
pub const PINK_DARK: u32 = 0x493044;
pub const LAVENDER: u32 = 0xBDA9E8;
pub const TEAL: u32 = 0xA5D6CE;
pub const RED: u32 = 0xE49AAB;
pub const YELLOW: u32 = 0xE8D5A6;

pub const SHOW_SIDEBAR: bool = true;
pub const SHOW_PANEL: bool = true;
pub const CLOCK: bool = true;

pub static APPS: [AppDef; 4] = [
    AppDef { id: AppId::Terminal, name: "Terminal", desc: "A little command line", icon: ">_" },
    AppDef { id: AppId::Files, name: "Files", desc: "Browse system files", icon: "[]" },
    AppDef { id: AppId::Settings, name: "Settings", desc: "Customize your desktop", icon: "*" },
    AppDef { id: AppId::About, name: "About", desc: "System information", icon: "i" },
];

pub fn app(id: AppId) -> &'static AppDef {
    let mut i = 0;
    while i < APPS.len() {
        if APPS[i].id == id { return &APPS[i]; }
        i += 1;
    }
    &APPS[3]
}