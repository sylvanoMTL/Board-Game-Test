//! Puts the short name of the commit in the program, shown as its version.
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=../.git/logs/HEAD");
    let git = Command::new("git").args(["rev-parse", "--short", "HEAD"]).output().ok().filter(|o| o.status.success());
    println!("cargo:rustc-env=COMMIT={}", git.map_or("local".into(), |o| String::from_utf8_lossy(&o.stdout).trim().to_string()));
}
