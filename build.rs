use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/radiotochka.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let res_obj = out_dir.join("app_res.o");
    let rc_path = PathBuf::from("assets/app.rc");

    let windres_candidates = ["windres.exe", r"C:\msys64\mingw64\bin\windres.exe"];
    for cmd in windres_candidates {
        let status = Command::new(cmd)
            .arg("-i")
            .arg(&rc_path)
            .arg("-O")
            .arg("coff")
            .arg("-o")
            .arg(&res_obj)
            .status();
        if let Ok(st) = status {
            if st.success() {
                println!("cargo:rustc-link-arg-bin=radiotochka-95={}", res_obj.display());
                return;
            }
        }
    }
    println!("cargo:warning=windres.exe not found; PE version resource skipped");
}
