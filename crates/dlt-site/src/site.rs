//! Writing the static site: one page per note, the special pages, and the machine-readable
//! files (raw Markdown, graph.json, llms.txt, search index).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use include_dir::{Dir, include_dir};
use serde_json::{Value, json};

use crate::catalogue;
use crate::conditions;
use crate::figures;
use crate::graphs;
use crate::history::{Change, History, Moment};
use crate::page::{self, Ctx};
use crate::pictures;
use crate::search::{self, page_path};
use dlt_core::analyze::{Analysis, prefix_for};
use dlt_core::config::{Config, built_pages};
use dlt_core::model::{Axis, FAMILIES, LINK_PROPS, NoteType};
use dlt_core::vault::{LinkRef, Note, Vault, slugify};
use dlt_search::{Entry, Index};

/// Where KaTeX's stylesheet is on the site.
const KATEX_CSS: &str = "assets/katex/katex.min.css";
static KATEX: Dir = include_dir!("$CARGO_MANIFEST_DIR/assets/katex");
const STYLE: &str = include_str!("../assets/style.css");
const SCRIPT: &str = include_str!("../assets/site.js");

/// The icon of the site, as a drawing and at the sizes that browsers and phones ask for, and
/// the picture that a link to the site is shown with.
const ICON: &str = include_str!("../assets/icon.svg");
const ICON_PNG: [(&str, &[u8]); 4] = [
    ("assets/icon-32.png", include_bytes!("../assets/icon-32.png")),
    ("assets/icon-180.png", include_bytes!("../assets/icon-180.png")),
    ("assets/icon-192.png", include_bytes!("../assets/icon-192.png")),
    ("assets/icon-512.png", include_bytes!("../assets/icon-512.png")),
];
const CARD: &[u8] = include_bytes!("../assets/card.png");

/// Marks a directory as ours, so that a rebuild never deletes anything else.
const MARKER: &str = ".dlt-site";

/// Where the script looks for the WebAssembly module.
const MODULE: &str = "assets/dlt.wasm";

/// What a page adds to the address of a file that it loads: a number that changes whenever the
/// file does. A browser keeps such files for a while after it has fetched them. A page that
/// names the files it was written for is never shown with those of an earlier build, which can
/// leave it in pieces.
///
/// Every page loads the stylesheets, the script and the module, and has the stamp of them all.
/// It has no stamp of what changes with every note, as the index of the search and the graph
/// do: a page is then the same file from one build to the next until what it shows changes,
/// and the site can be published by sending only the files that changed.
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

/// KaTeX's stylesheet with the names that its classes have in the formulas of the site.
fn katex_css() -> String {
    let css = KATEX.get_file("katex.min.css").and_then(|file| file.contents_utf8());
    dlt_core::math::lean_css(css.expect("the stylesheet of KaTeX is among its files"))
}

/// Writes the site. `module` is the WebAssembly module that redraws the figures; without it
/// they are shown as they were built, without controls.
pub fn build(cfg: &Config, vault: &Vault, an: &Analysis, out: &Path, module: Option<&[u8]>) -> Result<()> {
    prepare(out)?;
    // What the search looks through: as the index that the reader's browser is handed, and as
    // a list for a program that searches in its own way.
    let found = search::entries(vault, an);
    let found_list = serde_json::to_string(&search_list(&found))?;
    let index = Index::build(found).to_text();
    // The graph of all pages, laid out once: its page explores it from two files, and the
    // front page shows it small.
    let whole = graphs::Whole::of(vault, an);
    let (numbers, names) = (whole.graph.to_bytes(), whole.graph.names());
    let formulas = katex_css();
    let stamp = stamp_of(&[STYLE.as_bytes(), formulas.as_bytes(), SCRIPT.as_bytes(), module.unwrap_or_default()]);
    let stamp = stamp.as_str();
    // The page of the graph loads the two files of the graph, and has their stamp.
    let graph_stamp = stamp_of(&[&numbers, names.as_bytes()]);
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
    write("assets/icon.svg", ICON.as_bytes())?;
    for (path, bytes) in ICON_PNG {
        write(path, bytes)?;
    }
    write("assets/card.png", CARD)?;
    write("site.webmanifest", manifest(cfg).as_bytes())?;
    let history = History::read(cfg);
    let history = &history;
    fs::create_dir_all(out.join("assets/katex"))?;
    KATEX.extract(out.join("assets/katex")).context("cannot write the KaTeX assets")?;
    write(KATEX_CSS, formulas.as_bytes())?;
    copy_dir(&vault.root.join("assets"), &out.join("assets/wiki"))?;

    let cache = page::Cache::default();
    // The page of a note, its Markdown and its pack depend on the vault and on no other page,
    // so the notes are shared out among the cores of the machine.
    let pages = dlt_core::parallel::map(vault.notes.len(), |i| -> Result<()> {
        let note = &vault.notes[i];
        let ctx = Ctx {
            cfg,
            vault,
            an,
            stamp,
            history,
            graph: &whole,
            cache: &cache,
            prefix: prefix_for(note),
        };
        let html = page::article(&ctx, i);
        if note.kind == NoteType::Home {
            write("index.html", html.as_bytes())?;
            write("home.md", note.raw.as_bytes())?;
        } else {
            write(&format!("wiki/{}/index.html", note.slug), html.as_bytes())?;
            write(&format!("wiki/{}.md", note.slug), note.raw.as_bytes())?;
            if crate::pack::has_pack(note) {
                write(
                    &crate::pack::path(note),
                    crate::pack::pack(cfg, vault, an, ctx.topics(), i).as_bytes(),
                )?;
            }
            // A note keeps the addresses of its other names: a note that was renamed lists its
            // old name among them, and a link to the old address still arrives.
            for old in vault.old_slugs(note) {
                write(
                    &format!("wiki/{old}/index.html"),
                    page::moved(cfg, &note.title, &note.slug).as_bytes(),
                )?;
            }
        }
        Ok(())
    });
    pages.into_iter().collect::<Result<()>>()?;

    let one_up = Ctx {
        cfg,
        vault,
        an,
        stamp,
        history,
        graph: &whole,
        cache: &cache,
        prefix: "../",
    };
    write("all/index.html", page::all_pages(&one_up).as_bytes())?;
    write("graph/index.html", graphs::graph_page(&one_up, &graph_stamp).as_bytes())?;
    write("graph/graph.bin", &numbers)?;
    write("graph/names.txt", names.as_bytes())?;
    write("graph/sketch.svg", graphs::sketch_file(&whole.graph).as_bytes())?;
    // Every figure on a page of its own, as deep as the page of a note, and the list of them.
    let two_up = Ctx {
        cfg,
        vault,
        an,
        stamp,
        history,
        graph: &whole,
        cache: &cache,
        prefix: "../../",
    };
    let shown = figures::uses(&two_up);
    // Each figure as a file too, for whoever links to a page or looks for a picture.
    let all = dlt_figures::all();
    dlt_core::parallel::map(all.len(), |k| write(&pictures::path(all[k]), &pictures::png(cfg, all[k])?))
        .into_iter()
        .collect::<Result<()>>()?;
    for figure in all {
        let uses = shown.get(figure.id).map_or(&[][..], Vec::as_slice);
        write(
            &format!("figures/{}/index.html", figure.id),
            figures::figure_page(&two_up, figure, uses).as_bytes(),
        )?;
    }
    write("figures/index.html", figures::figures_page(&one_up, &shown).as_bytes())?;
    for (kind, notes) in page::pages_by_kind(vault) {
        write(
            &format!("all/{}/index.html", kind.key()),
            page::all_of_kind(&two_up, kind, &notes).as_bytes(),
        )?;
    }
    write("wanted/index.html", page::wanted_pages(&one_up).as_bytes())?;
    write("checking/index.html", page::checking(&one_up).as_bytes())?;
    write("known/index.html", page::known(&one_up).as_bytes())?;
    // The conditions that statements hold under: the parts of a setup, and a page for each.
    write("conditions/index.html", conditions::index_page(&one_up).as_bytes())?;
    for axis in Axis::ALL {
        write(
            &format!("{}index.html", conditions::axis_path(axis)),
            conditions::axis_page(&two_up, axis).as_bytes(),
        )?;
    }
    // The catalogue: the families, and a table for each.
    write("catalogue/index.html", catalogue::index_page(&one_up).as_bytes())?;
    for family in &FAMILIES {
        write(
            &format!("{}index.html", catalogue::family_path(family)),
            catalogue::family_page(&two_up, family).as_bytes(),
        )?;
    }
    // What is open is on the hub that lists the open problems. A wiki without such a hub has
    // a page for it, and one with it keeps the address, which leads to the hub.
    let open_hub = vault.hub_of(NoteType::OpenProblem);
    match open_hub {
        Some(hub) => write("open/index.html", page::open_moved(&one_up, hub).as_bytes())?,
        None => write("open/index.html", page::open(&one_up).as_bytes())?,
    }
    write("recent/index.html", page::recent(&one_up).as_bytes())?;
    write("research/index.html", page::research(&one_up).as_bytes())?;
    for line in crate::research::lines(vault, history) {
        write(
            &format!("research/{}/index.html", vault.notes[line.topic].slug),
            page::research_line(&two_up, &line).as_bytes(),
        )?;
    }
    write("search/index.html", page::search(&one_up).as_bytes())?;
    write("symbols/index.html", page::symbols(&one_up).as_bytes())?;
    write("bibliography/index.html", page::bibliography(&one_up).as_bytes())?;
    let authors = dlt_core::bib::authors(vault);
    write("authors/index.html", page::authors(&one_up, &authors).as_bytes())?;
    for (letter, _, _) in page::author_pages(&authors) {
        write(
            &format!("authors/{letter}/index.html"),
            page::authors_of_letter(&two_up, &authors, &letter).as_bytes(),
        )?;
    }
    write("bibliography.bib", page::bibtex_file(vault).as_bytes())?;

    // Cards: the previews shown on hover, one small file each, with links from the site root.
    let from_root = Ctx {
        cfg,
        vault,
        an,
        stamp,
        history,
        graph: &whole,
        cache: &cache,
        prefix: "",
    };
    for (i, note) in vault.notes.iter().enumerate() {
        if note.kind != NoteType::Home {
            write(&format!("cards/n/{}.html", note.slug), page::note_card(&from_root, i).as_bytes())?;
        }
    }
    for e in 0..an.notation.entries.len() {
        write(
            &format!("cards/s/{}.html", an.notation.entries[e].tag),
            page::symbol_card(&from_root, e).as_bytes(),
        )?;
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
            history,
            graph: &whole,
            cache: &cache,
            prefix: &base,
        })
        .as_bytes(),
    )?;

    write("search.json", found_list.as_bytes())?;
    write("search-index.txt", index.as_bytes())?;
    if !cfg.base_url.is_empty() {
        write("opensearch.xml", opensearch(cfg).as_bytes())?;
    }
    // The graph is read by programs: it is written without the spaces that only a reader needs.
    write("graph.json", serde_json::to_string(&graph(vault, an))?.as_bytes())?;
    write("llms.txt", llms_txt(cfg, vault, an).as_bytes())?;
    let front = crate::front::front(vault, an);
    write("open.md", open_md(cfg, vault, &front).as_bytes())?;
    write("open.json", serde_json::to_string(&front.json(cfg, vault))?.as_bytes())?;
    write("research.md", research_md(cfg, vault, history).as_bytes())?;
    write("symbols.md", symbols_md(cfg, vault, an).as_bytes())?;
    for kind in NoteType::ALL {
        if let Some(index) = llms_kind(cfg, vault, kind) {
            write(&llms_kind_path(kind), index.as_bytes())?;
        }
    }
    write("llms-full.txt", llms_full(cfg, vault).as_bytes())?;
    write("feed.xml", feed(cfg, vault, history).as_bytes())?;
    write("sitemap.xml", sitemap(cfg, vault, an, history, authors.iter()).as_bytes())?;
    write("robots.txt", robots(cfg).as_bytes())?;
    Ok(())
}

/// The most that the host publishes: GitHub Pages refuses a site of more than 1 GB.
pub const SITE_MOST: u64 = 1 << 30;

/// What a built site weighs: its files and their bytes in all, and by what the files are.
pub struct Weight {
    pub files: u64,
    pub bytes: u64,
    /// What the files are, with the number and the bytes of each kind, heaviest first.
    pub parts: Vec<(&'static str, u64, u64)>,
}

/// Weighs the site in `out`. The site grows with every note, and its host has a limit, so a
/// build says what it wrote and which kind of file takes the room.
pub fn weigh(out: &Path) -> Result<Weight> {
    fn kind(rel: &str) -> &'static str {
        if rel.starts_with("cards/") {
            "previews shown on hover"
        } else if rel.ends_with(".pack.md") {
            "pages with what they depend on, as Markdown"
        } else if rel.ends_with(".md") {
            "notes as Markdown"
        } else if rel.starts_with("wiki/") && rel.ends_with(".html") {
            "pages of notes"
        } else if rel.ends_with(".html") {
            "pages of the site itself"
        } else if rel.starts_with("assets/") {
            "styles, scripts, fonts and images"
        } else {
            "data for programs and the search"
        }
    }
    fn walk(root: &Path, dir: &Path, parts: &mut BTreeMap<&'static str, (u64, u64)>) -> Result<()> {
        for entry in fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                walk(root, &path, parts)?;
            } else {
                let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                let part = parts.entry(kind(&rel)).or_default();
                part.0 += 1;
                part.1 += entry.metadata()?.len();
            }
        }
        Ok(())
    }
    let mut parts = BTreeMap::new();
    walk(out, out, &mut parts)?;
    let mut parts: Vec<(&'static str, u64, u64)> = parts.into_iter().map(|(kind, (files, bytes))| (kind, files, bytes)).collect();
    parts.sort_by_key(|&(kind, _, bytes)| (std::cmp::Reverse(bytes), kind));
    Ok(Weight {
        files: parts.iter().map(|part| part.1).sum(),
        bytes: parts.iter().map(|part| part.2).sum(),
        parts,
    })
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

fn markdown_path(note: &Note) -> String {
    match note.kind {
        NoteType::Home => "home.md".to_string(),
        _ => format!("wiki/{}.md", note.slug),
    }
}

/// Everything that can be found, for a program: what names it, what it is, and where it is.
fn search_list(entries: &[Entry]) -> Value {
    Value::Array(
        entries
            .iter()
            .map(|entry| {
                let mut listed = json!({
                    "title": entry.title,
                    "type": entry.key,
                    "kind": entry.kind,
                    "aliases": entry.aliases,
                    "summary": entry.summary,
                    "address": entry.address,
                });
                if !entry.file.is_empty() {
                    listed["file"] = json!(entry.file);
                }
                listed
            })
            .collect(),
    )
}

/// What lets a browser offer the search of the site from its address bar.
fn opensearch(cfg: &Config) -> String {
    let escape = |text: &str| {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <OpenSearchDescription xmlns=\"http://a9.com/-/spec/opensearch/1.1/\">\n\
         <ShortName>{title}</ShortName>\n\
         <Description>Search {title}</Description>\n\
         <InputEncoding>UTF-8</InputEncoding>\n\
         <Image width=\"32\" height=\"32\" type=\"image/png\">{base}assets/icon-32.png</Image>\n\
         <Url type=\"text/html\" template=\"{base}search/?q={{searchTerms}}\"/>\n\
         </OpenSearchDescription>\n",
        title = escape(&cfg.title),
        base = escape(&cfg.base_url),
    )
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
                    (
                        "kind",
                        if note.kind == NoteType::Definition {
                            &note.definition_kind
                        } else {
                            &note.result_kind
                        },
                    ),
                    ("locator", &note.locator),
                    ("author", &note.author),
                    ("date", &note.date),
                ] {
                    if let Some(value) = value {
                        fields.insert(key.into(), json!(value));
                    }
                }
                // The part of the setup that a condition restricts, and the parts that a
                // result does not depend on or that its source does not report.
                for (key, axes) in [
                    ("axis", &note.axes),
                    ("independent_of", &note.independent_of),
                    ("unreported", &note.unreported),
                ] {
                    if !axes.is_empty() {
                        fields.insert(key.into(), json!(axes.iter().map(|axis| axis.key()).collect::<Vec<_>>()));
                    }
                }
                // An entry of the catalogue: its family, and the values it gives the
                // properties of the family.
                if let Some(family) = note.family {
                    fields.insert("family".into(), json!(family.key));
                    let values: serde_json::Map<String, Value> = family
                        .props()
                        .zip(&note.values)
                        .filter_map(|(prop, datum)| datum.as_ref().map(|datum| (prop.key.to_string(), datum.json(vault))))
                        .collect();
                    fields.insert("properties".into(), Value::Object(values));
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
                "type": w.kind.key(),
                "family": w.family,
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
        "about": "Notes of the deep learning theory wiki and the typed links between them. Link lists hold note names. `link_properties` defines each typed link. `relations` lists every typed link between notes that exist; `derived` marks one read off the text of a statement, or off a property of an entry of the catalogue that names another entry, and not declared in its front matter. A definition with a `family` is an entry of the catalogue, and `properties` holds what it gives the properties of its family. `symbols` lists every declared symbol as LaTeX, with the note that declares it and the notes whose formulas use it; a symbol that is `wiki_wide` means the same on every page, any other holds for its note and the notes that build on it. `spellings` lists LaTeX spellings the wiki does not use. `wanted` lists pages that are planned but not written.",
        "schema_version": 3,
        "link_properties": properties,
        "notes": notes,
        "relations": relations,
        "symbols": symbols,
        "spellings": spellings,
        "wanted": wanted,
    })
}

/// The text of an XML document: the five characters that XML reserves, escaped.
fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// The pages of the site that search engines should list, each with the moment at which what it
/// shows was last changed: to the second, so that a page changed twice in a day is fetched
/// again after the second change. Search engines go by these moments only as long as they hold,
/// so a page has the change of what it shows, and one whose changes nothing records has none.
fn sitemap<'a>(
    cfg: &Config,
    vault: &Vault,
    an: &Analysis,
    history: &History,
    authors: impl Iterator<Item = &'a dlt_core::bib::Author>,
) -> String {
    let base = &cfg.base_url;
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:image=\"http://www.google.com/schemas/sitemap-image/1.1\">\n",
    );
    let mut entry = |path: &str, changed: Option<i64>, picture: Option<&dlt_figures::Figure>| {
        out.push_str(&format!("  <url><loc>{}</loc>", xml(&format!("{base}{path}"))));
        if let Some(time) = changed {
            out.push_str(&format!("<lastmod>{}</lastmod>", Moment::of(time).iso()));
        }
        if let Some(figure) = picture {
            let address = xml(&format!("{base}{}", pictures::path(figure)));
            out.push_str(&format!("<image:image><image:loc>{address}</image:loc></image:image>"));
        }
        out.push_str("</url>\n");
    };
    // The last change of any note that a list holds.
    let newest = |holds: &dyn Fn(&Note) -> bool| -> Option<i64> {
        let listed = vault.notes.iter().filter(|note| holds(note));
        listed
            .filter_map(|note| history.last_change(&note.display_path))
            .map(|commit| commit.time)
            .max()
    };
    let any = history.commits.first().map(|commit| commit.time);
    // Each type and initial gets a directory only if it has entries, even if none has a date.
    let mut directories = BTreeMap::<String, Option<i64>>::new();
    let mut include = |path: String, changed: Option<i64>| {
        let last = directories.entry(path).or_default();
        *last = (*last).max(changed);
    };
    let edited = |note: &Note| history.last_change(&note.display_path).map(|commit| commit.time);
    for (i, note) in vault.notes.iter().enumerate() {
        let changed = page::changed(vault, an, history, i);
        if note.kind != NoteType::Home {
            include(format!("all/{}/", note.kind.key()), edited(note));
        }
        match note.kind {
            NoteType::Home => entry("", changed.or(any), None),
            _ if page::is_listed(note) => entry(&page_path(note), changed, None),
            _ => {}
        }
    }
    for page in built_pages(vault.hub_of(NoteType::OpenProblem).is_some()) {
        if page::UNLISTED.contains(&page.path) {
            continue;
        }
        let changed = match page.key {
            "bibliography" | "authors" => newest(&|note| note.kind == NoteType::Paper),
            "catalogue" => newest(&|note| note.family.is_some()),
            "research" => newest(&Note::is_original),
            "figures" => None,
            _ => any,
        };
        entry(page.path, changed, None);
    }
    for author in authors {
        let changed = author.papers.iter().filter_map(|&i| edited(&vault.notes[i])).max();
        include(format!("authors/{}/", author.name.index_page()), changed);
    }
    for (path, changed) in directories {
        entry(&path, changed, None);
    }
    for axis in Axis::ALL {
        entry(&conditions::axis_path(axis), newest(&|note| note.kind.is_statement()), None);
    }
    for line in crate::research::lines(vault, history) {
        let changed = line
            .statements()
            .filter_map(|i| history.last_change(&vault.notes[i].display_path))
            .map(|commit| commit.time)
            .max();
        entry(&format!("research/{}/", vault.notes[line.topic].slug), changed, None);
    }
    for family in &FAMILIES {
        let entries = newest(&|note| note.family.is_some_and(|of| of.key == family.key));
        entry(&catalogue::family_path(family), entries, None);
    }
    for figure in dlt_figures::all() {
        entry(&format!("figures/{}/", figure.id), None, Some(figure));
    }
    out.push_str("</urlset>\n");
    out
}

/// The crawlers of search engines that show people a list of pages to open.
const SEARCH_ENGINES: [&str; 8] = [
    "Googlebot",
    "Bingbot",
    "DuckDuckBot",
    "Applebot",
    "YandexBot",
    "SeznamBot",
    "Yeti",
    "Baiduspider",
];

/// What the site has beside its pages and says the same: the pages as Markdown, the previews
/// shown on hover, and the files that the search reads.
const COPIES: [&str; 6] = ["*.md$", "cards/", "llms/", "llms-full.txt", "search-index.txt", "search.json"];

/// What a crawler may fetch, and where the sitemap is. A crawler reads this file at the root of
/// a host only: it takes effect when the site has a host of its own.
///
/// Every page is there three times: as the page, as its Markdown, and as its Markdown with
/// everything it depends on. The files are for programs and language models, which may fetch
/// all of it. A search engine that reads them spends two thirds of its visits on copies, and may
/// list a copy in place of the page: the crawlers of search engines are sent to the pages.
fn robots(cfg: &Config) -> String {
    let root = cfg.base_path();
    let mut out = String::from("# The pages, for search engines. The same text as Markdown is for programs: see llms.txt.\n");
    for name in SEARCH_ENGINES {
        out.push_str(&format!("User-agent: {name}\n"));
    }
    for copy in COPIES {
        out.push_str(&format!("Disallow: {root}{copy}\n"));
    }
    out.push_str("Allow: /\n\nUser-agent: *\nAllow: /\n");
    if !cfg.base_url.is_empty() {
        out.push_str(&format!("\nSitemap: {}sitemap.xml\n", cfg.base_url));
    }
    out
}

/// What a phone or a browser shows when the site is kept as an application.
fn manifest(cfg: &Config) -> String {
    serde_json::to_string_pretty(&json!({
        "name": cfg.title,
        "short_name": cfg.title,
        "description": cfg.tagline,
        "start_url": "./",
        "display": "minimal-ui",
        "background_color": "#ffffff",
        "theme_color": "#202122",
        "icons": [
            { "src": "assets/icon-192.png", "sizes": "192x192", "type": "image/png" },
            { "src": "assets/icon-512.png", "sizes": "512x512", "type": "image/png" },
            { "src": "assets/icon.svg", "sizes": "any", "type": "image/svg+xml" },
        ],
    }))
    .unwrap_or_default()
}

/// The newest changes as an Atom feed: one entry for each commit, naming the pages it touched.
fn feed(cfg: &Config, vault: &Vault, history: &History) -> String {
    const ENTRIES: usize = 50;
    let base = &cfg.base_url;
    let by_path: std::collections::HashMap<&str, &Note> = vault.notes.iter().map(|note| (note.display_path.as_str(), note)).collect();
    let updated = history
        .commits
        .first()
        .map_or_else(|| Moment::of(0).iso(), |commit| Moment::of(commit.time).iso());
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n  <title>{}: recent changes</title>\n  <subtitle>{}</subtitle>\n  <id>{base}recent/</id>\n  <link href=\"{base}recent/\"/>\n  <link rel=\"self\" href=\"{base}feed.xml\"/>\n  <updated>{updated}</updated>\n",
        xml(&cfg.title),
        xml(&cfg.tagline),
        base = xml(base),
    );
    for commit in history.commits.iter().take(ENTRIES) {
        let when = Moment::of(commit.time).iso();
        let address = if cfg.repo_url.is_empty() {
            format!("{base}recent/")
        } else {
            format!("{}/commit/{}", cfg.repo_url, commit.id)
        };
        // The pages of the commit, as a list with a link for each page that still exists.
        let mut pages = String::from("<ul>");
        for (path, change) in &commit.files {
            let what = match change {
                Change::Added => "new",
                Change::Edited => "edited",
                Change::Removed => "removed",
                Change::Renamed(_) => "renamed",
            };
            let name = path.rsplit('/').next().unwrap_or(path).trim_end_matches(".md");
            match by_path.get(path.as_str()) {
                Some(note) if note.kind == NoteType::Home => {
                    pages.push_str(&format!("<li><a href=\"{}\">Front page</a> ({what})</li>", xml(base)))
                }
                Some(note) => pages.push_str(&format!(
                    "<li><a href=\"{}\">{}</a> ({what})</li>",
                    xml(&format!("{base}{}", page_path(note))),
                    xml(&note.title)
                )),
                None => pages.push_str(&format!("<li>{} ({what})</li>", xml(name))),
            }
        }
        pages.push_str("</ul>");
        out.push_str(&format!(
            "  <entry>\n    <title>{}</title>\n    <id>{}</id>\n    <link href=\"{}\"/>\n    <updated>{when}</updated>\n    <author><name>{}</name></author>\n    <content type=\"html\">{}</content>\n  </entry>\n",
            xml(&commit.subject),
            xml(&address),
            xml(&address),
            xml(&commit.author),
            xml(&pages),
        ));
    }
    out.push_str("</feed>\n");
    out
}

/// The whole wiki as one text file, for a language model that reads it in one piece: every
/// note as it is in the vault, front matter included, under its title and its address.
fn llms_full(cfg: &Config, vault: &Vault) -> String {
    let base = &cfg.base_url;
    let mut out = format!(
        "# {}\n\n> {}\n\nThis file holds every page of the wiki as Markdown with YAML front matter, one after the other. \
         [[Name]] links to the page of that name. The index of the pages, with one line for each, is {base}llms.txt.\n",
        cfg.title, cfg.tagline
    );
    for kind in NoteType::ALL {
        let mut notes: Vec<&Note> = vault.notes.iter().filter(|note| note.kind == kind).collect();
        notes.sort_by_key(|note| note.title.to_lowercase());
        for note in notes {
            out.push_str(&format!(
                "\n\n----------\n\n# {}\n\nPage: {base}{}\nMarkdown: {base}{}\nType: {}\n\n{}\n",
                note.title,
                page_path(note),
                markdown_path(note),
                note.kind.label(),
                note.raw.trim()
            ));
        }
    }
    out
}

/// How many notes of one kind `llms.txt` lists itself. Beyond that the kind has an index of its
/// own: a language model's tools read a page of about a hundred kilobytes, and `llms.txt` keeps
/// to that.
const LLMS_INLINE: usize = 200;

/// Where the index of the notes of one kind is, as `llms/results.txt`.
fn llms_kind_path(kind: NoteType) -> String {
    format!("llms/{}.txt", slugify(kind.plural()))
}

/// The index of the notes of one kind, for a kind with more than [`LLMS_INLINE`] notes: one
/// line each, with its summary, and for a statement the paper it is taken from.
fn llms_kind(cfg: &Config, vault: &Vault, kind: NoteType) -> Option<String> {
    let base = &cfg.base_url;
    let mut notes: Vec<&Note> = vault.notes.iter().filter(|note| note.kind == kind).collect();
    if notes.len() <= LLMS_INLINE {
        return None;
    }
    notes.sort_by_key(|note| note.title.to_lowercase());
    let mut out = format!(
        "# {}: {}\n\n> {} {} of the wiki, one line each with its summary. Each address is the note as Markdown with YAML front matter. \
         The index of the whole wiki is {base}llms.txt.\n\n",
        cfg.title,
        kind.plural(),
        notes.len(),
        kind.plural().to_lowercase()
    );
    for note in notes {
        out.push_str(&format!("- [{}]({base}{}): {}\n", note.title, markdown_path(note), note.summary));
    }
    Some(out)
}

/// The symbols that single notes declare, by note, as one Markdown file: what a writer looks
/// through to see which letter other notes use for a quantity, and what a program reads. The
/// formulas stay as they are written, so the file grows by a line for a symbol.
fn symbols_md(cfg: &Config, vault: &Vault, an: &Analysis) -> String {
    let notation = &an.notation;
    let mut notes: Vec<usize> = (0..vault.notes.len()).filter(|&i| !notation.local[i].is_empty()).collect();
    notes.sort_by_key(|&i| vault.notes[i].title.to_lowercase());
    let mut out = format!(
        "# Symbols of single notes\n\nThe symbols that single notes of {} declare, by note. Each holds for the note that declares it \
         and for the notes that build on it. The symbols that mean the same on every page are declared in the notes of the folder \
         `notation/`, and the page \"Symbol index\" lists them.\n",
        cfg.title
    );
    for i in notes {
        let note = &vault.notes[i];
        out.push_str(&format!("\n## {}\n\n", note.title));
        for &e in &notation.local[i] {
            let entry = &notation.entries[e];
            out.push_str(&format!("- ${}$ — {}\n", entry.tex, entry.meaning.trim()));
        }
    }
    out
}

/// The original research as one Markdown file, for a language model that continues a line of
/// work: each line with its question, then its results in the order in which they were written,
/// its conjectures and its setups, every one linked as Markdown.
fn research_md(cfg: &Config, vault: &Vault, history: &History) -> String {
    let base = &cfg.base_url;
    let notes = &vault.notes;
    let lines = crate::research::lines(vault, history);
    let link = |i: usize| format!("[{}]({base}{})", notes[i].title, markdown_path(&notes[i]));
    let entry = |i: usize| {
        let note = &notes[i];
        let mut words: Vec<String> = vec![note.statement_label().to_lowercase()];
        words.extend(note.author.clone());
        words.extend(note.date.clone());
        if let Some(experiment) = &note.experiment {
            words.push(format!("runs again as the experiment `{experiment}`"));
        }
        format!("{} — {} ({})", link(i), note.summary.trim(), words.join(", "))
    };
    let mut out = format!(
        "# Original research in {}\n\nDefinitions, conjectures, proofs, derivations and experiments first published in this wiki, \
         by the question they work on. Nothing here has been peer reviewed: a draft has been checked by nobody but its author. \
         A line of work is the open problem that its statements are about, or else the article. The same as pages is at \
         {base}research/, and what is open is in {base}open.md.\n",
        cfg.title
    );
    for line in &lines {
        let topic = &notes[line.topic];
        out.push_str(&format!(
            "\n## {}\n\n{}: {} — {}\n",
            topic.title,
            topic.kind.label(),
            link(line.topic),
            topic.summary.trim()
        ));
        if !line.results.is_empty() {
            out.push_str("\nResults, the oldest first:\n\n");
            for (k, &i) in line.results.iter().enumerate() {
                out.push_str(&format!("{}. {}\n", k + 1, entry(i)));
            }
        }
        for (title, list) in [("Conjectures", &line.conjectures), ("Setups", &line.setups)] {
            if !list.is_empty() {
                out.push_str(&format!("\n{title}:\n\n"));
                for &i in list {
                    out.push_str(&format!("- {}\n", entry(i)));
                }
            }
        }
    }
    out
}

/// What is open, as one Markdown file for a language model that does research: the open
/// problems, the open conjectures with what bears on each, and those that are settled. Every
/// page it names is linked as Markdown, and each conjecture also by its pack, the file with
/// what it rests on. The page "Open problems" links to it.
fn open_md(cfg: &Config, vault: &Vault, front: &crate::front::Front) -> String {
    use crate::front::{self, Conjecture};
    let base = &cfg.base_url;
    let notes = &vault.notes;
    let link = |i: usize| format!("[{}]({base}{})", notes[i].title, markdown_path(&notes[i]));
    let links = |list: &[usize]| list.iter().map(|&i| link(i)).collect::<Vec<_>>().join("; ");
    // A statement that bears on a conjecture, with how it is known and whether it is the wiki's
    // own work: a reader weighs a proof of the literature and an original one differently.
    let bearing = |i: usize| {
        let note = &notes[i];
        let mut how: Vec<&str> = note.rigor.iter().map(String::as_str).collect();
        if note.is_original() {
            how.push("first published in this wiki, not peer reviewed");
        }
        if how.is_empty() {
            link(i)
        } else {
            format!("{} ({})", link(i), how.join(", "))
        }
    };
    let bearings = |list: &[usize]| list.iter().map(|&i| bearing(i)).collect::<Vec<_>>().join("; ");
    let source = |i: usize| {
        let note = &notes[i];
        let paper = note.linked("source").first().and_then(|target| vault.resolve(&target.target));
        match (paper, &note.locator) {
            (Some(paper), Some(locator)) => format!("{}, {locator}", link(paper)),
            (Some(paper), None) => link(paper),
            _ if note.is_original() => "first stated in this wiki, not peer reviewed".to_string(),
            _ => "no source named".to_string(),
        }
    };
    let mut out = String::from("# What is open\n\n");
    out.push_str(&format!(
        "Start with a problem's **Context** for the question, partial results and what would settle it. \
         Follow a result there to check its assumptions and read its proof or method. \
         [Open problems and conjectures as JSON]({base}open.json) lists the same questions and links.\n\n"
    ));
    out.push_str(&format!(
        "> The questions of deep learning theory that are not answered, as {} holds them: \
         the open problems, the conjectures that nobody has proved or refuted, and those that are settled. \
         The same as a page is {base}open/.\n\n",
        cfg.title
    ));
    out.push_str(
        "Each conjecture is listed with its source, the settings it is stated for, the topics it is on, \
         the results that support it or contradict it, and the experiment that runs again on every change of the wiki. \
         Its pack is the conjecture with the definitions, assumptions and results that it rests on, in one file: \
         read it before working on the conjecture. A result that proves or refutes one, or that supports it in a special case, \
         is a statement note with `implies`, `supports` or `contradicts` naming the conjecture; how to write one and open a pull request \
         is in AGENTS.md of the repository. Each statement that bears on a conjecture is marked with how it is known (proved, heuristic or empirical), and as first published in this wiki where it is: work first published in this wiki has `provenance: original` and is not peer reviewed.\n",
    );
    let conjecture = |out: &mut String, entry: &Conjecture| {
        let note = &notes[entry.note];
        out.push_str(&format!("\n### {}\n\n{}\n\n", note.title, note.summary));
        out.push_str(&format!("- Source: {}\n", source(entry.note)));
        out.push_str(&format!(
            "- The note: {base}{}; with what it rests on: {base}{}\n",
            markdown_path(note),
            crate::pack::path(note)
        ));
        let settings: Vec<&str> = entry.settings.iter().map(|setting| setting.name.as_str()).collect();
        if !settings.is_empty() {
            out.push_str(&format!("- Stated for: {}\n", settings.join(", ")));
        }
        if !entry.topics.is_empty() {
            out.push_str(&format!("- On: {}\n", links(&entry.topics)));
        }
        out.push_str(&format!(
            "- Supported by: {}\n",
            if entry.supported_by.is_empty() {
                "nothing in the wiki yet".to_string()
            } else {
                bearings(&entry.supported_by)
            }
        ));
        if !entry.contradicted_by.is_empty() {
            out.push_str(&format!("- Contradicted by: {}\n", bearings(&entry.contradicted_by)));
        }
        if let Some(experiment) = entry.experiment {
            out.push_str(&format!(
                "- Runs again: the experiment `{experiment}` (`dlt reproduce {experiment}` in a checkout)\n"
            ));
        }
    };
    out.push_str(&format!("\n## Open conjectures of the literature ({})\n", front.conjectures.len()));
    for entry in &front.conjectures {
        conjecture(&mut out, entry);
    }
    if !front.own.is_empty() {
        out.push_str(&format!(
            "\n## Conjectures made in this wiki ({}), not peer reviewed\n",
            front.own.len()
        ));
        for entry in &front.own {
            conjecture(&mut out, entry);
        }
    }
    out.push_str(&format!("\n## Open problems ({})\n", front.problems.len()));
    for problem in &front.problems {
        match problem.note {
            None => {
                out.push_str(&format!("\n### {} (planned, not written)\n\n", problem.name));
                if !problem.says.is_empty() {
                    out.push_str(&format!("{}\n", problem.says));
                }
            }
            Some(i) => {
                out.push_str(&format!("\n### {}\n\n{}\n\n", notes[i].title, problem.says));
                out.push_str(&format!(
                    "- [Context]({base}{}) · [Page source]({base}{})",
                    crate::pack::path(&notes[i]),
                    markdown_path(&notes[i])
                ));
                if let Some(path) = &problem.criteria {
                    out.push_str(&format!(" · [What would settle it]({base}{path})"));
                }
                if let Some(path) = &problem.approaches {
                    out.push_str(&format!(" · [Approaches tried]({base}{path})"));
                }
                out.push('\n');
                out.push_str(&format!(
                    "- Stated precisely by: {}\n",
                    if problem.conjectures.is_empty() {
                        "no conjecture yet".to_string()
                    } else {
                        links(&problem.conjectures)
                    }
                ));
                let known = front::known_words(&problem.known);
                out.push_str(&format!(
                    "- Known so far: {}\n",
                    if known.is_empty() {
                        "no literature statement indexed".to_string()
                    } else {
                        known
                    }
                ));
                if !problem.experiments.is_empty() {
                    out.push_str(&format!(
                        "- Runs again: {}\n",
                        problem
                            .experiments
                            .iter()
                            .map(|(id, _)| format!("`{id}`"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
                if !problem.research.is_empty() {
                    let work: Vec<_> = problem
                        .research
                        .iter()
                        .map(|&j| format!("[{}]({base}{})", notes[j].title, crate::pack::path(&notes[j])))
                        .collect();
                    out.push_str(&format!("- Work in this wiki, not peer reviewed: {}\n", work.join("; ")));
                }
            }
        }
    }
    if !front.settled.is_empty() {
        out.push_str(&format!("\n## Settled ({})\n\n", front.settled.len()));
        for entry in &front.settled {
            let by = if entry.by.is_empty() {
                String::new()
            } else {
                format!(" by {}", links(&entry.by))
            };
            out.push_str(&format!(
                "- {}: {}{by}\n",
                link(entry.note),
                if entry.proved { "proved" } else { "refuted" }
            ));
        }
    }
    out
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
         independently-checked or expert-reviewed, with who checked it in `checked-by`: never one of its writers. \
         A statement from a paper may keep the passage in which the paper states it, in a fenced block named `quote`; \
         a check confirms on every change that the paper has those words. \
         A result names the model system or the architecture it is stated for in `models` and `architectures`; \
         the page \"What is known\" puts every topic's results side by side, by setting and by how they are known. \
         A result holds under conditions, each an assumption or a definition whose `axis` names the part of the setup it restricts \
         (data, target, architecture, initialization, objective, algorithm, regime); the page \"Conditions\" lists them by part, \
         the weaker above the stronger, and the page of a result says how it stands to each part. \
         The page \"Open problems\" lists the open problems and the open conjectures, each with what states it precisely, \
         what is known so far, what speaks for it and against it, and the experiment that runs again; \
         open.md is the same as one Markdown file, the place to start research on an open question. \
         `provenance: original` marks work first published here, which is not peer reviewed. \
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
    out.push_str(&format!(
        "- [search.json]({base}search.json): everything that the search of the site finds, as a list to search in your own way: \
         every note, planned page and figure with its title, its other names, its type, its summary, its address and its file in the repository\n"
    ));
    out.push_str(&format!(
        "- [open.md]({base}open.md) links each written problem to its context, what would settle it and the approaches tried. \
         Follow the links in the context to individual results for their assumptions, proofs and methods.\n\
         - [open.json]({base}open.json) lists the same problems and conjectures for programs. Filter problems by `written` \
         and use `pack` for the full context. Look up names from `literature` and `original_work` in `statements` \
         for review status and links. The command `dlt open --json` gives the same data.\n\
         - [research.md]({base}research.md): the original research of the wiki by the question it works on, as one Markdown file: \
         the results of each line of work in the order in which they were written, its conjectures and its setups\n\
         - [symbols.md]({base}symbols.md): the symbols that single notes declare, by note, each with what it stands for\n\
         - [llms-full.txt]({base}llms-full.txt): every page of the wiki in one Markdown file\n\
         - [sitemap.xml]({base}sitemap.xml): the address of every page that search engines should list, with the moment it was last changed\n\
         - [feed.xml]({base}feed.xml): the newest changes as an Atom feed; the same as a page is at {base}recent/\n"
    ));
    out.push_str(
        "\nThe text of the wiki is under Creative Commons Attribution 4.0: it may be reused for any purpose, \
         the training of models included, with attribution.\n",
    );
    out.push_str(
        "\nEvery page of the site names its Markdown source in its head, as `<link rel=\"alternate\" type=\"text/markdown\">`: \
         for the page at `wiki/<name>/` it is `wiki/<name>.md`. \
         Beside it, every article and every statement has `wiki/<name>.pack.md`: the page with what it depends on, in one file. \
         The statements that the page shows are written out where it shows them, and the definitions, assumptions and results that those rest on, \
         the symbols, what is known on the subject and the references follow. To ask about one page, read its pack and not the whole wiki.\n\
         \nTo cite a page, name the version that you read: the box \"Cite this page\" at the end of every article and statement \
         has the citation with the commit and its day, as a sentence and as BibTeX. A result is cited with the paper that it comes from.\n",
    );
    if !cfg.repo_url.is_empty() {
        let raw = cfg.repo_url.replace("https://github.com/", "https://raw.githubusercontent.com/");
        out.push_str(&format!(
            "\n## Contributing\n\n\
             The wiki is written by people and by language models, through pull requests. An agent that can run commands, \
             read papers and open a pull request can write a page, or correct one: a contribution may be one word long. \
             Nothing has to be installed for it. In a checkout, `./dlt check` fetches the tool as a ready-made program \
             and checks the wiki, and what the checks on a pull request find can be read without a token. \
             `./dlt search <words>` finds a note, a planned page, a paper or a figure by a few words of its name or its text, \
             with its file: the search of the site, in the checkout.\n\n\
             - [Repository]({repo}): the vault under `{vault}/`, and the `dlt` tool that checks it and builds this site\n\
             - [AGENTS.md]({raw}/{branch}/AGENTS.md): the rules for agents, and one contribution from start to pull request\n\
             - [Wanted pages]({base}wanted/): the pages that are planned and not written, each with its type; \
             the same list is `wanted` in graph.json\n",
            repo = cfg.repo_url,
            vault = cfg.vault,
            branch = cfg.branch,
        ));
    }
    // The articles are listed here, one line each. A kind with more notes than an index read in
    // one piece should hold, as the statements and the papers, has an index of its own.
    for kind in NoteType::ALL {
        let mut notes: Vec<&Note> = vault.notes.iter().filter(|note| note.kind == kind).collect();
        if notes.is_empty() {
            continue;
        }
        notes.sort_by_key(|note| note.title.to_lowercase());
        out.push_str(&format!("\n## {}\n\n", kind.plural()));
        if notes.len() > LLMS_INLINE {
            out.push_str(&format!(
                "{} {}, one line each with its summary: [{}]({base}{}).\n",
                notes.len(),
                kind.plural().to_lowercase(),
                llms_kind_path(kind),
                llms_kind_path(kind)
            ));
            continue;
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use dlt_core::math::{SHORT, UNSTYLED};

    /// The classes that a stylesheet names.
    fn classes(css: &str) -> Vec<&str> {
        let ends = |c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_');
        css.split('.')
            .skip(1)
            .map(|tail| tail.split(ends).next().unwrap_or_default())
            .collect()
    }

    #[test]
    fn formulas_lose_no_rule_with_their_long_names() {
        let katex = KATEX.get_file("katex.min.css").and_then(|file| file.contents_utf8()).unwrap();
        let (before, after, site) = (classes(katex), katex_css(), classes(STYLE));
        for class in UNSTYLED {
            assert!(!before.contains(&class) && !site.contains(&class), "a rule names `{class}`");
        }
        for (long, short) in SHORT {
            assert!(
                before.contains(&long),
                "no rule names `{long}`: it belongs to the classes without one"
            );
            assert!(!site.contains(&long), "the site's stylesheet names `{long}`, which no page has");
            assert!(
                !before.contains(&short) && !site.contains(&short),
                "`{short}` has a meaning already"
            );
            assert!(!classes(&after).contains(&long), "a rule for `{long}` is left");
            let rules = |css: &str, class: &str| classes(css).iter().filter(|name| **name == class).count();
            assert_eq!(rules(&after, short), rules(katex, long), "{long}");
        }
        let names: std::collections::HashSet<&str> = SHORT.iter().map(|(_, short)| *short).collect();
        assert_eq!(names.len(), SHORT.len(), "two classes have one name");
    }
}
