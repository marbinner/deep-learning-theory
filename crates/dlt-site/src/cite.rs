//! How to cite a page: as a sentence and as a BibTeX entry. A wiki changes, so a citation
//! names the version that was read: the commit that the site was built from, with its day and
//! the address at which the page stays as it was then. For the box "Cite this page" at the
//! end of every article and statement.

use dlt_core::bib::escape;
use dlt_core::config::Config;
use dlt_core::vault::Note;

use crate::history::{History, Moment};

/// Whether a page has the box: the articles and the statements. A paper is cited as the
/// paper, and a hub, a rule or a list of symbols is not a source.
pub fn has_citation(note: &Note) -> bool {
    note.kind.is_knowledge() || note.kind.is_statement()
}

pub struct Citation {
    /// The citation as a sentence, in plain text.
    pub text: String,
    pub bibtex: String,
    /// Whether it names a version and the address that keeps the page as it was then.
    pub kept: bool,
}

/// The first seven characters of a commit's name, as git shortens it.
fn short(id: &str) -> &str {
    &id[..id.len().min(7)]
}

pub fn citation(cfg: &Config, history: &History, note: &Note) -> Citation {
    // Work that was first published here has an author. Everything else is the work of
    // whoever wrote and corrected it, and the history of the page names them.
    let author = match (&note.author, note.is_original()) {
        (Some(author), true) => author.clone(),
        _ => format!("{} contributors", cfg.title),
    };
    let address = format!("{}wiki/{}/", cfg.base_url, note.slug);
    let version = history.head.as_ref().map(|(id, time)| (id.as_str(), Moment::of(*time)));
    // The file as it was at that commit, which no later change touches.
    let kept = version
        .as_ref()
        .filter(|_| !cfg.repo_url.is_empty())
        .map(|(id, _)| format!("{}/blob/{id}/{}", cfg.repo_url, note.display_path.replace(' ', "%20")));

    let mut text = format!("{author}. \"{}.\" {}", note.title, cfg.title);
    if let Some((id, moment)) = &version {
        text.push_str(&format!(", version {} of {}", short(id), moment.date()));
    }
    text.push_str(&format!(". {address}"));
    if let Some(doi) = &cfg.doi {
        text.push_str(&format!(" doi:{doi}."));
    }
    if let Some(kept) = &kept {
        text.push_str(&format!(" This version: {kept}"));
    }

    let mut fields: Vec<(&str, String)> = vec![
        ("author", format!("{{{}}}", escape(&author))),
        ("title", format!("{{{}}}", escape(&note.title))),
        ("howpublished", escape(&cfg.title)),
    ];
    if let Some((id, moment)) = &version {
        fields.push(("year", moment.year.to_string()));
        fields.push(("month", moment.month.to_string()));
        fields.push(("version", short(id).to_string()));
    }
    if let Some(doi) = &cfg.doi {
        fields.push(("doi", doi.clone()));
    }
    fields.push(("url", address));
    if let (Some(kept), Some((id, moment))) = (&kept, &version) {
        fields.push(("note", format!("Version {} of {}: {kept}", short(id), moment.date())));
    }
    let width = fields.iter().map(|(key, _)| key.len()).max().unwrap_or(0);
    let mut bibtex = format!("@misc{{dlt-{},\n", note.slug);
    for (i, (key, value)) in fields.iter().enumerate() {
        let comma = if i + 1 < fields.len() { "," } else { "" };
        bibtex.push_str(&format!("  {key:width$} = {{{value}}}{comma}\n"));
    }
    bibtex.push_str("}\n");
    Citation {
        text,
        bibtex,
        kept: kept.is_some(),
    }
}
