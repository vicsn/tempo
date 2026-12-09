//! Recheck the Rust source projections before building or extracting a coded consensus verification target.

use std::{env, process::Command};

fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_HOME");
    let target = env::var("CARGO_PKG_NAME").expect("verification package name");
    let status = Command::new("python3")
        .args(["-E", "../commonware-marshal/project.py", &target, "--check"])
        .status()
        .expect("run Commonware source projection check");
    assert!(
        status.success(),
        "Commonware source projection check failed"
    );
}
