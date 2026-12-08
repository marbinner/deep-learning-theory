//! Site configuration, read from `site.yaml` at the repository root.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub title: String,
    #[serde(default)]
    pub tagline: String,
    /// Public address of the site, with trailing slash. Used for absolute links in `llms.txt`.
    #[serde(default)]
    pub base_url: String,
    /// Repository address, used for the "edit" and "history" links.
    #[serde(default)]
    pub repo_url: String,
    #[serde(default = "default_branch")]
    pub branch: String,
    /// Vault folder, relative to the configuration file.
    #[serde(default = "default_vault")]
    pub vault: String,
    #[serde(default)]
    pub nav: Vec<NavSection>,

    /// Directory that holds the configuration file.
    #[serde(skip)]
    pub root: PathBuf,
    /// Configuration path as shown in diagnostics.
    #[serde(skip)]
    pub file: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct NavSection {
    pub title: String,
    /// Note names, resolved like wikilinks.
    pub items: Vec<String>,
}

fn default_branch() -> String {
    "main".to_string()
}

fn default_vault() -> String {
    "wiki".to_string()
}

impl Config {
    pub fn load(path: &Path) -> Result<Config> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("cannot read {} (run dlt from the repository root)", path.display()))?;
        let mut cfg: Config = serde_yaml_ng::from_str(&text).with_context(|| format!("invalid configuration in {}", path.display()))?;
        cfg.root = path.parent().map(Path::to_path_buf).unwrap_or_default();
        cfg.file = path.display().to_string();
        if !cfg.base_url.is_empty() && !cfg.base_url.ends_with('/') {
            cfg.base_url.push('/');
        }
        cfg.repo_url = cfg.repo_url.trim_end_matches('/').to_string();
        Ok(cfg)
    }

    pub fn vault_dir(&self) -> PathBuf {
        self.root.join(&self.vault)
    }

    /// Path part of `base_url`, for the few links that must be absolute (the 404 page).
    pub fn base_path(&self) -> String {
        let rest = self.base_url.split_once("://").map(|(_, r)| r).unwrap_or("");
        match rest.find('/') {
            Some(i) => rest[i..].to_string(),
            None => "/".to_string(),
        }
    }
}
