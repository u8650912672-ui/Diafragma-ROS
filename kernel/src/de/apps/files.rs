//port of files.lua made to read via real ramfs :D
use crate::de::{config, render, theme, window};

pub fn draw(x: u64, y: u64, w: u64, h: u64) {
    window::draw(x, y, w, h, "Files");
    render::text(x + 16, y + 48, "System files", config::MUTED);

    let mut kb = [0u8; 512];
    let n = crate::ramfs::list(&mut kb) as usize;
    let text = core::str::from_utf8(&kb[..n]).unwrap_or("");

    let mut cy = y + 82;
    let mut count = 0;
    for name in text.split('\n') {
        if name.is_empty() { continue; } //list puts a newline after each thing
        render::rect(x + 12, cy.saturating_sub(4), w.saturating_sub(24), 28, config::SURFACE_LIGHT);
        render::text(x + 22, cy + 4, "[]", theme::accent());
        render::text(x + 22 + 24, cy + 4, name, config::TEXT);
        cy += 36;
        count += 1;
        if cy > y + h - 20 { break; }
    }

    if count == 0 { render::text(x + 16, y + 82, "fam there ain shit here", config::MUTED); }
}