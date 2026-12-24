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
    /// What the front page is called in the tab of a browser and in the list of a search
    /// engine, where the title alone does not say what the site is. Without it, the title.
    #[serde(default)]
    pub home_title: Option<String>,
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
    /// The DOI of the wiki, once an archive has given it one: the one that stands for every
    /// version. A citation of a page carries it beside the version that was read.
    #[serde(default)]
    pub doi: Option<String>,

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
    pub items: Vec<NavItem>,
}

/// An item of the sidebar: a note, or one of the pages that the site builds itself.
#[derive(Deserialize, Clone, Debug)]
#[serde(untagged)]
pub enum NavItem {
    /// A note, by a name that resolves like a wikilink.
    Note(String),
    /// A page of the site, by its key in [`SITE_PAGES`], written `page: graph`.
    Page { page: String },
}

/// A page that the site builds itself, from all the notes together.
#[derive(Debug, PartialEq, Eq)]
pub struct SitePage {
    /// How `site.yaml` names it.
    pub key: &'static str,
    /// Its address, relative to the root of the site.
    pub path: &'static str,
    pub title: &'static str,
    /// What it is, in a sentence.
    pub about: &'static str,
}

pub const SITE_PAGES: [SitePage; 14] = [
    SitePage {
        key: "catalogue",
        path: "catalogue/",
        title: "Methods, models and data",
        about: "The catalogue: activation functions, normalizations, optimizers, token mixers, trained models, datasets, benchmarks and the other families of design choices, each in a table to sort and compare.",
    },
    SitePage {
        key: "graph",
        path: "graph/",
        title: "Graph",
        about: "Every page and every link between two pages, to move through.",
    },
    SitePage {
        key: "known",
        path: "known/",
        title: "What is known",
        about: "Each topic by the setting its results are stated in: what is proved, what is derived heuristically, what is observed and what is conjectured.",
    },
    SitePage {
        key: "conditions",
        path: "conditions/",
        title: "Conditions",
        about: "Every condition that a result holds under, by the part of the setup it restricts: the data, the target, the architecture, the initialization, the objective, the algorithm and the regime.",
    },
    // Where a hub lists the open problems, that hub is this page: see [`built_pages`].
    SitePage {
        key: "open",
        path: "open/",
        title: "Open problems",
        about: "The open problems and the conjectures that nobody has proved or refuted, each with what is known so far and what speaks for it.",
    },
    SitePage {
        key: "figures",
        path: "figures/",
        title: "Figures",
        about: "The interactive figures, drawn again in your browser as you move the controls.",
    },
    SitePage {
        key: "all",
        path: "all/",
        title: "All pages",
        about: "Every page of the wiki, by type.",
    },
    SitePage {
        key: "recent",
        path: "recent/",
        title: "Recent changes",
        about: "Which pages were written or edited last, and by whom.",
    },
    SitePage {
        key: "research",
        path: "research/",
        title: "Original research",
        about: "What was first published here, kept apart from published work.",
    },
    SitePage {
        key: "bibliography",
        path: "bibliography/",
        title: "Bibliography",
        about: "Every paper the wiki cites, with search, and as BibTeX.",
    },
    SitePage {
        key: "authors",
        path: "authors/",
        title: "Authors",
        about: "The authors of the papers the wiki cites.",
    },
    SitePage {
        key: "symbols",
        path: "symbols/",
        title: "Symbol index",
        about: "What every symbol stands for, and where that is declared.",
    },
    SitePage {
        key: "wanted",
        path: "wanted/",
        title: "Wanted pages",
        about: "Planned pages that nobody has written yet. Each one is an invitation.",
    },
    SitePage {
        key: "checking",
        path: "checking/",
        title: "Checking",
        about: "Which statements somebody other than their writer has compared with their sources, and which wait for it.",
    },
];

/// The page of the site with this key.
pub fn site_page(key: &str) -> Option<&'static SitePage> {
    SITE_PAGES.iter().find(|page| page.key == key)
}

/// The key of the page that says what is open. A wiki whose hub lists the open problems shows
/// on that hub what this page would show, so that there is one place for it and not two.
pub const OPEN_PAGE: &str = "open";

/// The pages that the site builds as pages of their own: all of them, but for the one that a
/// hub of the wiki shows instead.
pub fn built_pages(open_on_a_hub: bool) -> impl Iterator<Item = &'static SitePage> {
    SITE_PAGES.iter().filter(move |page| !(open_on_a_hub && page.key == OPEN_PAGE))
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

    /// The name of the site where it stands beside those of others, as in the list of a search
    /// engine: what the name of the front page has before its colon, or the title. A title of
    /// general words, such as the name of a field, is no name that a search engine takes for a
    /// site's.
    pub fn site_name(&self) -> &str {
        match self.home_title.as_deref() {
            Some(title) => title.split(':').next().unwrap_or(title).trim(),
            None => &self.title,
        }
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
