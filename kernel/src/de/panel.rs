//a top bar is good to have
use crate::de::{config, render, theme};

pub fn draw() {
    if !config::SHOW_PANEL { return; }
    let (w, _h) = render::size();
    render::rect(0, 0, w, 38, config::SURFACE_DARK);
    render::line(0, 37, w, config::BORDER);
    render::text(16, 12, "diafragma os", theme::accent());
    render::text(110, 12, "desktop", config::MUTED);
    render::text(190, 12, "F1-4 apps  F5 focus  F6 float  F7-10 WS", config::MUTED);
    render::text(w.saturating_sub(100), 12, "<3 :3", config::MUTED);
}

pub fn draw_workspace_indicator(active: u8) {
    let labels = ["1", "2", "3", "4"];
    let mut i = 0;
    while i < labels.len() {
        let x = 550 + i as u64 * 24;
        let color = if active == i as u8 + 1 { theme::accent() } else { config::SURFACE_LIGHT };
        render::rect(x, 8, 18, 22, color);
        render::text(x + 6, 12, labels[i], config::TEXT);
        i += 1;
    }
}