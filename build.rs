// build.rs
extern crate cmake;

use std::{path::PathBuf, process::Command};

use cmake::Config;

use std::fs::{self, create_dir, exists, DirEntry};
fn is_target_file(entry: &DirEntry) -> bool {
    entry
        .path()
        .extension()
        .map(|ext| ext == "dll" || ext == "lib" || ext == "so" || ext == "dylib")
        .unwrap_or(false)
}

fn copy_lib(path: &PathBuf) {
    for entry in fs::read_dir(&path).unwrap() {
        if let Ok(entry) = entry {
            if is_target_file(&entry) {
                let path = entry.path();
                if !exists("lib").unwrap() {
                    create_dir("lib").unwrap();
                }
                if cfg!(target_os = "windows") {
                    Command::new("powershell.exe")
                        .args(&[
                            "Copy-Item",
                            "-Path",
                            &path.to_str().unwrap(),
                            "-Destination",
                            "lib",
                        ])
                        .status()
                        .expect("Failed to copy file with powershell");
                } else {
                    Command::new("cp")
                        .args(&[&path.to_str().unwrap(), "lib"])
                        .status()
                        .expect("Failed to copy file");
                }
            }
        }
    }
}

fn main() {
    // 指定CMake项目的路径（根据实际目录结构调整）
    let mut dst = Config::new("cpp_src"); // 假设C++代码在项目根目录的cpp_src文件夹
    let vcpkg_root = std::env::var("VCPKG_ROOT");
    if let Ok(vcpkg_root) = vcpkg_root {
        let vcpkg_toolchain_file =
            PathBuf::from(vcpkg_root).join("scripts/buildsystems/vcpkg.cmake");
        dst.define("CMAKE_TOOLCHAIN_FILE", vcpkg_toolchain_file);
    }
    dst.generator("Ninja").build_target("modelwrapper").build();

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let lib_dir = out_dir.join("build");
    copy_lib(&lib_dir);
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
