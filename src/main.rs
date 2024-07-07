use std::process::Command;

fn main() {
    Command::new("qemu-system-i386")
        .arg("-drive")
        .arg("format=raw,file=target/output/bin/cobalt-bios-boot.bin")
        .output()
        .expect("Unable to run OS");
}