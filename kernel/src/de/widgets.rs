//cards and buttons from ui/widgets.lua :)
use crate::de::{config, render, theme};

pub fn label(x: u64, y: u64, s: &str, c: u32) { render::text(x, y, s, c); }

pub fn card(x: u64, y: u64, w: u64, h: u64, title: Option<&str>) {
    render::rect(x, y, w, h, config::SURFACE);
    render::outline(x, y, w, h, config::BORDER);
    if let Some(t) = title { render::text(x + 12, y + 10, t, config::TEXT); }
}

pub fn button(x: u64, y: u64, w: u64, h: u64, icon: &str, label: &str, selected: bool) {
    let color = if selected { theme::accent() } else { config::SURFACE_LIGHT };
    render::rect(x, y, w, h, color);
    render::outline(x, y, w, h, config::BORDER);
    render::text(x + 10, y + 8, icon, config::TEXT);
    render::text(x + 34, y + 8, label, config::TEXT);
}

pub fn button_disabled(x: u64, y: u64, w: u64, h: u64, label: &str) {
    render::rect(x, y, w, h, config::SURFACE_DARK);
    render::outline(x, y, w, h, config::BORDER);
    render::text(x + 10, y + 8, label, config::MUTED);
}

pub fn separator(x: u64, y: u64, w: u64) { render::line(x, y, w, config::BORDER); }