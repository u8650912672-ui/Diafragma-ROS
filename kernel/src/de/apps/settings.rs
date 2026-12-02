use crate::de::{config, render, theme, widgets};
use crate::de::state::State;
use crate::ps2::Key;

pub fn accent_name(a: u8) -> &'static str {
    if a == 1 { "lavender" } else if a == 2 { "teal" } else { "pink" }
}

pub fn draw(x: u64, y: u64, w: u64, h: u64, accent: u8) {
    widgets::card(x, y, w, h, Some("Settings"));

    render::text(x + 16, y + 48, "Appearance", config::MUTED);
    render::text(x + 16, y + 82, "Accent color", config::TEXT);

    widgets::button(x + 16, y + 112, 120, 34, "", "Pink", accent == 0);
    widgets::button(x + 148, y + 112, 120, 34, "", "Lavender", accent == 1);
    widgets::button(x + 280, y + 112, 120, 34, "", "Teal", accent == 2);

    render::text(x + 16, y + 184, "Current accent:", config::MUTED);
    render::text(x + 16 + 128, y + 184, accent_name(accent), config::TEXT);
    render::text(x + 16, y + 220, "press 1 / 2 / 3 to change it :3", config::MUTED);
}

pub fn on_key(s: &mut State, key: Key) -> bool {
    match key {
        Key::Char(b'1') => { s.accent = 0; theme::set_accent(config::PINK); true }
        Key::Char(b'2') => { s.accent = 1; theme::set_accent(config::LAVENDER); true }
        Key::Char(b'3') => { s.accent = 2; theme::set_accent(config::TEAL); true }
        _ => false,
    }
}