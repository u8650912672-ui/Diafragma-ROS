//window frame now cuz idk :3
use crate::de::{config, render};

pub fn draw(x: u64, y: u64, w: u64, h: u64, title: &str) {
    render::rect(x, y, w, h, config::SURFACE);
    render::outline(x, y, w, h, config::BORDER);
    render::rect(x, y, w, 34, config::SURFACE_LIGHT);
    render::text(x + 12, y + 11, title, config::TEXT);
    render::rect(x.saturating_add(w.saturating_sub(25)), y + 12, 8, 8, config::RED);
}