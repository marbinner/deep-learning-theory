//! `dlt search`: the search of the site, over the notes of this checkout.

use anyhow::{Result, bail};
use serde_json::json;

use dlt_core::analyze::Analysis;
use dlt_core::config::Config;
use dlt_core::model::NoteType;
use dlt_core::vault::Vault;
use dlt_search::{Group, Options};
use dlt_site::search::{FIGURE, PLANNED, SITE, index};

/// What `--type` narrows the search to: a group of types, or one type.
fn narrowed(kind: Option<&str>) -> Result<Options> {
    let mut options = Options::default();
    match kind {
        None => {}
        Some(kind) => match (Group::from_key(kind), NoteType::from_key(kind)) {
            (Some(group), _) => options.group = Some(group),
            (None, Some(kind)) => options.key = Some(kind.key().to_string()),
            (None, None) => {
                let groups: Vec<&str> = Group::ALL.iter().map(|group| group.key()).collect();
                bail!(
                    "there is no type `{kind}`. Narrow the search to a note type (concept, phenomenon, result, definition, paper, ...) or to one of: {}",
                    groups.join(", ")
                );
            }
        },
    }
    Ok(options)
}

/// The notes and planned pages whose names are closest to `name`, which is about to be the
/// name of a new note: one line for each, the closest first.
pub fn alike(vault: &Vault, an: &Analysis, name: &str) -> Vec<String> {
    let index = index(vault, an);
    index
        .alike(name, 12)
        .into_iter()
        .map(|(doc, _)| &index.docs[doc])
        .filter(|doc| matches!(doc.group, Group::Page | Group::Statement | Group::Paper | Group::Planned))
        // The page that is being written is planned under this very name.
        .filter(|doc| !(doc.group == Group::Planned && doc.title.eq_ignore_ascii_case(name)))
        .take(3)
        .map(|doc| match doc.group {
            Group::Planned => format!("{} (planned, not written)", doc.title),
            _ => format!("{} ({}): {}", doc.title, doc.kind.to_lowercase(), doc.file),
        })
        .collect()
}

pub fn run(cfg: &Config, vault: &Vault, an: &Analysis, query: &str, kind: Option<&str>, limit: usize, as_json: bool) -> Result<()> {
    let index = index(vault, an);
    let mut options = narrowed(kind)?;
    options.limit = limit;
    let found = index.search(query, &options);
    // What a page that is planned is going to be, and which hubs plan it.
    let planned = |title: &str| an.wanted.values().find(|wanted| wanted.name == title);
    let hubs = |title: &str| -> Vec<&str> {
        planned(title)
            .map(|wanted| wanted.listed_on.iter().map(|&hub| vault.notes[hub].title.as_str()).collect())
            .unwrap_or_default()
    };

    if as_json {
        let hits: Vec<_> = found
            .hits
            .iter()
            .map(|hit| {
                let doc = &index.docs[hit.doc];
                let mut entry = json!({
                    "title": doc.title,
                    "type": doc.key,
                    "kind": doc.kind,
                    "summary": doc.summary,
                    "aliases": doc.aliases,
                    "address": format!("{}{}", cfg.base_url, doc.address),
                    "score": (f64::from(hit.score) * 100.0).round() / 100.0,
                });
                if !doc.file.is_empty() {
                    entry["file"] = json!(doc.file);
                }
                if !hit.in_text.is_empty() {
                    entry["in_text"] = json!(hit.in_text);
                }
                if let Some(wanted) = planned(&doc.title).filter(|_| doc.key == PLANNED) {
                    entry["planned_type"] = json!(wanted.kind.key());
                    entry["planned_by"] = json!(hubs(&doc.title));
                }
                entry
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({ "query": query, "matches": found.total, "shown": hits }))?
        );
        return Ok(());
    }

    if found.hits.is_empty() {
        println!("Nothing matches `{query}`. Try fewer words, or `dlt wanted` for the pages that are planned.");
        return Ok(());
    }
    for (rank, hit) in found.hits.iter().enumerate() {
        let doc = &index.docs[hit.doc];
        let what = match doc.key.as_str() {
            PLANNED => {
                let kind = planned(&doc.title).map_or("page", |wanted| wanted.kind.key());
                format!("planned {kind}, not written")
            }
            FIGURE => "figure".to_string(),
            SITE => "page of the site".to_string(),
            _ => doc.kind.to_lowercase(),
        };
        println!("{:>2}. {} ({what})", rank + 1, doc.title);
        match doc.key.as_str() {
            PLANNED => println!(
                "    listed by {}: write it with `dlt new \"{}\"`",
                hubs(&doc.title).join(", "),
                doc.title
            ),
            FIGURE => println!(
                "    {}: show it with a `widget` block, id: {}",
                doc.file,
                doc.address.trim_start_matches("figures/").trim_end_matches('/')
            ),
            SITE => println!("    {}{}", cfg.base_url, doc.address),
            _ => println!("    {}", doc.file),
        }
        if !doc.aliases.is_empty() {
            println!("    also: {}", doc.aliases.join(", "));
        }
        if !doc.summary.is_empty() {
            println!("    {}", doc.summary);
        }
        if !hit.in_text.is_empty() {
            println!("    in its text: {}", hit.in_text.join(", "));
        }
    }
    if found.total > found.hits.len() {
        println!(
            "{} more match: see them with --limit {}.",
            found.total - found.hits.len(),
            found.total
        );
    }
    Ok(())
}
