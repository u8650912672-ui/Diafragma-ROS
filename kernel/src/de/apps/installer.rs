//a cute lil installer not fully done yet
use crate::de::config::{self, STEP_COUNT};
use crate::de::state::State;
use crate::de::{render, theme, widgets, window};
use crate::ps2::Key;

pub const INSTALL_ENABLE: bool = false; //when installing is able ill flip it :D

fn progress(x: u64, y: u64, step: usize) {
    let mut buf = [0u8; 64];
    let mut n = 0;
    let mut i = 0;
    while i < STEP_COUNT {
        let seg: &[u8] = if i == step { b"[*] " } else { b"[ ] " };
        let mut k = 0;
        while k < seg.len() { if n < buf.len() { buf[n] = seg[k]; n += 1; } k += 1; }
        i += 1;
    }
    render::text(x, y, core::str::from_utf8(&buf[..n]).unwrap_or(""), theme::accent());
}

pub fn draw(x: u64, y: u64, w: u64, h: u64, s: &State) {
    window::draw(x, y, w, h, "Installer :3");
    let cx = x + 24;
    let mut cy = y + 54;
    progress(cx, cy, s.step);
    cy += 36;
    match s.step {
        0 => welcome(cx, cy),
        1 => disk(cx, cy, w),
        2 => user(cx, cy,),
        _ => confirm(cx, cy, w, s),
    }
    render::text(x + 24, y + h.saturating_sub(30), "Enter: Next    Backspace: back   ESC: shell", config::MUTED);
}

pub fn on_key(s: &mut State, key: Key) -> bool {
    match key {
        Key::Enter => {
            if s.step + 1 < STEP_COUNT { s.step += 1; }
            else { s.install_tried = true; } //thats litrally the hwol fucking installer Xd
            true
        }
        Key::Backspace => {
            if s.step > 0 { s.step -= 1; s.install_tried = false; true } else { false }
        }
        _ => false,
    }
}

fn welcome(cx: u64, cy: u64) {
    render::text(cx, cy, "Diafragma", theme::accent());
    render::text(cx, cy + 28, "A little space of your own~", config::TEXT);
    render::text(cx, cy + 70, "This is not done you cannot install yet", config::MUTED);
    render::text(cx, cy + 94, "Nothing here writes to your disk yet you cannot brick your pc yet <3", config::MUTED);
    render::text(cx, cy + 140, config::NAME, config::TEXT);
    render::text(cx, cy + 164, "Version:", config::TEXT);
    render::text(cx + 80, cy + 164, config::VERISON, config::TEXT);
    render::text(cx, cy + 188, "sillyname:", config::TEXT);
    render::text(cx + 80, cy + 188, config::CODENAME, config::TEXT);
}

fn disk(cx: u64, cy: u64, w: u64) {
    render::text(cx, cy, "Where do you want diafragama to live :3?", config::TEXT);
    widgets::card(cx, cy + 36, w.saturating_sub(48), 150, Some("Disks"));
    render::text(cx + 16, cy + 78, "No disk has been detected?", config::MUTED);
    render::text(cx + 16, cy + 102, "This machine is ramfs only for now", config::MUTED);
    render::text(cx + 16, cy + 126, "Storage comes later its just a vibe rn ;3", config::MUTED);
}

fn user(cx: u64, cy: u64) {
    render::text(cx, cy, "Whos gonna use this machine :3?", config::TEXT);
    widgets::card(cx, cy + 36, 360, 150, Some("Account"));
    render::text(cx + 16, cy + 78, "User:", config::MUTED);
    render::text(cx + 120, cy + 78, config::USERNAME, config::TEXT);
    render::text(cx + 16, cy + 106, "Hostname:", config::MUTED);
    render::text(cx + 120, cy + 106, "diafragma", config::TEXT);
    render::text(cx + 16, cy + 134, "Password:", config::MUTED);
    render::text(cx + 120, cy + 134, "****", config::TEXT);
    render::text(cx, cy + 206, "Editing these comes later :3", config::MUTED);
}

fn confirm(cx: u64, cy: u64, w: u64, s: &State) {
    render::text(cx, cy, "Ready when its ready :3", config::TEXT);
    widgets::card(cx, cy + 36, w.saturating_sub(48), 140, Some("Sumarry"));
    render::text(cx + 16, cy + 78, "Install to:    (No disk yet)", config::TEXT);
    render::text(cx + 16, cy + 106, "User:          Guest", config::TEXT);
    render::text(cx + 16, cy + 134, "Files touched: none yet", config::MUTED);
    if INSTALL_ENABLE {
        widgets::button(cx, cy + 196, 180, 34, ">", "Install", true);
    } else {
        widgets::button_disabled(cx, cy + 196, 180, 34, "Nuh uh no install YET");
    }
    if s.install_tried {
        render::text(cx, cy + 246, "NO I WONT NUKE YOUR SYSTEM YET", theme::accent());
    } else { 
        render::text(cx, cy + 246, "Install is disabled for now,", config::MUTED);
    }
}
