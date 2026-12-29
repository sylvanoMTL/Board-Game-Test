//! Puts the short name of the commit in the program, shown as its version. A `+` means: changed since.
use std::process::Command;

fn main() {
    for f in ["../.git/logs/HEAD", "src", "../web"] {
        println!("cargo:rerun-if-changed={f}");
    }
    let changed = Command::new("git").args(["status", "--porcelain", "-uno", ".", "../web", "../server", "../wasm"]).output().map_or(false, |o| !o.stdout.is_empty());
    let git = Command::new("git").args(["rev-parse", "--short", "HEAD"]).output().ok().filter(|o| o.status.success());
    println!("cargo:rustc-env=COMMIT={}{}", git.map_or("local".into(), |o| String::from_utf8_lossy(&o.stdout).trim().to_string()), if changed { "+" } else { "" });
}
