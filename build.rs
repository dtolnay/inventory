fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    // Compilers older than 1.98 report unexpected_cfgs warning on target_os="qnx".
    println!("cargo:rustc-check-cfg=cfg(target_os, values(\"qnx\"))");
}
