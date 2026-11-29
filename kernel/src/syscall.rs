//oh this shit gonna be funnnnnn C:<
//this is so ring3 can beg on its knees and hope that i as the develepor or you as a modder allows ring3 to use stuff :D
pub const N_READ_KEY: u64 = 0; //blocking returns ascci or 0x1B for esc
pub const N_WRITE: u64 = 1; // write ptr and len 256B ascii only cap so there is no heap bs i have to fix
pub const N_EXIT: u64 = 2; // replaces ESC halt later 
pub const EFER_SCE: u64 = 1; // syscall enable bit in the EFER
pub const FMASK_IF: u64 = 0x200; //clear IF on entry so no irq mids syscall TF/DF later
pub const N_CLEAR: u64 = 3;
pub const N_CMD: u64 = 4; //ring3 asks the kernel to run any cmd as the kernel owns the table making for good security :3
pub const N_OPEN: u64 = 5; //rdi=name ptr rsi=len -> fd and fd is a table index not a ptr
pub const N_READF: u64 = 6;//rdi=fd rsi =buf rdx=len -> bytes read (0 = EOF)
pub const N_WRITEF: u64 = 7; //rdi=fd rsi buf rdx=len -> bytes written
pub const N_LS: u64 = 8; //rdi is buf rsi is len -> name listing
use core::arch::asm;

fn wrmsr(msr: u32, v: u64) {
    let lo = (v & 0xFFFFFFFF) as u32;
    let hi = (v >> 32) as u32;
    unsafe { asm!("wrmsr", in("ecx") msr, in("eax") lo, in("edx") hi, options(nomem, nostack, preserves_flags)); }
}

fn rdmsr(msr: u32) -> u64 {
    let lo: u32; let hi: u32;
    unsafe { asm!("rdmsr", in("ecx") msr, out("eax") lo, out("edx") hi, options(nomem, nostack, preserves_flags)); }
    ((hi as u64) << 32) | (lo as u64)
}

#[unsafe(naked)]
pub extern "C" fn syscall_entry() {
    core::arch::naked_asm!(
        "swapgs",
        "mov r15, rsp", //stach user rsp callee saved survives call :3
        "lea rsp, [rip + {ks}]",
        "add rsp, 16384",
        "push rcx", //user rip for sysret
        "push r11", //user rflags
        "mov r8, rdx",  //c
        "mov rdx, rsi", //b
        "mov rsi, rdi", //a
        "mov rdi, rax", //num
        "mov rcx, r8",  //c (rcx is safe now its pushed)
        "call {h}",
        "pop r11",
        "pop rcx",
        "mov rsp, r15", //restore the user rsp (ret) as untouched
        "swapgs",
        "sysretq",
        ks = sym crate::gdt::KSTACK,
        h = sym syscall_handler,
    );
}

//dispath rax=num rdi/rsi/rdx=args 256N ascii only writing


fn user_ptr_ok(ptr: u64, len: u64) -> bool {
    if len == 0 || len > 256 { return false; } //cap so no heap games
    if ptr == 0 { return false; }
    if ptr.checked_add(len).is_none() { return false; }
    true
}

fn user_range_mapped(ptr: u64, len: u64) -> bool {
    let s = ptr & !0xFFF; let e = (ptr+len+0xFFF) & !0xFFF;
    let mut a = s; while a < e {
        let p = unsafe { crate::paging::pte_of(a) };
        if p & 1 == 0 || p & 4 == 0 { return false; }
        if p & 0x8000000000000 != 0 { return false; } //nx cap kernel :3
        a += 0x1000;
    } true
}

fn do_read_key() -> u64 { //blocking sleeps with hlt till irq33
    let mut spins: u32 = 20_000_000;
    loop {
        //drain one cahr if present
        let sc_opt: Option<u8> = {
            // raw poll
            crate::ps2::ps2_poll_user()
        };
        if let Some(sc) = sc_opt {
            if sc == 0x01 { return 0x1B; }//esc raw exit
            if let Some(c) = crate::ps2::ps2_cook_user(sc) {
                if c < 0x80 { return c as u64; } //ascii only 
                //if none ascii? uhhhhhhhh nah impossible :3 istg this will fuck me later
            }
            //no
        } else {
            if spins == 0 { return u64::MAX-1; }
            spins -= 1;
            unsafe { core::arch::asm!("sti; hlt", options(nomem, nostack, preserves_flags)); } //sleep till enxt irq
        }
    }
}

fn do_write(ptr: u64, len: u64) -> u64 {
    if !user_ptr_ok(ptr, len) { return u64::MAX; }
    if !user_range_mapped(ptr, len) { return u64::MAX; }
    let mut kbuf = [0u8; 256];
    unsafe {
        //copy then check then print prevents TOCTOU
        for i in 0..(len as usize) {
            let b = *(ptr as *const u8).add(i);
            if b >= 0x80 { return u64::MAX; } 
            kbuf[i] = b;
        }
        //print from kernel buf not user ptr
        for i in 0..(len as usize) {
            let c = kbuf[i];
            if c == b'\n' {
                crate::serial::ser_puts("\n");
            } else {
                crate::serial::ser_puts(core::str::from_utf8(&kbuf[i..i+1]).unwrap_or("?"));
            }
        }
        // fb too (ring0 can ring3 cant security=good )
        for i in 0..(len as usize) {
            crate::fb::fb_putc(kbuf[i]);
        }
    }
    len //return bytes written just like real oses do
}

fn kputs(kb: &[u8]) { //kernel side duel print so ls and cat show up on serial and framebuffer :3
    for i in 0..kb.len() {
        let c = kb[i];
        crate::serial::ser_puts(core::str::from_utf8(&kb[i..i+1]).unwrap_or("?"));
        if crate::fb::fb_on() { crate::fb::fb_putc(c); }
    }
}

fn do_cmd(ptr: u64, len: u64) -> u64 { //kernel cmd table just for comparing so far
    if !user_ptr_ok(ptr, len) { return u64::MAX; }
    if !user_range_mapped(ptr, len) { return u64::MAX; }
    let mut kbuf = [0u8; 256];
    unsafe {
        for i in 0..(len as usize) {
            let b = *(ptr as *const u8).add(i);
            if b >= 0x80 { return u64::MAX; }
            kbuf[i] = b;
        }
        let s = &kbuf[..len as usize];
        if s == b"patpat" {
            crate::serial::ser_puts("cmd used patpat was Sucsesfull\n");
            if crate::fb::fb_on() { crate::fb::fb_puts("\nthis is a depricated test command\n"); }
        } else if s == b"clear" {
            crate::serial::ser_puts("command used clear was sucssesfull\n");
            if crate::fb::fb_on() { crate::fb::fb_clear(); }
        } else if s == b"help" {
            crate::serial::ser_puts("command help was used and hopefully is displaying\n"); 
            if crate::fb::fb_on() { crate::fb::fb_puts("\n commands are as follows: \nls\ncat\npatpat DEPRICATED\nclear\nhelp\n:3\n"); }
        } else if s == b"ls" {
            let mut kb = [0u8; 256];
            let n = crate::ramfs::list(&mut kb) as usize;
            kputs(&kb[..n]); //ramfs::list alredy puts a newline after every name wooo
        } else if s == b"cat" {
            kputs(b"usage is: cat <name> :3\n");
        } else if s.starts_with(b"cat ") {
            let fd = crate::ramfs::open(&s[4..]); //kernel opens it ring3 only ever sends text i think
            if fd == u64::MAX {
                kputs(b"no such file found :c\n");
            } else {
                let mut kb = [0u8; 256];
                loop {
                    let n = crate::ramfs::read(fd, &mut kb);
                    if n == u64::MAX || n == 0 { break; } // MAX=bad fd, 0=eof
                    kputs(&kb[..n as usize]);
                }
            }
        } else if s.len() > 0 {
            crate::serial::ser_puts("ERR1 it was a missinput, MISSINPUT CALM DOWN YOU CALM THE FUCK DOWN IT WAS A MISSINPUT\n");
            if crate::fb::fb_on() { crate::fb::fb_puts("\ncheck the command it migth be case SenSItiVe :)\n"); }
        }
    }
    if crate::fb::fb_on() { crate::fb::fb_puts("# -> "); } //kernel owns ze prompt tihi :3
    0
}

//file syscalls: validate wahtever the user (ring3) has handed us by copy to kbuf then let ramfs touchy touchy
//only kernel mem, THEN copy the answer back FDS go out pointers NEVER LEAVE

fn do_open(ptr: u64, len: u64) -> u64 {
    if !user_ptr_ok(ptr, len) { return u64::MAX; }
    if !user_range_mapped(ptr, len) { return u64::MAX; }
    let mut kbuf = [0u8; 256];
    unsafe {
        for i in 0..(len as usize) {
            let b = *(ptr as *const u8).add(i);
            if b >= 0x80 { return u64::MAX; } //ascii names no wierd chinease bytes please
            kbuf[i] = b;
        }
        crate::ramfs::open(&kbuf[..len as usize])
    }
}

fn do_readf(fd: u64, ptr: u64, len: u64) -> u64 {
    if !user_ptr_ok(ptr, len) { return u64::MAX; }
    if !user_range_mapped(ptr, len) { return u64::MAX; }
    let mut kbuf = [0u8; 256];
    let n = crate::ramfs::read(fd, &mut kbuf[..len as usize]);
    if n == u64::MAX { return u64::MAX; }
    unsafe {
        for i in 0..(n as usize) {
            //copy back to user after ramfs is done with it to prevent TOCTOU
            core::ptr::write_volatile((ptr as *mut u8).add(i), kbuf[i]);
        }
    }
    n
}

fn do_writef(fd: u64, ptr: u64, len: u64) -> u64 {
    if !user_ptr_ok(ptr, len) { return u64::MAX; }
    if !user_range_mapped(ptr, len) { return u64::MAX; }
    let mut kbuf = [0u8; 256];
    unsafe {
        for i in 0..(len as usize) {
            let b = *(ptr as *const u8).add(i);
            if b >= 0x80 { return u64::MAX; } //ascii only
            kbuf[i] = b;
        }
    }
    crate::ramfs::write(fd, &kbuf[..len as usize])
}

fn do_ls(ptr: u64, len: u64) -> u64 {
    if !user_ptr_ok(ptr, len) { return u64::MAX; }
    if !user_range_mapped(ptr, len) { return u64::MAX; }
    let mut kbuf = [0u8; 256];
    let n = crate::ramfs::list(&mut kbuf[..len as usize]);
    unsafe {
        for i in 0..(n as usize) {
            core::ptr::write_volatile((ptr as *mut u8).add(i), kbuf[i]);
        }
    }
    n
}

pub extern "C" fn syscall_handler(num: u64, a: u64, b: u64, c: u64) -> u64 {
    let ret = match num {
        N_READ_KEY => do_read_key(),
        N_WRITE => do_write(a, b),
        N_EXIT => { //replaces esc halt later this is the last RING0 elevation user can do for now
            crate::serial::ser_puts("\nexit() called dies\n");
            crate::ps2::focus_kernel();
            crate::ps2::flush_user();
            crate::ps2::flush_kernel();
            loop { unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack, preserves_flags)); } }
        }
        N_CLEAR => {
            crate::serial::ser_puts("\n");
            if crate::fb::fb_on() { crate::fb::fb_clear(); crate::fb::fb_puts("# -> "); }
            0
        }
        N_CMD => do_cmd(a, b),
        N_OPEN => do_open(a, b),
        N_READF => do_readf(a, b, c),
        N_WRITEF => do_writef(a, b, c),
        N_LS => do_ls(a, b),
        _ => u64::MAX, // if unknown num = byeeee >:3
    };
    ret
}

pub fn syscall_init() { //real star still no cpl3 entry
    unsafe {
        let efer = rdmsr(0xC0000080);
        wrmsr(0xC0000080, efer | EFER_SCE);
        wrmsr(0xC0000081, ((0x10u64) << 48) | ((0x08u64) << 32));
        wrmsr(0xC0000082, syscall_entry as u64);
        wrmsr(0xC0000084, FMASK_IF);
    }
    crate::serial::ser_puts("syscall not dead start set and dispatch is ready to mingle :D\n");
}
