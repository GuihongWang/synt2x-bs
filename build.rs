use std::env;
use std::fs;

#[cfg(target_os = "windows")]
use winres::WindowsResource;
#[cfg(target_os = "windows")]
use thunk_rs::ThunkBuilder;
use chrono::Utc;

fn main() {
    #[cfg(target_os = "windows")]
    {
        if env::var("VC_LTL").is_err() {
            panic!("VC_LTL environment variable not set. Please set it to 'E:\\workspace\\VC_LTL'.");
        }
        if env::var("YY_THUNKS").is_err() {
            panic!("YY_THUNKS environment variable not set. Please set it to 'E:\\workspace\\YY_THUNKS'.");
        }
    }

    #[cfg(target_os = "windows")]
    {
        if env::var("TARGET").unwrap_or_default() != "i686-pc-windows-msvc" {
            panic!("Please use --target i686-pc-windows-msvc for Windows XP compatibility");
        }

        ThunkBuilder::new()
            .os(thunk_rs::OS::WindowsXP)
            .arch(thunk_rs::Arch::X86)
            .subsystem(thunk_rs::Subsystem::Console)
            .apply()
            .expect("Failed to apply thunk configuration for Windows XP");
    }

    let build_date = Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string();
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let dest_path = format!("{}/build_date.txt", out_dir);
    fs::write(&dest_path, &build_date).expect("Failed to write build_date.txt");

    #[cfg(target_os = "windows")]
    {
        let mut res = WindowsResource::new();
        res.set_icon("assets/Bootstrapper.ico");
        res.set_language(0x0409);
        res.set("FileVersion", env!("CARGO_PKG_VERSION"));
        res.set("FileDescription", "SYNTAX 2 Windows Bootstrapper");
        res.set("ProductName", "SYNTAX 2 Bootstrapper");
        res.set("ProductVersion", env!("CARGO_PKG_VERSION"));
        res.set("InternalName", "SYNTAX 2 Bootstrapper");
        res.set("OriginalFilename", "SyntaxPlayerLauncher.exe");
        res.set("CompanyName", "SYNTAX 2 Corporation");
        res.set("LegalCopyright", "Copyright (c) 2024");
        res.compile().expect("Failed to compile Windows resources");
    }

    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(target_os = "windows")]
    println!("cargo:rerun-if-changed=assets/Bootstrapper.ico");
}