use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/harmonica.ico");

    let is_win = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows";
    let is_release = env::var("PROFILE").unwrap_or_default() == "release";
    if is_win && is_release {
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let obj = out_dir.join("app_manifest.o");
        let status = Command::new("llvm-windres")
            .args(["app.rc", "-O", "coff", "-o"])
            .arg(&obj)
            .status()
            .expect("Không chạy được llvm-windres để gắn UAC Admin manifest");
        assert!(status.success(), "llvm-windres thất bại");
        println!("cargo:rustc-link-arg={}", obj.display());
    }
}
