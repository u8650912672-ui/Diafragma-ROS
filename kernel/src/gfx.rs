//colored drawing for the de, fb.rs stays the console so nothing there breaks :3
use crate::font;
use crate::limine;

static mut FB: *mut u8 = core::ptr::null_mut();
static mut W: u64 = 0;
static mut H: u64 = 0;
static mut PITCH: u64 = 0;
static mut BPPB: u64 = 0;
static mut ON: bool = false;
static mut RMS: u8 = 0; static mut RSH: u8 = 0;
static mut GMS: u8 = 0; static mut GSH: u8 = 0;
static mut BMS: u8 = 0; static mut BSH: u8 = 0;

pub fn on() -> bool { unsafe { ON } }
pub fn width() -> u64 { unsafe { W } }
pub fn height() -> u64 { unsafe { H } }

pub fn init() -> bool {
    unsafe {
        let f = match limine::fb() { Some(f) => f, None => return false };
        if f.w < 8 || f.h < 8 || f.pitch == 0 || f.bpp < 8 { return false; }
        FB = f.addr; W = f.w; H = f.h; PITCH = f.pitch; BPPB = (f.bpp / 8) as u64;
        RMS = f.rms; RSH = f.rsh;
        GMS = f.gms; GSH = f.gsh;
        BMS = f.bms; BSH = f.bsh;
        if FB.is_null() || BPPB == 0 { ON = false; return false; }
        ON = true;
        true
    }
}

fn chan(v: u32, size: u8, shift: u8) -> u32 {
    if size == 0 { return 0; }
    let m: u32 = (1u32 << size) - 1;
    let s: u32 = if size >= 8 { v } else { (v * m + 127) / 255 };
    (s & m) << shift
}

fn pack(c: u32) -> u32 {
    unsafe { chan((c >> 16) & 0xFF, RMS, RSH) | chan((c >> 8) & 0xFF, GMS, GSH) | chan(c & 0xFF, BMS, BSH) }
}

#[inline(always)]
unsafe fn write_px(p: *mut u8, v: u32) {
    if BPPB == 4 {
        core::ptr::write_unaligned(p as *mut u32, v); //SPEED UNLOCKED
    } else {
        let mut i = 0;
        while i < BPPB { *p.add(i as usize) = (v >> (i * 8)) as u8; i += 1; }
    }
}

pub fn clear(c: u32) { fill_rect(0, 0, width(), height(), c); }

pub fn fill_rect(x: u64, y: u64, w: u64, h: u64, c: u32) {
    if w == 0 || h == 0 || !on() { return; }
    let v = pack(c);
    let x2 = x.saturating_add(w).min(width());
    let y2 = y.saturating_add(h).min(height());
    if x >= x2 || y >= y2 { return; }
    unsafe {
        let mut yy = y;
        while yy < y2 {
            let mut p = FB.add((yy * PITCH + x * BPPB) as usize);
            let mut xx = x;
            if BPPB == 4 {
                while xx < x2 { core::ptr::write_unaligned(p as *mut u32, v); p = p.add(4); xx += 1; }
            } else {
                while xx < x2 { write_px(p, v); p = p.add(BPPB as usize); xx += 1; }
            }
            yy += 1;
        }
    }
}

pub fn stroke_rect(x: u64, y: u64, w: u64, h: u64, c: u32) {
    if w == 0 || h == 0 { return; }
    fill_rect(x, y, w, 1, c);
    fill_rect(x, y.saturating_add(h.saturating_sub(1)), w, 1, c);
    fill_rect(x, y, 1, h, c);
    fill_rect(x.saturating_add(w.saturating_sub(1)), y, 1, h, c);
}

fn glyph(c: u8, x: u64, y: u64, col: u32) {
    let ch = if c < 0x80 { c } else { b'?' };
    let g = font::glyph(ch);
    unsafe {
        if !ON { return; }
        let mut r = 0;
        while r < 16 {
            let yy = y + r as u64;
            if yy < H {
                let bits = g[r];
                if bits != 0 {
                    let mut xx = 0;
                    while xx < 8 {
                        if (bits >> (7 - xx)) & 1 == 1 {
                            let px = x + xx as u64;
                            if px < W {
                                let p = FB.add((yy * PITCH + px * BPPB) as usize);
                                write_px(p, col);
                            }
                        }
                        xx += 1;
                    }
                }
            }
            r += 1;
        }
    }
}

pub fn text_at(x: u64, y: u64, s: &str, c: u32) {
    if !on() { return; }
    let col = pack(c);
    let mut cx = x;
    for b in s.bytes() {
        glyph(b, cx, y, col);
        cx = cx.saturating_add(8);
        if cx >= width() { break; }
    }
}
pub fn present() {} //gop already points at ram so nothing to flip :3