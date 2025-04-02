// build.rs
extern crate cmake;

use std::{path::PathBuf, process::Command};

use cmake::Config;

fn main() {
    // 指定CMake项目的路径（根据实际目录结构调整）
    let mut dst = Config::new("cpp_src"); // 假设C++代码在项目根目录的cpp_src文件夹
    let vcpkg_root = std::env::var("VCPKG_ROOT");
    if let Ok(vcpkg_root) = vcpkg_root {
        let vcpkg_toolchain_file =
            PathBuf::from(vcpkg_root).join("scripts/buildsystems/vcpkg.cmake");
        dst.define("CMAKE_TOOLCHAIN_FILE", vcpkg_toolchain_file);
    }
    if Command::new("ninja").arg("--version").status().is_ok() {
        dst.generator("Ninja");
    };
    dst.build_target("modelwrapper").build();

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let lib_dir = out_dir.join("build");
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=dylib=modelwrapper");
    bindgen::Builder::default()
        .header("cpp_src/modelwrapper.h")
        .clang_args(&["-x", "c++"])
        .generate()
        .unwrap()
        .write_to_file(out_dir.join("bindings.rs"))
        .expect("Couldn't write bindings!");
    lalrpop::process_src().unwrap();
}
