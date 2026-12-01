//physical frame allocator no heap just a thicc bitmap in .bss
//1 bit per 4k frame (1 is used 0 is free) and only the first 4gb is 256M cuz its plenty
//everything starts USED memmap only freez up the usable ranges so kernel/fb/bootloader
//memory can never be handed out by "accident" frames get zeroed on alloc so ring3
//cant sniff what was in ram before it :3
pub const FRAME: u64 = 0x1000;
const MAX_FRAMES: usize = 1 << 20; //4gb / 4k
const BITMAP_BYTES: usize = MAX_FRAMES / 8;

static mut BITMAP: [u8; BITMAP_BYTES] = [0; BITMAP_BYTES]; //0 now so it lands in .bss init sets it to 0xFF
static mut TOTAL: u64 = 0;
static mut FREE: u64 = 0;
static mut HINT: usize = 1; //never hand out frame 0 EVER >:c

fn hhdm() -> u64 { crate::limine::hhdm().unwrap_or(0) }

unsafe fn bit_used(i: usize) -> bool { (BITMAP[i / 8] >> (i % 8)) & 1 == 1 }
unsafe fn set_used(i: usize) { BITMAP[i / 8] |= 1 << (i % 8); }
unsafe fn set_free(i: usize) { BITMAP[i / 8] &= !(1 << (i % 8)); }

fn zero_frame(p: u64) { //security recycled ram must not leak old content into ring3 space :c
    let v = (hhdm() + p) as *mut u64;
    unsafe { for i in 0..(FRAME / 8) as usize { *v.add(i) = 0; } }    
}

fn free_range(base: u64, len: u64) {
    let mut start = (base + FRAME - 1) & !(FRAME - 1); //round up :3
    let end = base.saturating_add(len) & !(FRAME - 1); //and round down :)
    if start < 0x100000 { start = 0x100000; } //keep the low 1mb for firmware vga germlins
    if start >= end { return; }
    let mut a = start;
    while a < end {
        let i = (a / FRAME) as usize;
        if i == 0 || i >= MAX_FRAMES { break; }
        unsafe { if bit_used(i) { set_free(i); FREE += 1; } }
        a += FRAME;
    }
}

pub fn init() {
    unsafe {
        for i in 0..BITMAP_BYTES { BITMAP[i] = 0xFF; } //assume every frame is someone elses
        TOTAL = 0; FREE = 0; HINT = 1;
    }
    let resp = match crate::limine::memmap() {
        Some(r) => r,
        None => { crate::serial::ser_puts("memmap NONE so mm is sadly FUCKING DEAD :c\n"); return; }
    };
    let mut i: u64 = 0;
    while i < resp.count {
        let ep = unsafe { *resp.entries.add(i as usize) };
        if !ep.is_null() {
            let e = unsafe { &*ep };
            if e.typ == 0 { free_range(e.base, e.len); } //ONLY usable bootloader kernel fb stay used :3
        }
        i += 1;
    }
    unsafe { TOTAL = FREE; }
    crate::serial::ser_puts("mm bitmap is ready run mm :3\n");
}

pub fn alloc_frame() -> Option<u64> { //one 4k frame zeroed or None if we are out :/
    unsafe {
        if FREE == 0 { return None; }
        let mut i = HINT;
        let mut scanned = 0;
        while scanned < MAX_FRAMES {
            if i >= MAX_FRAMES { i = 1; } //wrap but never FREAME 0
            if !bit_used(i) {
                set_used(i);
                FREE -= 1;
                HINT = i + 1;
                let p = (i as u64) * FRAME;
                zero_frame(p);
                return Some(p);
            }
            i += 1;
            scanned += 1;
        }
    }
    None
}

pub fn free_frame(p: u64) {//give it back misaligned or out of range is just ignored tihi >w<
    if p % FRAME != 0 { return; }
    let i = (p / FRAME) as usize;
    if i == 0 || i >= MAX_FRAMES { return; }
    unsafe { if bit_used(i) { set_free(i); FREE += 1; } }
}

pub fn stats() -> (u64, u64) { unsafe { (TOTAL, FREE) } } //total manged free