use crate::de::{config, render, state::{State, Terminal, INPUT_LEN, LINE_LEN}, theme, util, window};
use crate::ps2::Key;
pub fn start(t: &mut Terminal) {
    if t.started { return; }
    t.started = true;
    t.push("Diafragma Terminal [0.1.0]");
    t.push("Type 'help' for commands.");
    t.push("");
}

pub fn draw(x: u64, y: u64, w: u64, h: u64, s: &State) {
    window::draw(x, y, w, h, "Terminal");

    let mut oy = y + 48;
    let mut i = 0;
    while i < s.term.out_count {
        render::text(x + 14, oy, s.term.output[i].as_str(), config::TEXT);
        oy += 20;
        i += 1;
    }

    let prompt = "guest@diafragma:# -> ";
    let iy = y + h.saturating_sub(32);
    render::text(x + 14, iy, prompt, theme::accent());
    draw_input(x, y, w, h, s);
}

pub fn draw_input(x: u64, y: u64, w: u64, h: u64, s: &State) {
    let iy = y + h.saturating_sub(32);
    render::rect(x + 6, iy.saturating_sub(4), w.saturating_sub(12), 24, config::SURFACE);
    let prompt = "guest@diafragma:# -> ";
    render::text(x + 14, iy, prompt, theme::accent());
    let px = x + 14 + (prompt.len() as u64) * 8;
    render::text(px, iy, s.term.input_str(), theme::accent());
    render::text(px + (s.term.input_len as u64) * 8, iy, "_", theme::accent());
}

pub fn on_key(s: &mut State, key: Key) -> crate::de::Redraw {
    match key {
        Key::Enter => {
            let mut cmd = [0u8; INPUT_LEN];
            let n = s.term.take(&mut cmd);
            let text = core::str::from_utf8(&cmd[..n]).unwrap_or("");
            exec(s, text);
            crate::de::Redraw::Window //output changed, redraw just the app
        }
        Key::Backspace => { s.term.pop_char(); crate::de::Redraw::Input }
        Key::Space => { s.term.push_char(b' '); crate::de::Redraw::Input }
        Key::Char(c) => {
            let c = if c >= b'A' && c <= b'Z' { c + 32 } else { c };
            s.term.push_char(c);
            crate::de::Redraw::Input
        }
        _ => crate::de::Redraw::None,
    }
}

fn exec(s: &mut State, raw: &str) {
    let line = util::trim(raw);
    if line.is_empty() { return; }

    let mut buf = [0u8; LINE_LEN];
    let n = util::join2(&mut buf, "guest@diafragma:# -> ", line);
    s.term.push(core::str::from_utf8(&buf[..n]).unwrap_or(""));

    let (cmd, arg) = util::split_first(line);
    match cmd {
        "help" => {
            s.term.push("Available commands:");
            s.term.push("help       - Show this help");
            s.term.push("about      - System information");
            s.term.push("clear      - Clear terminal");
            s.term.push("ls         - List files");
            s.term.push("cat FILE   - Read a file");
            s.term.push("echo TEXT  - Print text");
            s.term.push("patpat     - Patpat :D");
            s.term.push("exit       - Back to installer");
            s.term.push("reboot     - Reboot the system");
        }
        "about" => {
            s.term.push("Diafragma ROS");
        }
        "clear" => s.term.clear(),
        "ls" => cmd_ls(s),
        "cat" => cmd_cat(s, arg),
        "echo" => s.term.push(arg),
        "patpat" => {
            s.term.push("awee cute you want pats? *pat pat pat*");
        }
        "exit" => s.mode = crate::de::state::Mode::Installer,
        "reboot" => crate::ps2::reboot(), //rebooting :D
        _ => {
            let n = util::join2(&mut buf, "Unknown command: ", cmd);
            s.term.push(core::str::from_utf8(&buf[..n]).unwrap_or(""));
            s.term.push("Try 'help'.");
        }
    }
}

fn cmd_ls(s: &mut State) {
    let mut kb = [0u8; 256];
    let n = crate::ramfs::list(&mut kb) as usize;
    let text = core::str::from_utf8(&kb[..n]).unwrap_or("");
    let mut any = false;
    for name in text.split('\n') {
        if name.is_empty() { continue; }
        s.term.push(name);
        any = true;
    }
    if !any { s.term.push("This directory is empty."); }
}

fn cmd_cat(s: &mut State, name: &str) {
    if name.is_empty() { s.term.push("Usage: cat FILE"); return; }
    let fd = crate::ramfs::open(name.as_bytes());
    if fd == u64::MAX {
        let mut b = [0u8; LINE_LEN];
        let n = util::join2(&mut b, "File not found: ", name);
        s.term.push(core::str::from_utf8(&b[..n]).unwrap_or(""));
        return;
    }
    let mut data = [0u8; 2048]; //cat caps at 2K for now so the stack stays happy :3
    let mut total = 0;
    loop {
        if total >= data.len() { break; }
        let n = crate::ramfs::read(fd, &mut data[total..]);
        if n == u64::MAX || n == 0 { break; }
        total += n as usize;
    }
    let _ = crate::ramfs::close(fd);
    let text = core::str::from_utf8(&data[..total]).unwrap_or("");
    for line in text.split('\n') { s.term.push(line); }
}