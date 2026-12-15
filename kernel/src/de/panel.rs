//a top bar is good to have
use crate::de::{config, render, theme};

pub fn draw() {
    if !config::SHOW_PANEL { return; }
    let (w, _h) = render::size();
    render::rect(0, 0, w, 38, config::SURFACE_DARK);
    render::line(0, 37, w, config::BORDER);
    render::text(16, 12, "diafragma os", theme::accent());
    render::text(110, 12, "installer", config::MUTED);
    render::text(w.saturating_sub(100), 12, "<3 :3", config::MUTED);
}