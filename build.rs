use quest_build_helper::qpm;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-env-changed=CARGO_NDK_SYSROOT_PATH");

    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("qpm");
    fs::create_dir_all(&output)?;
    // Linking uses the library this crate pins. Otherwise only the headers are
    // needed, which can come from the consuming project's own restore.
    let extern_dir = if cfg!(feature = "link") {
        qpm::restore(&manifest, true)?.join("extern")
    } else {
        qpm::extern_dir(&manifest, "SCOTLAND2_EXTERN_DIR")?
    };

    let includes = extern_dir.join("includes");
    let wrapper = manifest.join("wrapper.h");
    let mut builder = bindgen::Builder::default()
        .generate_cstr(true)
        .clang_args([
            "-include",
            "stdint.h",
            "-include",
            "stdbool.h",
            "-include",
            "stddef.h",
        ])
        .clang_arg(format!("-isystem{}", includes.display()))
        .header(wrapper.to_str().unwrap())
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        if let Some(sysroot) = env::var_os("CARGO_NDK_SYSROOT_PATH") {
            builder = builder.clang_arg(format!("--sysroot={}", Path::new(&sysroot).display()));
        }
    } else {
        builder = builder.clang_arg(format!("-isystem{}", manifest.display()));
    }

    builder
        .generate()?
        .write_to_file(output.join("bindings.rs"))?;

    if cfg!(feature = "link") {
        let libs = extern_dir.join("libs");
        println!(
            "cargo:rerun-if-changed={}",
            libs.join("libsl2.so").display()
        );
        println!("cargo:rustc-link-search=native={}", libs.display());
        println!("cargo:rustc-link-lib=dylib=sl2");
    }
    Ok(())
}
