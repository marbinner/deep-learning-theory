//! Writing the static site: one page per note, the special pages, and the machine-readable
//! files (raw Markdown, graph.json, llms.txt, search index).

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use include_dir::{Dir, include_dir};
use serde_json::{Value, json};

use crate::figures;
use crate::graphs;
use crate::page::{self, Ctx};
use dlt_core::analyze::{Analysis, prefix_for};
use dlt_core::config::Config;
use dlt_core::model::{LINK_PROPS, NoteType};
use dlt_core::vault::{LinkRef, Note, Vault};

static KATEX: Dir = include_dir!("$CARGO_MANIFEST_DIR/assets/katex");
const STYLE: &str = include_str!("../assets/style.css");
const SCRIPT: &str = include_str!("../assets/site.js");

/// Marks a directory as ours, so that a rebuild never deletes anything else.
const MARKER: &str = ".dlt-site";

/// Where the script looks for the WebAssembly module.
const MODULE: &str = "assets/dlt.wasm";

/// What every page adds to the address of the stylesheet, the script and the module: a number
/// that changes whenever one of the three does. A browser keeps such files for a while after
/// it has fetched them. A page that names the files it was written for is never shown with
/// those of an earlier build, which can leave it in pieces.
fn stamp_of(parts: &[&[u8]]) -> String {
    // FNV-1a over all the bytes: enough to tell two builds apart.
    let hash = parts
        .iter()
        .flat_map(|part| part.iter())
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{:010x}", hash & 0xff_ffff_ffff)
}

/// Writes the site. `module` is the WebAssembly module that redraws the figures; without it
/// they are shown as they were built, without controls.
pub fn build(cfg: &Config, vault: &Vault, an: &Analysis, out: &Path, module: Option<&[u8]>) -> Result<()> {
    prepare(out)?;
    let stamp = stamp_of(&[STYLE.as_bytes(), SCRIPT.as_bytes(), module.unwrap_or_default()]);
    let stamp = stamp.as_str();
    let write = |rel: &str, content: &[u8]| -> Result<()> {
        let path = out.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, content).with_context(|| format!("cannot write {}", path.display()))
    };

    write(MARKER, b"")?;
    write(".nojekyll", b"")?;
    write("assets/style.css", STYLE.as_bytes())?;
    write("assets/site.js", SCRIPT.as_bytes())?;
    if let Some(module) = module {
        write(MODULE, module)?;
    }
    fs::create_dir_all(out.join("assets/katex"))?;
    KATEX.extract(out.join("assets/katex")).context("cannot write the KaTeX assets")?;
    copy_dir(&vault.root.join("assets"), &out.join("assets/wiki"))?;

    for (i, note) in vault.notes.iter().enumerate() {
        let ctx = Ctx {
            cfg,
            vault,
            an,
            stamp,
            prefix: prefix_for(note),
        };
        let html = page::article(&ctx, i);
        if note.kind == NoteType::Home {
            write("index.html", html.as_bytes())?;
            write("home.md", note.raw.as_bytes())?;
        } else {
            write(&format!("wiki/{}/index.html", note.slug), html.as_bytes())?;
            write(&format!("wiki/{}.md", note.slug), note.raw.as_bytes())?;
            // A note keeps the addresses of its other names: a note that was renamed lists its
            // old name among them, and a link to the old address still arrives.
            for old in vault.old_slugs(note) {
                write(&format!("wiki/{old}/index.html"), page::moved(&note.title, &note.slug).as_bytes())?;
            }
        }
    }

    let one_up = Ctx {
        cfg,
        vault,
        an,
        stamp,
        prefix: "../",
    };
    write("all/index.html", page::all_pages(&one_up).as_bytes())?;
    write("graph/index.html", graphs::graph_page(&one_up).as_bytes())?;
    write("map/index.html", graphs::map_page(&one_up).as_bytes())?;
    // Every figure on a page of its own, as deep as the page of a note, and the list of them.
    let two_up = Ctx {
        cfg,
        vault,
        an,
        stamp,
        prefix: "../../",
    };
    let shown = figures::uses(&two_up);
    for figure in dlt_figures::all() {
        let uses = shown.get(figure.id).map_or(&[][..], Vec::as_slice);
        write(
            &format!("figures/{}/index.html", figure.id),
            figures::figure_page(&two_up, figure, uses).as_bytes(),
        )?;
    }
    write("figures/index.html", figures::figures_page(&one_up, &shown).as_bytes())?;
    write("wanted/index.html", page::wanted_pages(&one_up).as_bytes())?;
    write("research/index.html", page::research(&one_up).as_bytes())?;
    write("symbols/index.html", page::symbols(&one_up).as_bytes())?;
    write("bibliography/index.html", page::bibliography(&one_up).as_bytes())?;
    write("authors/index.html", page::authors(&one_up).as_bytes())?;
    write("bibliography.bib", page::bibtex_file(vault).as_bytes())?;

    // Cards: the previews shown on hover, one small file each, with links from the site root.
    let from_root = Ctx {
        cfg,
        vault,
        an,
        stamp,
        prefix: "",
    };
    for (i, note) in vault.notes.iter().enumerate() {
        if note.kind != NoteType::Home {
            write(&format!("cards/n/{}.html", note.slug), page::note_card(&from_root, i).as_bytes())?;
        }
    }
    for e in 0..an.notation.entries.len() {
        write(&format!("cards/s/{e}.html"), page::symbol_card(&from_root, e).as_bytes())?;
    }
    for wanted in an.wanted.values() {
        write(
            &format!("cards/w/{}.html", wanted.slug),
            page::wanted_card(&from_root, wanted).as_bytes(),
        )?;
    }
    // The 404 page is served at any depth, so its links must be absolute.
    let base = cfg.base_path();
    write(
        "404.html",
        page::not_found(&Ctx {
            cfg,
            vault,
            an,
            stamp,
            prefix: &base,
        })
        .as_bytes(),
    )?;

    write("search.json", serde_json::to_string(&search_index(vault, an))?.as_bytes())?;
    write("graph.json", serde_json::to_string_pretty(&graph(vault, an))?.as_bytes())?;
    write("llms.txt", llms_txt(cfg, vault, an).as_bytes())?;
    Ok(())
}

fn prepare(out: &Path) -> Result<()> {
    if out.exists() {
        let empty = fs::read_dir(out)?.next().is_none();
        if !empty && !out.join(MARKER).exists() {
            bail!(
                "refusing to overwrite {}: it is not empty and was not created by dlt",
                out.display()
            );
        }
        fs::remove_dir_all(out)?;
    }
    fs::create_dir_all(out)?;
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    if !from.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &to.join(&name))?;
        } else {
            fs::copy(entry.path(), to.join(&name))?;
        }
    }
    Ok(())
}

fn page_path(note: &Note) -> String {
    match note.kind {
        NoteType::Home => String::new(),
        _ => format!("wiki/{}/", note.slug),
    }
}

fn markdown_path(note: &Note) -> String {
    match note.kind {
        NoteType::Home => "home.md".to_string(),
        _ => format!("wiki/{}.md", note.slug),
    }
}

fn search_index(vault: &Vault, an: &Analysis) -> Value {
    let mut entries: Vec<Value> = vault
        .notes
        .iter()
        .filter(|note| note.kind != NoteType::Home)
        .map(|note| {
            let title = if note.kind == NoteType::Paper {
                format!("{}: {}", note.cite, note.title)
            } else {
                note.title.clone()
            };
            let kind = if note.kind.is_statement() {
                note.statement_label()
            } else {
                note.kind.label()
            };
            json!({ "t": title, "a": note.aliases, "s": note.summary, "u": page_path(note), "k": kind })
        })
        .collect();
    entries.extend(dlt_figures::all().iter().map(|figure| {
        json!({ "t": figure.title_text(), "a": [], "s": figure.about_text(), "u": format!("figures/{}/", figure.id), "k": figure.kind() })
    }));
    entries.extend(an.wanted.values().filter(|w| !w.listed_on.is_empty()).map(|w| {
        json!({ "t": w.name, "a": [], "s": w.gloss.clone().unwrap_or_default(), "u": format!("wanted/#{}", w.slug), "k": "Not written yet" })
    }));
    Value::Array(entries)
}

/// The whole wiki as a typed graph, for tools and language models.
pub fn graph(vault: &Vault, an: &Analysis) -> Value {
    let targets = |links: &[LinkRef]| -> Vec<String> {
        links
            .iter()
            .map(|l| match vault.resolve(&l.target) {
                Some(i) => vault.notes[i].name.clone(),
                None => l.target.clone(),
            })
            .collect()
    };
    let names = |ids: &[usize]| -> Vec<&str> { ids.iter().map(|&i| vault.notes[i].name.as_str()).collect() };
    let notes: Vec<Value> = vault
        .notes
        .iter()
        .enumerate()
        .map(|(i, note)| {
            let mut entry = json!({
                "name": note.name,
                "title": note.title,
                "type": note.kind.key(),
                "summary": note.summary,
                "aliases": note.aliases,
                "file": note.display_path,
                "page": page_path(note),
                "markdown": markdown_path(note),
                "links": names(&an.links[i]),
                "wanted_links": an.wanted_links[i],
                "linked_from": names(&an.backlinks[i]),
            });
            let fields = entry.as_object_mut().expect("object literal");
            if let Some(status) = &note.status {
                fields.insert("status".into(), json!(status));
            }
            if let Some(review) = &note.review {
                fields.insert("review".into(), json!(review));
            }
            for (p, prop) in LINK_PROPS.iter().enumerate() {
                if prop.on.contains(&note.kind) {
                    fields.insert(prop.key.into(), json!(targets(&note.links[p])));
                }
            }
            if note.kind.is_knowledge() || note.kind.is_statement() {
                fields.insert("cites".into(), json!(names(&an.cites[i])));
            }
            if note.kind.is_knowledge() {
                fields.insert("embeds".into(), json!(names(&an.embeds[i])));
            }
            if note.kind.is_statement() {
                fields.insert("label".into(), json!(note.statement_label()));
                fields.insert("provenance".into(), json!(note.provenance.as_deref().unwrap_or("published")));
                fields.insert("embedded_in".into(), json!(names(&an.embedded_in[i])));
                for (key, value) in [
                    ("rigor", &note.rigor),
                    ("kind", &note.result_kind),
                    ("locator", &note.locator),
                    ("author", &note.author),
                    ("date", &note.date),
                ] {
                    if let Some(value) = value {
                        fields.insert(key.into(), json!(value));
                    }
                }
            }
            if note.kind == NoteType::Paper {
                fields.insert("authors".into(), json!(note.authors));
                fields.insert("year".into(), json!(note.year));
                fields.insert("venue".into(), json!(note.venue));
                fields.insert("arxiv".into(), json!(note.arxiv));
                fields.insert("doi".into(), json!(note.doi));
                fields.insert("url".into(), json!(note.url));
            }
            entry
        })
        .collect();
    let wanted: Vec<Value> = an
        .wanted
        .values()
        .map(|w| {
            json!({
                "name": w.name,
                "description": w.gloss,
                "listed_on": names(&w.listed_on),
                "linked_from": names(&w.linked_from),
            })
        })
        .collect();
    let properties: Vec<Value> = LINK_PROPS
        .iter()
        .map(|prop| {
            json!({
                "property": prop.key,
                "label": prop.label,
                "inverse_label": prop.inverse,
                "declared_on": prop.on.iter().map(|t| t.key()).collect::<Vec<_>>(),
                "points_to": prop.targets.iter().map(|t| t.key()).collect::<Vec<_>>(),
            })
        })
        .collect();
    let relations: Vec<Value> = an
        .relations
        .iter()
        .map(|r| {
            json!({
                "from": vault.notes[r.from].name,
                "to": vault.notes[r.to].name,
                "property": LINK_PROPS[r.prop].key,
                "derived": r.derived,
            })
        })
        .collect();
    let names = |notes: &std::collections::BTreeSet<usize>| -> Vec<&str> { notes.iter().map(|&i| vault.notes[i].name.as_str()).collect() };
    let symbols: Vec<Value> = an
        .notation
        .entries
        .iter()
        .enumerate()
        .map(|(e, entry)| {
            json!({
                "symbol": entry.tex,
                "key": entry.key,
                "meaning": entry.meaning,
                "declared_in": vault.notes[entry.note].name,
                "wiki_wide": entry.global,
                "used_by": names(&an.notation.used_by[e]),
            })
        })
        .collect();
    let spellings: Vec<Value> = an
        .notation
        .spellings
        .iter()
        .map(|s| json!({ "unwanted": s.bad, "wanted": s.good, "reason": s.reason, "declared_in": vault.notes[s.note].name }))
        .collect();
    json!({
        "about": "Notes of the deep learning theory wiki and the typed links between them. Link lists hold note names. `link_properties` defines each typed link. `relations` lists every typed link between notes that exist; `derived` marks one read off the text of a statement and not declared in its front matter. `symbols` lists every declared symbol as LaTeX, with the note that declares it and the notes whose formulas use it; a symbol that is `wiki_wide` means the same on every page, any other holds for its note and the notes that build on it. `spellings` lists LaTeX spellings the wiki does not use. `wanted` lists pages that are planned but not written.",
        "schema_version": 3,
        "link_properties": properties,
        "notes": notes,
        "relations": relations,
        "symbols": symbols,
        "spellings": spellings,
        "wanted": wanted,
    })
}

/// Index for language models, following the llms.txt convention.
fn llms_txt(cfg: &Config, vault: &Vault, an: &Analysis) -> String {
    let base = &cfg.base_url;
    let mut out = format!("# {}\n\n> {}\n\n", cfg.title, cfg.tagline);
    out.push_str(
        "Every page is available as Markdown with YAML front matter at the addresses below. \
         Wikilinks such as [[Double descent]] name other pages by file name. \
         Definitions, assumptions, results and conjectures are notes of their own, one statement each, \
         with their source and their relations to other statements in the front matter. \
         The `review` property says how far a page has been checked: stub, draft (unverified), source-checked, \
         independently-checked or expert-reviewed. `provenance: original` marks work first published here, which is not peer reviewed. \
         Formulas are standard LaTeX. Every symbol is declared: wiki-wide symbols in the notation notes, the others in a \
         `[!notation]` block of the note that introduces them.\n\n",
    );
    out.push_str("## Machine-readable data\n\n");
    out.push_str(&format!(
        "- [bibliography.bib]({base}bibliography.bib): every cited paper as a BibTeX entry, under the citation key that the wiki uses\n"
    ));
    out.push_str(&format!(
        "- [graph.json]({base}graph.json): every note with its type, summary, status and typed links, every relation between statements, every declared symbol, and the list of planned pages\n"
    ));
    if !cfg.repo_url.is_empty() {
        out.push_str(&format!(
            "- [Repository]({}): the vault under `{}/`, the contribution rules in AGENTS.md, and the `dlt check` linter\n",
            cfg.repo_url, cfg.vault
        ));
    }
    for kind in NoteType::ALL {
        let mut notes: Vec<&Note> = vault.notes.iter().filter(|note| note.kind == kind).collect();
        if notes.is_empty() {
            continue;
        }
        notes.sort_by_key(|note| note.title.to_lowercase());
        out.push_str(&format!("\n## {}\n\n", kind.plural()));
        for note in notes {
            out.push_str(&format!("- [{}]({base}{}): {}\n", note.title, markdown_path(note), note.summary));
        }
    }
    let planned = an.wanted.values().filter(|w| !w.listed_on.is_empty()).count();
    out.push_str(&format!(
        "\n## Planned pages\n\n{planned} pages are planned but not written; see `wanted` in graph.json.\n"
    ));
    out
}
