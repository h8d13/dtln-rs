// Unpacks the prebuilt TFLite archives and links them.
use std::{env, fs, path::PathBuf, process::Command};

const TFLITE: &str = "tflite/tflite-prebuilt.wasm.tar.bz2";

fn main() {
    // The JS files are linker inputs that cargo doesn't otherwise track.
    for path in ["build.rs", "dtln_pre.js", "dtln_post.js", TFLITE] {
        println!("cargo:rerun-if-changed={path}");
    }

    assert_eq!(
        env::var("CARGO_CFG_TARGET_OS").unwrap(),
        "emscripten",
        "dtln-rs only builds for wasm32-unknown-emscripten, see the Containerfile"
    );

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let status = Command::new("tar")
        .args(["-xjf", TFLITE, "-C"])
        .arg(&out_dir)
        .status()
        .expect("failed to run tar");
    assert!(status.success(), "failed to unpack {TFLITE}");

    let lib_dir = out_dir.join("lib");
    println!("cargo:rustc-link-search=native={}", lib_dir.display());

    let mut libs: Vec<String> = fs::read_dir(&lib_dir)
        .unwrap()
        .filter_map(|entry| {
            let name = entry.unwrap().file_name().into_string().unwrap();
            Some(name.strip_prefix("lib")?.strip_suffix(".a")?.to_owned())
        })
        .collect();
    libs.sort();
    for lib in libs {
        println!("cargo:rustc-link-lib=dylib={lib}");
    }
}
