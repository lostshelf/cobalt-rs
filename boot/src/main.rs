#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::arch::{asm, global_asm};

global_asm!(include_str!("boot.asm"));

#[no_mangle]
#[allow(dead_code)]
extern "C" fn bootloader(_disk_num: u8) {
    unsafe { asm!("sti"); }
}

#[panic_handler]
fn panic(_panic_info: &PanicInfo) -> ! {
    loop {}
}

