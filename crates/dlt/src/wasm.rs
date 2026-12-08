//! Builds the WebAssembly module that redraws the figures in the reader's browser.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

const TARGET: &str = "wasm32-unknown-unknown";

/// Compiles the crate `dlt-web` for the browser and returns the module. This runs `cargo`, as
/// this program is itself run by `cargo run`, in the workspace that it was built from.
pub fn build() -> Result<Vec<u8>> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let target_dir = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace.join("target"));
    let output = Command::new(&cargo)
        .args([
            "build",
            "--quiet",
            "--locked",
            "--package",
            "dlt-web",
            "--profile",
            "wasm",
            "--target",
            TARGET,
        ])
        .arg("--manifest-path")
        .arg(workspace.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&target_dir)
        .output()
        .with_context(|| format!("cannot run {}", Path::new(&cargo).display()))?;
    if !output.status.success() {
        bail!(
            "cannot build the WebAssembly module:\n{}\nIf the target is not installed, install it with `rustup target add {TARGET}`.",
            String::from_utf8_lossy(&output.stderr).trim_end()
        );
    }
    let module = target_dir.join(TARGET).join("wasm").join("dlt_web.wasm");
    fs::read(&module).with_context(|| format!("cannot read {}", module.display()))
}
