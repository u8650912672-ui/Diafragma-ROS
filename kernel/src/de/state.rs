//de state, fixed buffers 


pub const OUT_LINES: usize = 18;
pub const LINE_LEN: usize = 96;
pub const INPUT_LEN: usize = 128;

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

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Mode { Installer, Shell }

pub struct State {
    pub mode: Mode,
    pub step: usize,
    pub install_tried: bool,
    pub term: Terminal,
}

impl State {
    pub fn new() -> Self {
        State { mode: Mode::Installer, step: 0, install_tried: false, term: Terminal::new() }
    }
}
