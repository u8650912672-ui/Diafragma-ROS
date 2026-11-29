//ramfs finally but with no heap bz i dont feel like suffering yet :)
//files in .bss aka ring0 cuz uhm im scizo ring3 only gets the fd number
//it never gets a pointer to kernel memory so good luck even tryign to guess the adress XD
//the u/s bit in user_range mappend will say ha get a life
pub const MAX_FILES: usize = 8; //only 8 for now
pub const MAX_NAME: usize = 16; //16 ascii bytes no nul FOR NOW 
pub const MAX_FILE: usize = 4096; //one page per file and not a singel byte more this will be increased


#[derive(Copy, Clone)]
struct RamFile {
    used: bool,
    name: [u8; MAX_NAME],
    name_len: usize,
    data: [u8; MAX_FILE],
    len: usize,
    pos: usize, //per open offset, reset on a open so we dont do shared offset bug :3
}

impl RamFile {
    const fn empty() -> Self {
        RamFile { used: false, name: [0; MAX_NAME], name_len: 0, data: [0; MAX_FILE], len: 0, pos: 0 }
    }
}

static mut FILES: [RamFile; MAX_FILES] = [RamFile::empty(); MAX_FILES];

fn seed(idx: usize, name: &[u8], data: &[u8]) {
    if idx >= MAX_FILES || name.len() > MAX_NAME || data.len() > MAX_FILE { return; }
    unsafe {
        let f = &mut *core::ptr::addr_of_mut!(FILES[idx]);
        f.used = true;
        f.name_len = name.len();
        for i in 0..name.len() { f.name[i] = name[i]; }
        f.len = data.len();
        for i in 0..data.len() { f.data[i] = data[i]; }
    }
}

pub fn ramfs_init() {
    unsafe {
        let all = &mut *core::ptr::addr_of_mut!(FILES);
        for i in 0..MAX_FILES { all[i] = RamFile::empty(); }
    }
    seed(0, b"test.txt", b"Hello, World!\n");
    seed(1, b"readme.txt", b"This my brother is my os :D\n");
    crate::serial::ser_puts("ramfs mounted in the boring old .bss for now :3\n");
}

fn name_eq(f: &RamFile, name: &[u8]) -> bool { //exact len compare so you cant nul shit
    if f.name_len != name.len() { return false; }
    for i in 0..name.len() { if f.name[i] != name[i] { return false; } }
    true
}

pub fn open(name: &[u8]) -> u64 {
    if name.len() == 0 || name.len() > MAX_NAME { return u64::MAX; }
    for i in 0..name.len() { if name[i] >= 0x80 { return u64::MAX; } } //ascii names only no foolin around 
    unsafe {
        let all = &mut *core::ptr::addr_of_mut!(FILES);
        for i in 0..MAX_FILES {
            if all[i].used && name_eq(&all[i], name) {
                all[i].pos = 0;
                return i as u64;
            }
        }
    }
    u64::MAX //no crate on open if you want the fiel YOU ask for it            
}

pub fn read(fd: u64, kbuf: &mut [u8]) -> u64 {
    if fd >= MAX_FILES as u64 { return u64::MAX; }
    unsafe {
        let all = &mut *core::ptr::addr_of_mut!(FILES);
        let f = &mut all[fd as usize];
        if !f.used { return u64::MAX; }
        let left = f.len - f.pos;
        let n = if left < kbuf.len() { left } else { kbuf.len() };
        for i in 0..n { kbuf[i] = f.data[f.pos + i]; }
        f.pos += n;
        n as u64 //0 means EOF and EOF IS NOT A ERROR 
    }
}

pub fn write(fd: u64, bytes: &[u8]) -> u64 {
    if fd >= MAX_FILES as u64 { return u64::MAX; }
    if bytes.len() == 0 { return 0; }
    unsafe {
        let all = &mut *core::ptr::addr_of_mut!(FILES);
        let f = &mut all[fd as usize];
        if !f.used { return u64::MAX; }
        if bytes.len() > MAX_FILE - f.pos { return u64::MAX; } //nuh uh boyyy no overflow hehe
        for i in 0..bytes.len() { f.data[f.pos + i] = bytes[i]; }
        f.pos += bytes.len();
        if f.pos > f.len { f.len = f.pos; }
        bytes.len() as u64
    }
}

pub fn list(kbuf: &mut [u8]) -> u64 {
    let mut n: usize = 0;
    unsafe {
        let all = &*core::ptr::addr_of_mut!(FILES);
        for i in 0..MAX_FILES {
            let f = &all[i];
            if !f.used { continue; }
            if n + f.name_len + 1 > kbuf.len() { break; }
            for j in 0..f.name_len { kbuf[n] = f.name[j]; n += 1; }
            kbuf[n] = b'\n'; n += 1;
        }
    }
    n as u64
}