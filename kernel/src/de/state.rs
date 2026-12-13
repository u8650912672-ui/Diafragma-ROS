//de state, fixed buffers 
use crate::de::config::AppId;

pub const OUT_LINES: usize = 18;
pub const LINE_LEN: usize = 96;
pub const INPUT_LEN: usize = 128;
pub const WORKSPACE_COUNT: u8 = 4;

const APP_IDS: [AppId; 4] = [AppId::Terminal, AppId::Files, AppId::Settings, AppId::About];

fn app_index(id: AppId) -> usize {
    match id {
        AppId::Terminal => 0,
        AppId::Files => 1,
        AppId::Settings => 2,
        AppId::About => 3,
    }
}

#[derive(Copy, Clone)]
pub struct Line { pub buf: [u8; LINE_LEN], pub len: usize }

impl Line {
    fn empty() -> Self { Line { buf: [0; LINE_LEN], len: 0 } }
    pub fn as_str(&self) -> &str { core::str::from_utf8(&self.buf[..self.len]).unwrap_or("?") }
}

pub struct Terminal {
    pub input: [u8; INPUT_LEN],
    pub input_len: usize,
    pub output: [Line; OUT_LINES],
    pub out_count: usize,
    pub started: bool,
}

impl Terminal {
    pub fn new() -> Self {
        Terminal { input: [0; INPUT_LEN], input_len: 0, output: [Line::empty(); OUT_LINES], out_count: 0, started: false }
    }

    pub fn push(&mut self, s: &str) {
        if self.out_count >= OUT_LINES { //scroll like the lua shift left one line
            let mut i = 1;
            while i < OUT_LINES { self.output[i - 1] = self.output[i]; i += 1; }
            self.out_count = OUT_LINES - 1;
        }
        let line = &mut self.output[self.out_count];
        let mut n = 0;
        for b in s.bytes() {
            if n >= LINE_LEN { break; }
            line.buf[n] = if b < 0x80 { b } else { b'?' };
            n += 1;
        }
        line.len = n;
        self.out_count += 1;
    }
    pub fn clear(&mut self) { self.out_count = 0; }
    pub fn input_str(&self) -> &str { core::str::from_utf8(&self.input[..self.input_len]).unwrap_or("") }
    pub fn push_char(&mut self, c: u8) { if self.input_len < INPUT_LEN { self.input[self.input_len] = c; self.input_len += 1; } }
    pub fn pop_char(&mut self) { if self.input_len > 0 { self.input_len -= 1; } }
    pub fn take(&mut self, out: &mut [u8; INPUT_LEN]) -> usize {
        let n = self.input_len;
        let mut i = 0;
        while i < n { out[i] = self.input[i]; i += 1; }
        self.input_len = 0;
        n
    }
}

pub struct State {
    pub active: AppId,
    pub accent: u8, //0 pink 1 lavender 2 teal
    pub term: Terminal,
    pub workspace: u8,
    pub launcher_open: bool,
    window_workspaces: [u8; 4],
    floating: [bool; 4],
}

impl State {
    pub fn new() -> Self {
        State {
            active: AppId::About,
            accent: 0,
            term: Terminal::new(),
            workspace: 1,
            launcher_open: false,
            window_workspaces: [0, 0, 0, 1],
            floating: [false; 4],
        }
    }

    pub fn open_app(&mut self, id: AppId) {
        self.window_workspaces[app_index(id)] = self.workspace;
        self.active = id;
    }

    pub fn close_app(&mut self, id: AppId) {
        self.window_workspaces[app_index(id)] = 0;
        if self.active == id {
            let mut windows = [AppId::About; 4];
            let count = self.windows_in_workspace(self.workspace, &mut windows);
            if count > 0 {
                self.active = windows[count - 1];
            } else {
                self.active = AppId::About;
            }
        }
    }

    pub fn switch_workspace(&mut self, workspace: u8) -> bool {
        if workspace == 0 || workspace > WORKSPACE_COUNT { return false; }
        self.workspace = workspace;
        let mut windows = [AppId::About; 4];
        let count = self.windows_in_workspace(workspace, &mut windows);
        if count > 0 {
            self.active = windows[0];
        } else {
            self.active = AppId::About;
        }
        true
    }

    pub fn focus_next(&mut self) {
        let mut windows = [AppId::About; 4];
        let count = self.windows_in_workspace(self.workspace, &mut windows);
        if count < 2 { return; }
        let mut i = 0;
        while i < count {
            if windows[i] == self.active {
                self.active = windows[(i + 1) % count];
                return;
            }
            i += 1;
        }
        self.active = windows[0];
    }

    pub fn toggle_floating(&mut self) {
        let index = app_index(self.active);
        if self.window_workspaces[index] == self.workspace {
            self.floating[index] = !self.floating[index];
        }
    }

    pub fn is_floating(&self, id: AppId) -> bool {
        self.floating[app_index(id)]
    }

    pub fn windows_in_workspace(&self, workspace: u8, out: &mut [AppId; 4]) -> usize {
        let mut count = 0;
        let mut i = 0;
        while i < APP_IDS.len() {
            if self.window_workspaces[i] == workspace {
                out[count] = APP_IDS[i];
                count += 1;
            }
            i += 1;
        }
        count
    }
}