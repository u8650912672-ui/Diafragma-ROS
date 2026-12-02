//app list on the left :3
use crate::de::{config, render, theme, widgets};
use crate::de::config::AppId;

pub fn draw(active: AppId) {
    if !config::SHOW_SIDEBAR { return; }
    let (_w, h) = render::size();
    let x = 16;
    let y = 62;
    let width = 190;

    widgets::card(x, y, width, h.saturating_sub(82), Some("Applications"));

    let mut app_y = y + 42;
    let mut i = 0;
    while i < config::APPS.len() {
        let app = &config::APPS[i];
        widgets::button(x + 10, app_y, width - 20, 34, app.icon, app.name, app.id == active);
        app_y += 42;
        i += 1;
    }
    widgets::separator(x + 12, app_y + 4, width - 24);
    render::text(x + 14, app_y + 22, "Diafragma ROS", config::MUTED);
    render::text(x + 14, app_y + 42, "Have a nice day <3", theme::accent());
}