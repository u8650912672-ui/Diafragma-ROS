//safe wrappers so DE code never gets to touch the FB unsafe directly :3
use crate::gfx;

pub fn size() -> (u64, u64) { (gfx::width(), gfx::height()) }
pub fn clear(c: u32) { gfx::clear(c); }
pub fn rect(x: u64, y: u64, w: u64, h: u64, c: u32) { gfx::fill_rect(x, y, w, h, c); }
pub fn outline(x: u64, y: u64, w: u64, h: u64, c: u32) { gfx::stroke_rect(x, y, w, h, c); }
pub fn text(x: u64, y: u64, s: &str, c: u32) { gfx::text_at(x, y, s, c); }
pub fn line(x: u64, y: u64, w: u64, c: u32) { gfx::fill_rect(x, y, w, 1, c); }
pub fn present() { gfx::present(); }