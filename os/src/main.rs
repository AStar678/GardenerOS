#![no_std]
#![no_main]

#[macro_use]
mod console;
mod lang_items;
mod sbi;
mod trap;

use core::arch::global_asm;

global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("trap.S"));

static APP: &[u8] =
    include_bytes!("../../user/target/riscv64gc-unknown-none-elf/release/00hello_world.bin");

const APP_BASE: usize = 0x80400000;
const STACK_SIZE: usize = 4096 * 4;

#[repr(align(4096))]
struct Stack([u8; STACK_SIZE]);

static mut USER_STACK: Stack = Stack([0; STACK_SIZE]);
static mut TRAP_STACK: Stack = Stack([0; STACK_SIZE]);

fn clear_bss() {
    unsafe extern "C" {
        fn sbss();
        fn ebss();
    }
    let sbss_ptr = sbss as *const () as usize;
    let ebss_ptr = ebss as *const () as usize;
    (sbss_ptr..ebss_ptr).for_each(|a| unsafe { (a as *mut u8).write_volatile(0) });
}

#[unsafe(no_mangle)]
pub fn rust_main() -> ! {
    clear_bss();
    println!("Hello, world!");

    unsafe extern "C" {
        fn stext();
        fn etext();
        fn srodata();
        fn erodata();
        fn sdata();
        fn edata();
        fn sbss();
        fn ebss();
    }
    println!(".text   [{:#x}, {:#x})", stext as *const () as usize, etext as *const () as usize);
    println!(".rodata [{:#x}, {:#x})", srodata as *const () as usize, erodata as *const () as usize);
    println!(".data   [{:#x}, {:#x})", sdata as *const () as usize, edata as *const () as usize);
    println!(".bss    [{:#x}, {:#x})", sbss as *const () as usize, ebss as *const () as usize);

    trap::init();

    unsafe {
        core::ptr::copy_nonoverlapping(APP.as_ptr(), APP_BASE as *mut u8, APP.len());
    }
    println!("[kernel] app loaded at {:#x}, {} bytes", APP_BASE, APP.len());

    let user_stack_top = unsafe { (&raw const USER_STACK as usize) + STACK_SIZE };
    let trap_stack_top = unsafe { (&raw const TRAP_STACK as usize) + STACK_SIZE };

    trap::run_app(APP_BASE, user_stack_top, trap_stack_top)
}
