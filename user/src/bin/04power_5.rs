#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    let base: u32 = 5;
    let exp: u32 = 200000;
    let mut result: u32 = 1;
    
    for i in 1..=exp {
        result = result.wrapping_mul(base);
        if i % 10000 == 0 {
            println!("power_5 [{}/{}]", i, exp);
        }
    }
    
    println!("5^{} = {}", exp, result);
    println!("Test power_5 OK!");
    0
}
