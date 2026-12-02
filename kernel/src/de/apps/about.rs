//port of apps/about.lua :3
use crate::de::{config, render, theme, widgets};

pub fn draw(x: u64, y: u64, w: u64, h: u64) {
    widgets::card(x, y, w, h, Some("Welcome"));

    render::text(x + 24, y + 58, "diafragma", theme::accent());
    render::text(x + 24, y + 86, "A little space of your own.", config::TEXT);

    render::text(x + 24, y + 138, "System", config::MUTED);
    render::text(x + 24, y + 164, config::NAME, config::TEXT);
    render::text(x + 24, y + 188, "Version:", config::TEXT);
    render::text(x + 24 + 80, y + 188, config::VERISON, config::TEXT);
    render::text(x + 24, y + 212, "Codename:", config::TEXT);
    render::text(x + 24 + 80, y + 212, config::CODENAME, config::TEXT);
    render::text(x + 24, y + 236, "User:", config::TEXT);
    render::text(x + 24 + 80, y + 236, config::USERNAME, config::TEXT);

    render::text(x + 24, y + 292, "Made with care. Take a breath. <3", theme::accent());
}