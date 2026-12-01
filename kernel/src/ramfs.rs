//ramfs with real fds and page backed files now no heap just tables + mm frames :D
//a file is up to 16 frames aka 64K every open fd has its own offsets so no shared pos bug hehe
//ring3 only ever gers fd NUMBERS page addresses never leave kernel space :D
use crate::mm;

pub const MAX_FILES: usize = 32;
pub const MAX_NAME: usize = 32; //sorry russians only ascii
pub const MAX_FDS: usize = 16;
pub const MAX_PAGES: usize = 16; //16*4K 64K per file for now
const PAGE: usize = 4096;

#[derive(Copy, Clone)]
struct File {
    used: bool,
    name: [u8; MAX_NAME],
    name_len: usize,
    len: usize,
    pages: [u64; MAX_PAGES], //phys addrs, 0 = no allocated yet
}

impl File {
    const fn empty() -> Self {
        File { used: false, name: [0; MAX_NAME], name_len: 0, len: 0, pages: [0; MAX_PAGES] }
    }
}

static mut FILES: [File; MAX_FILES] = [File::empty(); MAX_FILES];

#[derive(Copy, Clone)]
struct Fd {
    used: bool,
    file: usize,
    pos: usize,
}

impl Fd {
    const fn empty() -> Self { Fd { used: false, file: 0, pos: 0 } }
}

static mut FDS: [Fd; MAX_FDS] = [Fd::empty(); MAX_FDS];

fn hhdm() -> u64 { crate::limine::hhdm().unwrap_or(0) }
fn page_ptr(phys: u64, off: usize) -> *mut u8 { (hhdm() + phys + off as u64) as *mut u8 }

fn name_eq(f: &File, name: &[u8]) -> bool {
    if f.name_len != name.len() { return false; }
    for i in 0..name.len() { if f.name[i] != name[i] { return false; } }
    true
}

fn name_ok(name: &[u8]) -> bool {
    if name.len() == 0 || name.len() > MAX_NAME { return false; }
    for i in 0..name.len() { if name[i] >= 0x80 { return false; } }
    true
}

fn alloc_fd(file: usize) -> u64 {
    unsafe {
        let fds = &mut *core::ptr::addr_of_mut!(FDS);
        for i in 0..MAX_FDS {
            if !fds[i].used { fds[i].used = true; fds[i].file = file; fds[i].pos = 0; return i as u64; }
        }
    }
    u64::MAX
}

fn seed(name: &[u8], data: &[u8]) {
    let fd = create(name);
    if fd != u64::MAX {
        let _ = write(fd, data);
        let _ = close(fd);
    }
}

pub fn ramfs_init() {
    unsafe {
        let files = &mut *core::ptr::addr_of_mut!(FILES);
        for i in 0..MAX_FILES { files[i] = File::empty(); }
        let fds = &mut *core::ptr::addr_of_mut!(FDS);
        for i in 0..MAX_FDS { fds[i] = Fd::empty(); }
    }
    seed(b"test.txt", b"Hello, World!\n");
    seed(b"readme.txt", b"This my brother is my tiny little funny furry femboy os :D\n");
    crate::serial::ser_puts("ramfs mounted, fds + page backed files too this time :3\n");
}

pub fn open(name: &[u8]) -> u64 {
    if !name_ok(name) { return u64::MAX; }
    unsafe {
        let files = &*core::ptr::addr_of_mut!(FILES);
        for i in 0..MAX_FILES {
            if files[i].used && name_eq(&files[i], name) { return alloc_fd(i); }
        }
    }
    u64::MAX
}

pub fn create(name: &[u8]) -> u64 { //exists? open it :D not? make a empty one never wipes data :D
    if !name_ok(name) { return u64::MAX; }
    unsafe {
        let files = &mut *core::ptr::addr_of_mut!(FILES);
        for i in 0..MAX_FILES {
            if files[i].used && name_eq(&files[i], name) { return alloc_fd(i); }
        }
        for i in 0..MAX_FILES {
            if !files[i].used {
                files[i] = File::empty();
                files[i].used = true;
                files[i].name_len = name.len();
                for k in 0..name.len() { files[i].name[k] = name[k]; }
                return alloc_fd(i);
            }
        }
    }    
    u64::MAX //no slots :c
}

pub fn close(fd: u64) -> u64 {
    if fd >= MAX_FDS as u64 { return u64::MAX; }
    unsafe {
        let fds = &mut *core::ptr::addr_of_mut!(FDS);
        let f = &mut fds[fd as usize];
        if !f.used { return u64::MAX; }
        f.used = false;
    }
    0
}

pub fn read(fd: u64, kbuf: &mut [u8]) -> u64 {
    if fd >= MAX_FDS as u64 { return u64::MAX; }
    unsafe {
        let fds = &mut *core::ptr::addr_of_mut!(FDS);
        let f = &mut fds[fd as usize];
        
        if !f.used { return u64::MAX; }
        let files = &mut *core::ptr::addr_of_mut!(FILES);
        let file = &mut files[f.file];
        
        if !file.used { return u64::MAX; }
        let left = file.len - f.pos;
        let n = if left < kbuf.len() { left } else { kbuf.len() };
        let mut done = 0;

        while done < n {
            let off = f.pos + done;
            let pi = off / PAGE;
            let po = off % PAGE;
            let chunk = if PAGE - po < n - done { PAGE - po } else { n - done };
            let src = page_ptr(file.pages[pi], po);
            let mut k = 0;
            
            while k < chunk { kbuf[done + k] = *src.add(k); k += 1; }
            done += chunk;
        }
        f.pos += n;
        n as u64
    }
}

pub fn write(fd: u64, bytes: &[u8]) -> u64 {
    if fd >= MAX_FDS as u64 { return u64::MAX; }
    if bytes.len() == 0 { return 0; }
    unsafe {
        let fds = &mut *core::ptr::addr_of_mut!(FDS);
        let f = &mut fds[fd as usize];
        
        if !f.used { return u64::MAX; }
        let files = &mut *core::ptr::addr_of_mut!(FILES);
        let file = &mut files[f.file];

        if !file.used { return u64::MAX; }
        if f.pos > MAX_PAGES * PAGE || bytes.len() > MAX_PAGES * PAGE - f.pos { return u64::MAX; } //no overflow no big files ;D
        let new_len = f.pos + bytes.len();
        let need = (new_len + PAGE - 1) / PAGE;
        //grab every page we need FIRST so a failure cant leave a half written file :c
        let mut newly = [0usize; MAX_PAGES];
        let mut nn = 0;
        let mut fail = false;
        let mut i = 0;
        while i < need {
            if file.pages[i] == 0 {
                match mm::alloc_frame() {
                    Some(p) => { file.pages[i] = p; newly[nn] = i; nn += 1; }
                    None => { fail = true; break; }
                }
            }
            i += 1;
        }
        if fail {
            let mut k = 0;
            while k < nn { mm::free_frame(file.pages[newly[k]]); file.pages[newly[k]] = 0; k += 1; }
            return u64::MAX;
        }
        let mut done = 0;
        while done < bytes.len() {
            let off = f.pos + done;
            let pi = off / PAGE;
            let po = off % PAGE;
            let chunk = if PAGE - po < bytes.len() - done { PAGE - po } else { bytes.len() - done };

            let dst = page_ptr(file.pages[pi], po);
            let mut k = 0;
            while k < chunk { *dst.add(k) = bytes[done + k]; k += 1; }
            done += chunk;
        }
        f.pos = new_len;
        if new_len > file.len { file.len = new_len; }
        bytes.len() as u64
    }
}

pub fn truncate(fd: u64) -> u64 {
    if fd >= MAX_FDS as u64 { return u64::MAX; }
    unsafe {
        let fds = &mut *core::ptr::addr_of_mut!(FDS);
        let f = &mut fds[fd as usize];
        
        if !f.used { return u64::MAX; }
        let files = &mut *core::ptr::addr_of_mut!(FILES);
        let file = &mut files[f.file];

        if !file.used { return u64::MAX; }
        for i in 0..MAX_PAGES {
            if file.pages[i] != 0 { mm::free_frame(file.pages[i]); file.pages[i] = 0; }
        }
        file.len = 0;
        f.pos = 0;
    }
    0
}

pub fn unlink(name: &[u8]) -> u64 {
    if !name_ok(name) { return u64::MAX; }
    unsafe {
        let files = &mut *core::ptr::addr_of_mut!(FILES);
        let mut idx = MAX_FILES;
        for i in 0..MAX_FILES {
            if files[i].used && name_eq(&files[i], name) { idx = i; break; }
        }
        if idx == MAX_FILES { return u64::MAX; }
        for i in 0..MAX_PAGES {
            if files[idx].pages[i] != 0 { mm::free_frame(files[idx].pages[i]); }
        }
        files[idx] = File::empty();
        let fds = &mut *core::ptr::addr_of_mut!(FDS);
        for i in 0..MAX_FDS { if fds[i].used && fds[i].file == idx { fds[i].used = false; } }
    }
    0
}

pub fn list(kbuf: &mut [u8]) -> u64 {
    let mut n: usize = 0;
    unsafe {
        let files = &*core::ptr::addr_of_mut!(FILES);
        for i in 0..MAX_FILES {
            let f = &files[i];
            if !f.used { continue; }
            if n + f.name_len + 1 > kbuf.len() { break; }
            for j in 0..f.name_len { kbuf[n] = f.name[j]; n += 1; }
            kbuf[n] = b'\n'; n += 1;
        }
    }
    n as u64
}
