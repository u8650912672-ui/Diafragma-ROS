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

use crate::de::state::{Mode, State};
use crate::ps2::Key;

pub enum Redraw { None, Input, Window, Full }

fn app_rect() -> (u64, u64, u64, u64) {
    let (w, h) = render::size();
    (230, 62, w.saturating_sub(250), h.saturating_sub(82))
}

fn draw_main(state: &State) {
    let (x, y, ww, hh) = app_rect();
    match state.mode {
        Mode::Installer => apps::installer::draw(x, y, ww, hh, state),
        Mode::Shell => apps::terminal::draw(x, y, ww, hh, state),
    }
    render::present();
}

fn draw(state: &State) {
    render::clear(config::BACKGROUND);
    panel::draw();
    match state.mode {
        Mode::Installer => sidebar::draw_steps(state.step),
        Mode::Shell => sidebar::draw_shell(),
    }
    draw_main(state);
}

pub fn start() -> ! {
    crate::ps2::focus_kernel();
    crate::ps2::flush_kernel();
    let mut state = State::new();
    draw(&state);
    loop {
        let key = crate::ps2::key_wait();
        match key {
            Key::F(1) => {
                state.mode = Mode::Shell;
                if !state.term.started { apps::terminal::start(&mut state.term); }
                draw(&state);
            }
            Key::F(2) => { state.mode = Mode::Installer; draw(&state); }
            Key::Escape => {
                state.mode = match state.mode { Mode::Shell => Mode::Installer, Mode::Installer => Mode::Shell };
                if state.mode == Mode::Shell && !state.term.started { apps::terminal::start(&mut state.term); }
                draw(&state);
            }
            key => match state.mode {
                Mode::Shell => match apps::terminal::on_key(&mut state, key) {
                    Redraw::Input => {
                        let (x, y, ww, hh) = app_rect();
                        apps::terminal::draw_input(x, y, ww, hh, &state);
                        render::present();
                    }
                    Redraw::Window => draw_main(&state),
                    Redraw::Full => draw(&state),
                    Redraw::None => {}
                },
                Mode::Installer => { if apps::installer::on_key(&mut state, key) { draw(&state); } }
            },
        }
    }
}