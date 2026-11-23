#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2u32;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut count = 0;
    for n in 2u32..=100 {
        if is_prime(n) {
            count += 1;
            println!("{}", n);
        }
    }
    println!("count = {}", count);
    0
}
