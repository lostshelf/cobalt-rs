# Cobalt OS
> Fun little side project I wrote

Follows none of the modern standards (like partitions, UEFI, proper file system, ram disks) because I am too lazy to learn how to implement that (yet).

## Usage
You're going to have to [build](#building) it yourself for the time being.

### Building
```
git clone https://github.com/lostshelf/cobalt-rs.git
cd cobalt-rs
cargo build
```
The OS binary will be put in `target/output/bin`

### Running
#### QEMU
1. Get QEMU (I used MSYS2 on Windows. Cygwin should work and WSL may work; have not tested these alternatives)
2. Run with `qemu-system-i386 -drive format=raw,file=<PATH_TO_BIN_FILE>`
#### Hardware
No idea as this was never intended to be on a physical computer but if the BIOS supports the right instructions then theoretically it should work?

## Credits
- [bootloader](https://crates.io/crates/bootloader) crate devs. ~~Stole~~ Took inspiration from their first stage bootloader code and their build configurations
- Phillipp Oppermann's [blog](https://os.phil-opp.com/) on Rust kernel development. Also "took inspiration" from his build configuration and kernel code
- [OS Dev Wiki](https://wiki.osdev.org) Lots of helpful information related to all aspects of operating system development
- JetBrain's for RustRover