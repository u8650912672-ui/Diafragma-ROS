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

fn app_rect() -> (u64, u64, u64, u64) {
    let (w, h) = render::size();
    (230, 62, w.saturating_sub(250), h.saturating_sub(82))
}

fn draw_window(state: &State) { 
    let (x, y, ww, hh) = app_rect();
    match state.active {
        AppId::About => apps::about::draw(x, y, ww, hh),
        AppId::Files => apps::files::draw(x, y, ww, hh),
        AppId::Settings => apps::settings::draw(x, y, ww, hh, state.accent),
        AppId::Terminal => apps::terminal::draw(x, y, ww, hh, state),
    }
    render::present();
}

fn draw(state: &State) {
    render::clear(config::BACKGROUND);
    panel::draw();
    sidebar::draw(state.active);
    draw_window(state);
}

pub fn start() -> ! {
    crate::ps2::focus_kernel();
    crate::ps2::flush_kernel();
    let mut state = State::new();
    draw(&state);
    loop {
        let key = crate::ps2::key_wait();
        match key {
            Key::Escape => { state.active = AppId::About; draw(&state); }
            Key::F(1) => { state.active = AppId::Terminal; apps::terminal::start(&mut state.term); draw(&state); }
            Key::F(2) => { state.active = AppId::Files; draw(&state); }
            Key::F(3) => { state.active = AppId::Settings; draw(&state); }
            Key::F(4) => { state.active = AppId::About; draw(&state); }
            key => match state.active {
                AppId::Terminal => {
                    match apps::terminal::on_key(&mut state, key) {
                        Redraw::Input => {
                            let (x, y, ww, hh) = app_rect();
                            apps::terminal::draw_input(x, y, ww, hh, &state);
                            render::present();
                        }
                        Redraw::Window => draw_window(&state),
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