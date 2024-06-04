#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::arch::{asm, global_asm};

global_asm!(include_str!("boot.asm"));

#[no_mangle]
#[allow(dead_code)]
extern "C" fn bootloader(_disk_num: u8) {
    unsafe { asm!("sti"); }
    
    set_cursor_pos(0, 0);
}

 fn set_cursor_pos(x: u8, y: u8) {
    unsafe {
        asm!(
            "mov ah, 0x2",
            "mov bh, 0",
            "mov dh, {x}",
            "mov dl, {y}",
            "int 0x10",
            x = in(reg_byte) x,
            y = in(reg_byte) y
        )
    }
}

#[panic_handler]
fn panic(_panic_info: &PanicInfo) -> ! {
    loop {}
}