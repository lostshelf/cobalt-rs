#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::arch::{asm, global_asm};

global_asm!(include_str!("boot.asm"));

extern "C" {
    static _kernel_start: u8;
}

#[no_mangle]
#[allow(dead_code)]
extern "C" fn bootloader(_disk_num: u8) {
    unsafe { asm!("sti"); }

    set_cursor_pos(0, 0);
    write_char(b'X');
    set_cursor_pos(3, 2);
    write_char(b'A');
}

#[no_mangle]
#[inline(never)]
 fn set_cursor_pos(x: u8, y: u8) {
    unsafe {
        asm!(
            "mov ah, 0x02",
            "mov bh, 0x00",
            "mov dh, {y}",
            "mov dl, {x}",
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

#[allow(dead_code)]
fn load_data(drive_num: u8) {
    unsafe {
        asm!(
            "mov ah, 0x02",
            "mov al, 0x01",
            "mov ch, 0x00",
            "mov cl, 0x02",
            "mov dh, 0x01",
            "mov dl, {drive_num}",
            "int 0x13",
            drive_num = in(reg_byte) drive_num
        )
    }
}

#[allow(unused)]
fn write_str(s: &[u8]) {
    for i in s {
        write_char(*i);
    }
}

#[panic_handler]
fn panic(_panic_info: &PanicInfo) -> ! {
    loop {}
}