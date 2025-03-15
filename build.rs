// build.rs
extern crate cmake;

use std::path::PathBuf;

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
    //
    dst.generator("Ninja").build_target("modelwrapper").build();

    let lib_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("build");
    println!("cargo:rustc-link-search=dylib={}", lib_dir.display());
    println!("cargo:rustc-link-lib=dylib=modelwrapper");
    std::fs::copy(lib_dir.join("modelwrapper.dll"), "../install").unwrap();
    std::fs::copy(lib_dir.join("modelwarpper.lib"), "../install").unwrap();
}
