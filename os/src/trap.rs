use core::arch::asm;
use crate::sbi::shutdown;


#[repr(C)]
pub struct TrapContext {
    pub x: [usize; 32],
    pub sepc: usize,
}

pub fn init() {
    unsafe extern "C" {
        fn trap_entry();
    }
    unsafe { asm!("csrw stvec, {}", in(reg) trap_entry as usize) };
}

#[unsafe(no_mangle)]
pub fn trap_handler(cx: &mut TrapContext) -> &mut TrapContext {
    let scause: usize;
    let stval: usize;
    unsafe {
        asm!("csrr {}, scause", out(reg) scause);
        asm!("csrr {}, stval", out(reg) stval);
    }

    match scause {
        8 => {
            match cx.x[17] {
                64 => {
                    let ptr = cx.x[11] as *const u8;
                    let len = cx.x[12];
                    let data = unsafe { core::slice::from_raw_parts(ptr, len) };
                    for b in data {
                        crate::sbi::console_putchar(*b as usize);
                    }
                    cx.x[10] = len;
                }
                93 => {
                    crate::println!("[kernel] Application exited with code {}", cx.x[10]);
                    shutdown();
                }
                id => panic!("Unsupported syscall id: {}", id),
            }
            cx.sepc += 4; 
        }
        _ => panic!("Unsupported trap: scause={:#x}, stval={:#x}", scause, stval),
    }
    cx
}


pub fn run_app(entry: usize, user_sp: usize, trap_sp: usize) -> ! {
    unsafe {
        asm!(
            "csrw sscratch, {trap_sp}",
            "csrw sepc, {entry}",
            "csrc sstatus, {spp}",   // SPP = 0，sret 后进入 U 态
            "csrs sstatus, {spie}",  // SPIE = 1，sret 后开中断
            "mv sp, {user_sp}",      // 用户栈
            "sret",
            trap_sp = in(reg) trap_sp,
            entry = in(reg) entry,
            user_sp = in(reg) user_sp,
            spp = in(reg) 1usize << 8,
            spie = in(reg) 1usize << 5,
            options(noreturn),
        );
    }
}
