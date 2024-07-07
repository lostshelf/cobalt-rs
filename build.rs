use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let boot_out_dir = PathBuf::from("./target/output");
    let boot_path = build_boot(&boot_out_dir);

    println!(
        "cargo:rustc-env=BOOT_PATH={}",
        boot_path.display()
    );
}

fn create_symbol_file(bin_path: &PathBuf){
    let strip_file = Command::new("strip")
        .arg("--only-keep-debug")
        .arg(bin_path)
        .arg("-o")
        .arg("./target/output/bin/cobalt-bios-boot.elf")
        .output()
        .expect("Unable to create stripped debug file");
}

fn build_boot(out_dir: &Path) -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());

    let mut cmd = Command::new(cargo);
    cmd.arg("install").arg("cobalt-bios-boot");

    let local_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("boot");

    if local_path.exists() {
        cmd.arg("--path").arg(&local_path);
        println!("cargo:rerun-if-changed={}", local_path.display());
    } else {
        unimplemented!("idk wtf to put here lol");
    }

    cmd.arg("--locked");
    cmd.arg("--target").arg("i386-code16-boot.json");
    cmd.arg("--profile").arg("boot");
    cmd.arg("-Zbuild-std=core")
        .arg("-Zbuild-std-features=compiler-builtins-mem");
    cmd.arg("--root").arg(out_dir);
    
    cmd.env_remove("RUSTFLAGS");
    cmd.env_remove("CARGO_ENCODED_FLAGS");
    cmd.env_remove("RUSTC_WORKSPACE_WRAPPER");

    cmd.env("RUSTFLAGS", "-Zmir-opt-level=0");

    let status = cmd.status().expect("failed to run cargo install for bootloader");

    let elf_path = if status.success() {
        let path = out_dir.join("bin").join("cobalt-bios-boot");

        assert!(
            path.exists(),
            "bootloader executable does not exist after building"
        );

        path
    } else {
        panic!("there should probably be a path to the elf")
    };

    create_symbol_file(&elf_path);

    convert_elf_to_bin(elf_path)
}

fn convert_elf_to_bin(elf_path: PathBuf) -> PathBuf {
    let flat_binary_path = elf_path.with_extension("bin");

    let llvm_tools = llvm_tools::LlvmTools::new().expect("failed to get llvm tools");
    let objcopy = llvm_tools
        .tool(&llvm_tools::exe("llvm-objcopy"))
        .expect("objcopy not found");

    let mut cmd = Command::new(objcopy);
    cmd.arg("-I").arg("elf64-x86-64:");
    cmd.arg("-O").arg("binary");
    cmd.arg("--binary-architecture=i386:x86_64");
    cmd.arg(&elf_path);
    cmd.arg(&flat_binary_path);

    let output = cmd
        .output()
        .expect("failed to execute objcopy");

    if !output.status.success() {
        panic!(
            "objcopy failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    }

    flat_binary_path
}

#[allow(unused)]
fn build_kernel(out_dir: &Path) -> PathBuf {
    unimplemented!();
}