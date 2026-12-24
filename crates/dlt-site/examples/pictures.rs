//! Writes the picture file of every figure into a folder, without building the site:
//! `cargo run --release -p dlt-site --example pictures -- <folder>`.

use std::path::{Path, PathBuf};

use dlt_core::config::Config;
use dlt_core::vault::Vault;

fn main() -> anyhow::Result<()> {
    let out = PathBuf::from(std::env::args().nth(1).expect("the folder to write to"));
    let cfg = Config::load(Path::new("site.yaml"))?;
    // Loading the vault makes the figures that its notes define known.
    let _vault = Vault::load(&cfg.vault_dir(), &cfg.vault)?;
    let start = std::time::Instant::now();
    let figures = dlt_figures::all();
    let mut bytes = 0;
    std::fs::create_dir_all(&out)?;
    for figure in &figures {
        let file = dlt_site::pictures::png(&cfg, figure)?;
        bytes += file.len();
        std::fs::write(out.join(format!("{}.png", figure.id)), file)?;
    }
    println!(
        "{} pictures, {} kB, {:.1} s",
        figures.len(),
        bytes / 1000,
        start.elapsed().as_secs_f64()
    );
    Ok(())
}
