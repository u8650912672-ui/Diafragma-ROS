//installer step list on the left :3
use crate::de::config::{self, STEP_COUNT, STEPS};
use crate::de::{render, theme, widgets};

pub fn draw_steps(active: usize) {
    if !config::SHOW_SIDEBAR { return; }
    let (_w, h) = render::size();
    let x = 16;
    let y = 62;
    let width = 190;

    widgets::card(x, y, width, h.saturating_sub(82), Some("Install"));

    let mut app_y = y + 42;
    let mut i = 0;
    while i < STEP_COUNT {
        let (name, icon) = STEPS[i];
        widgets::button(x + 10, app_y, width - 20, 34, icon, name, i == active);
        app_y += 42;
        i += 1;
    }
    widgets::separator(x + 12, app_y + 4, width - 24);
    render::text(x + 14, app_y + 22, "F1 shell  F2 install", config::MUTED);
    render::text(x + 14, app_y + 42, "Have a nice day <3", theme::accent());
}

pub fn draw_shell() {
    if !config::SHOW_SIDEBAR { return; }
    let (_w, h) = render::size();
    let x = 16;
    let y = 62;
    let width = 190;

    widgets::card(x, y, width, h.saturating_sub(82), Some("Shell"));

    let mut app_y = y + 42;
    widgets::button(x + 10, app_y, width - 20, 34, ">_", "Terminal", true);
    app_y += 42;
    widgets::separator(x + 12, app_y + 4, width - 24);
    render::text(x + 14, app_y + 22, "F2 installer  Esc", config::MUTED);
    render::text(x + 14, app_y + 42, "Have a nice day <3", theme::accent());
}