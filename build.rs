use std::env;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    // This crate names `target_os = "qnx"` in its own cfgs. Compilers older
    // than 1.98 do not recognize that value, so register it when check-cfg is
    // available. `submit!` expansions in downstream crates never mention `qnx`.
    if rustc_at_least(1, 80) {
        println!("cargo:rustc-check-cfg=cfg(target_os, values(\"qnx\"))");
    }
}

fn rustc_at_least(major: u32, minor: u32) -> bool {
    let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let Ok(output) = Command::new(rustc).arg("--version").output() else {
        return true;
    };
    let version = String::from_utf8_lossy(&output.stdout);
    let mut parts = version.split_whitespace().nth(1).unwrap_or("").split('.');
    let rustc_major = parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);
    let rustc_minor = parts
        .next()
        .and_then(|part| {
            part.split(|ch: char| !ch.is_ascii_digit())
                .next()
                .and_then(|digits| digits.parse().ok())
        })
        .unwrap_or(0);
    (rustc_major, rustc_minor) >= (major, minor)
}
