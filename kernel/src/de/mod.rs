#![deny(unsafe_code)] //de stays safe rust only, hardware lives in gfx/ps2 :3
//ported from init.lua
pub mod config;
pub mod theme;
pub mod render;
pub mod widgets;
pub mod panel;
pub mod sidebar;
pub mod window;
pub mod state;
pub mod util;
pub mod apps;

use crate::de::config::AppId;
use crate::de::state::State;
use crate::ps2::Key;

pub enum Redraw { None, Input, Window, Full }

#[derive(Copy, Clone)]
struct Rect { x: u64, y: u64, w: u64, h: u64 }

fn app_rect() -> Rect {
    let (w, h) = render::size();
    Rect { x: 230, y: 62, w: w.saturating_sub(250), h: h.saturating_sub(82) }
}

fn draw_app(state: &State, app: AppId, rect: Rect) {
    match app {
        AppId::About => apps::about::draw(rect.x, rect.y, rect.w, rect.h),
        AppId::Files => apps::files::draw(rect.x, rect.y, rect.w, rect.h),
        AppId::Settings => apps::settings::draw(rect.x, rect.y, rect.w, rect.h, state.accent),
        AppId::Terminal => apps::terminal::draw(rect.x, rect.y, rect.w, rect.h, state),
    }
    if state.active == app {
        render::outline(rect.x, rect.y, rect.w, rect.h, theme::accent());
    }
}

fn draw_windows(state: &State) {
    let mut windows = [AppId::About; 4];
    let count = state.windows_in_workspace(state.workspace, &mut windows);
    if count == 0 {
        let area = app_rect();
        render::text(area.x + 18, area.y + 24, "Empty workspace", config::TEXT);
        render::text(area.x + 18, area.y + 52, "Use F1-F4 to open an app.", config::MUTED);
        render::present();
        return;
    }

    let area = app_rect();
    let gap = 10;
    let master_w = if count > 1 { area.w.saturating_mul(3) / 5 } else { area.w };
    let stack_w = area.w.saturating_sub(master_w).saturating_sub(gap);
    let stack_h = if count > 2 {
        area.h.saturating_sub(gap * (count as u64 - 2)) / (count as u64 - 1)
    } else {
        area.h
    };

    let mut focused_pass = false;
    while focused_pass <= true {
        let mut i = 0;
        while i < count {
            let app = windows[i];
            if (app == state.active) != focused_pass {
                i += 1;
                continue;
            }
            let rect = if state.is_floating(app) {
                let w = (area.w / 2).max(240).min(area.w);
                let h = (area.h / 2).max(180).min(area.h);
                let max_x = area.w.saturating_sub(w);
                let max_y = area.h.saturating_sub(h);
                let offset = i as u64 * 20;
                Rect {
                    x: area.x + ((area.w - w) / 2 + offset).min(max_x),
                    y: area.y + ((area.h - h) / 2 + offset).min(max_y),
                    w,
                    h,
                }
            } else if i == 0 || count == 1 {
                Rect { x: area.x, y: area.y, w: master_w, h: area.h }
            } else {
                let stack_index = i as u64 - 1;
                Rect {
                    x: area.x + master_w + gap,
                    y: area.y + stack_index * (stack_h + gap),
                    w: stack_w,
                    h: stack_h,
                }
            };
            draw_app(state, app, rect);
            i += 1;
        }
        focused_pass = !focused_pass;
    }
    render::present();
}

fn draw_launcher(state: &State) {
    let (screen_w, screen_h) = render::size();
    let w = 360;
    let h = 246;
    let x = screen_w.saturating_sub(w) / 2;
    let y = screen_h.saturating_sub(h) / 2;
    widgets::card(x, y, w, h, Some("Launch an application"));
    let icons = [">_", "[]", "*", "i"];
    let labels = ["1  Terminal", "2  Files", "3  Settings", "4  About"];
    let mut i = 0;
    while i < labels.len() {
        widgets::button(
            x + 12,
            y + 44 + i as u64 * 42,
            w - 24,
            34,
            icons[i],
            labels[i],
            i == match state.active {
                AppId::Terminal => 0,
                AppId::Files => 1,
                AppId::Settings => 2,
                AppId::About => 3,
            },
        );
        i += 1;
    }
    render::text(x + 14, y + h - 24, "Press 1-4 to launch, Esc to dismiss", config::MUTED);
}

fn draw(state: &State) {
    render::clear(config::BACKGROUND);
    panel::draw();
    panel::draw_workspace_indicator(state.workspace);
    sidebar::draw(state.active);
    draw_windows(state);
    if state.launcher_open {
        draw_launcher(state);
        render::present();
    }
}

pub fn start() -> ! {
    crate::ps2::focus_kernel();
    crate::ps2::flush_kernel();
    let mut state = State::new();
    draw(&state);
    loop {
        let key = crate::ps2::key_wait();
        if state.launcher_open {
            match key {
                Key::Escape | Key::F(12) => state.launcher_open = false,
                Key::Char(b'1') => { state.open_app(AppId::Terminal); apps::terminal::start(&mut state.term); state.launcher_open = false; }
                Key::Char(b'2') => { state.open_app(AppId::Files); state.launcher_open = false; }
                Key::Char(b'3') => { state.open_app(AppId::Settings); state.launcher_open = false; }
                Key::Char(b'4') => { state.open_app(AppId::About); state.launcher_open = false; }
                _ => {}
            }
            draw(&state);
            continue;
        }
        match key {
            Key::Escape => { state.open_app(AppId::About); draw(&state); }
            Key::F(1) => { state.open_app(AppId::Terminal); apps::terminal::start(&mut state.term); draw(&state); }
            Key::F(2) => { state.open_app(AppId::Files); draw(&state); }
            Key::F(3) => { state.open_app(AppId::Settings); draw(&state); }
            Key::F(4) => { state.open_app(AppId::About); draw(&state); }
            Key::F(5) => { state.focus_next(); draw(&state); }
            Key::F(6) => { state.toggle_floating(); draw(&state); }
            Key::F(n @ 7..=10) => { state.switch_workspace(n - 6); draw(&state); }
            Key::F(11) => { state.close_app(state.active); draw(&state); }
            Key::F(12) => { state.launcher_open = true; draw(&state); }
            key => match state.active {
                AppId::Terminal => {
                    match apps::terminal::on_key(&mut state, key) {
                        Redraw::Input => {
                            let rect = app_rect();
                            apps::terminal::draw_input(rect.x, rect.y, rect.w, rect.h, &state);
                            render::present();
                        }
                        Redraw::Window => draw_windows(&state),
                        Redraw::Full => draw(&state),
                        Redraw::None => {}
                    }
                }
                AppId::Settings => { if apps::settings::on_key(&mut state, key) { draw(&state); } }
                _ => {}
            },
        }
    }
}