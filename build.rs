// Links the TFLite libraries that the Containerfile puts in tflite/.
use std::{env, fs};

fn main() {
    // The JS files are linker inputs that cargo doesn't otherwise track.
    for path in ["build.rs", "dtln_pre.js", "dtln_post.js", "tflite"] {
        println!("cargo:rerun-if-changed={path}");
    }

    let lib_dir = format!("{}/tflite", env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-search=native={lib_dir}");

    let mut libs: Vec<String> = fs::read_dir(&lib_dir)
        .expect("tflite/ not found, dtln-rs is built with the Containerfile")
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
