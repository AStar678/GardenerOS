#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

static mut GLOBAL_DATA: usize = 0;
static mut INIT_DATA: usize = 100;

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("========== Memory Test ==========");

    // 1. 测试 BSS 段是否正确初始化
    unsafe {
        let ptr = core::ptr::addr_of_mut!(GLOBAL_DATA);

        let value = ptr.read_volatile();

        println!("Initial BSS value = {}", value);
        assert_eq!(value, 0);

        ptr.write_volatile(2026);

        let value = ptr.read_volatile();

        println!("Modified BSS value = {}", value);
        assert_eq!(value, 2026);
    }

    // 2. 测试数据段
    unsafe {
        let ptr = core::ptr::addr_of_mut!(INIT_DATA);

        let value = ptr.read_volatile();

        println!("Initial data value = {}", value);
        assert_eq!(value, 100);

        ptr.write_volatile(value + 200);

        let value = ptr.read_volatile();

        println!("Modified data value = {}", value);
        assert_eq!(value, 300);
    }

    // 3. 测试用户栈空间
    let mut array = [0usize; 128];

    for i in 0..128 {
        array[i] = i;
    }

    let mut sum = 0;

    for i in 0..128 {
        sum += array[i];
    }

    println!("Array sum = {}", sum);

    assert_eq!(sum, 8128);

    // 4. 输出虚拟地址
    println!("Stack address = {:#x}", array.as_ptr() as usize);

    println!(
        "BSS address = {:#x}",
        core::ptr::addr_of!(GLOBAL_DATA) as usize
    );

    println!(
        "Data address = {:#x}",
        core::ptr::addr_of!(INIT_DATA) as usize
    );

    println!("Memory test passed!");
    println!("=================================");

    0
}