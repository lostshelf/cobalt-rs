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
    write_char(b'X');
    set_cursor_pos(0, 1);
    write_str(b"balls");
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

fn write_char(c: u8) {
    unsafe {
        asm!(
            "mov ah, 0x0a",
            "mov al, {c}",
            "mov bh, 0",
            "mov bl, 0",
            "mov ch, 0",
            "mov cl, 1",
            "int 0x10",
            c = in(reg_byte) c
        );
    }
}

fn write_str(s: &[u8]) {
    for i in s {
        write_char(*i);
    }
}

#[panic_handler]
fn panic(_panic_info: &PanicInfo) -> ! {
    loop {}
}