.section .boot, "awx"
.global _start
.code16

_start:
    xor ax, ax
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov fs, ax
    mov gs, ax

    cld

    mov sp, 0x7c00

enable_a20:
    in al, 0x92
    test al, 2
    jnz enabled
    or al, 2
    and al, 0xfe
    out 0x92, al
enabled:

check_int13h_extensions:
    push 'y'
    mov ah, 0x41
    mov bx, 0x55aa
    int 0x13
    # jc fail # Implement this later since I dont even need it
    pop ax

rust:
    push dx
    call bootloader

spin:
    hlt
    jmp spin