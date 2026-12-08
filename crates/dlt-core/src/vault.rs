//! Loading the vault: files, front matter, and the name index used to resolve wikilinks.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Map, Value};

use crate::model::{Diagnostic, NoteType, REVIEW_VALUES, STATUS_VALUES, value_label};

/// A wikilink written in a front matter property.
#[derive(Clone, Debug)]
pub struct LinkRef {
    pub target: String,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub struct Note {
    /// Path relative to the repository root, as shown in diagnostics and edit links.
    pub display_path: String,
    /// File name without extension. This is the name wikilinks use.
    pub name: String,
    pub slug: String,
    pub kind: NoteType,
    pub title: String,
    pub aliases: Vec<String>,
    pub summary: String,
    pub status: Option<String>,
    pub review: Option<String>,
    pub home: Vec<LinkRef>,
    pub prerequisites: Vec<LinkRef>,
    pub frameworks: Vec<LinkRef>,
    pub models: Vec<LinkRef>,
    pub architectures: Vec<LinkRef>,
    pub explains: Vec<LinkRef>,
    pub authors: Vec<String>,
    pub year: Option<i64>,
    pub venue: Option<String>,
    pub arxiv: Option<String>,
    pub doi: Option<String>,
    pub url: Option<String>,
    /// How a paper note is cited in running text, e.g. "Belkin et al. 2019". When two papers
    /// would read the same, they are told apart as 2021a and 2021b.
    pub cite: String,
    pub body: String,
    /// Line of the file on which the body starts (1-based).
    pub body_line: usize,
    pub raw: String,
}

impl Note {
    /// "Belkin et al. 2019" for paper notes, before disambiguation.
    fn base_cite(&self) -> String {
        let names: Vec<String> = self.authors.iter().map(|a| surname(a)).collect();
        let who = match names.as_slice() {
            [] => self.name.clone(),
            [a] => a.clone(),
            [a, b] => format!("{a} & {b}"),
            [a, ..] => format!("{a} et al."),
        };
        match self.year {
            Some(y) => format!("{who} {y}"),
            None => who,
        }
    }
}

pub struct Vault {
    pub root: PathBuf,
    pub notes: Vec<Note>,
    /// Normalised name, title or alias, mapped to the note it denotes.
    names: HashMap<String, usize>,
    pub diagnostics: Vec<Diagnostic>,
}

impl Vault {
    /// `display_prefix` is the vault folder as seen from the repository root, e.g. `wiki`.
    pub fn load(root: &Path, display_prefix: &str) -> Result<Vault> {
        let mut files = Vec::new();
        collect_markdown(root, root, &mut files).with_context(|| format!("cannot read the vault at {}", root.display()))?;
        files.sort();

        let mut vault = Vault {
            root: root.to_path_buf(),
            notes: Vec::new(),
            names: HashMap::new(),
            diagnostics: Vec::new(),
        };
        for rel in files {
            let raw = fs::read_to_string(root.join(&rel)).with_context(|| format!("cannot read {rel}"))?;
            let display_path = format!("{display_prefix}/{rel}");
            if let Some(note) = parse_note(&rel, &display_path, raw, &mut vault.diagnostics) {
                vault.notes.push(note);
            }
        }
        vault.index_names();
        vault.assign_citations();
        Ok(vault)
    }

    fn index_names(&mut self) {
        // File names are claimed first, so that an alias can never take a name away from the
        // note that owns it; the clash is then reported on the note with the alias.
        for pass in 0..2 {
            for i in 0..self.notes.len() {
                let note = &self.notes[i];
                let keys: Vec<String> = if pass == 0 {
                    vec![norm(&note.name)]
                } else {
                    std::iter::once(&note.title).chain(&note.aliases).map(|k| norm(k)).collect()
                };
                let path = note.display_path.clone();
                for key in keys {
                    match self.names.get(&key) {
                        Some(&other) if other != i => self.diagnostics.push(Diagnostic::error(
                            "name-collision",
                            &path,
                            Some(1),
                            format!(
                                "the name \"{key}\" is already taken by {} (names, titles and aliases must be unique, ignoring case)",
                                self.notes[other].display_path
                            ),
                        )),
                        _ => {
                            self.names.insert(key, i);
                        }
                    }
                }
            }
        }
        let mut slugs: HashMap<String, usize> = HashMap::new();
        for i in 0..self.notes.len() {
            let note = &self.notes[i];
            if let Some(&other) = slugs.get(&note.slug) {
                self.diagnostics.push(Diagnostic::error(
                    "slug-collision",
                    &note.display_path,
                    Some(1),
                    format!(
                        "\"{}\" would get the same web address as {}",
                        note.title, self.notes[other].display_path
                    ),
                ));
            } else {
                slugs.insert(note.slug.clone(), i);
            }
        }
    }

    fn assign_citations(&mut self) {
        let mut groups: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, note) in self.notes.iter().enumerate() {
            if note.kind == NoteType::Paper {
                groups.entry(note.base_cite()).or_default().push(i);
            }
        }
        for (base, mut members) in groups {
            if members.len() == 1 {
                self.notes[members[0]].cite = base;
                continue;
            }
            members.sort_by(|&a, &b| self.notes[a].name.cmp(&self.notes[b].name));
            for (k, i) in members.into_iter().enumerate() {
                let letter = (b'a' + (k % 26) as u8) as char;
                self.notes[i].cite = format!("{base}{letter}");
            }
        }
    }

    /// Resolve a wikilink target the way Obsidian does: by file name, ignoring case and folder.
    /// Titles and aliases resolve too.
    pub fn resolve(&self, target: &str) -> Option<usize> {
        let target = target.rsplit('/').next().unwrap_or(target);
        let target = target.strip_suffix(".md").unwrap_or(target);
        self.names.get(&norm(target)).copied()
    }
}

fn collect_markdown(root: &Path, dir: &Path, out: &mut Vec<String>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        if path.is_dir() {
            // Hidden folders (.obsidian, .trash), attachments and templates are not notes.
            if name.starts_with('.') || rel == "assets" || rel == "meta/templates" {
                continue;
            }
            collect_markdown(root, &path, out)?;
        } else if name.ends_with(".md") {
            out.push(rel);
        }
    }
    Ok(())
}

/// Split a file into YAML front matter, body, and the line on which the body starts.
fn split_front_matter(raw: &str) -> Option<(&str, &str, usize)> {
    let rest = raw.strip_prefix("---\n").or_else(|| raw.strip_prefix("---\r\n"))?;
    let mut offset = 0;
    // `rest` starts on line 2 of the file.
    for (line_no, line) in (2..).zip(rest.split_inclusive('\n')) {
        if line.trim_end_matches(['\r', '\n']) == "---" {
            return Some((&rest[..offset], &rest[offset + line.len()..], line_no + 1));
        }
        offset += line.len();
    }
    None
}

/// Reads typed values out of the front matter and reports what is wrong with them.
struct Props<'a> {
    map: Map<String, Value>,
    yaml: &'a str,
    path: &'a str,
    diags: &'a mut Vec<Diagnostic>,
}

impl Props<'_> {
    fn line_of(&self, key: &str) -> usize {
        let needle = format!("{key}:");
        self.yaml.lines().position(|l| l.starts_with(&needle)).map(|i| i + 2).unwrap_or(1)
    }

    fn error(&mut self, code: &'static str, key: &str, message: String) {
        let line = self.line_of(key);
        self.diags.push(Diagnostic::error(code, self.path, Some(line), message));
    }

    fn string(&mut self, key: &str) -> Option<String> {
        match self.map.get(key) {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.trim().to_string()),
            Some(Value::Number(n)) => {
                let n = n.clone();
                self.error("bad-property", key, format!("`{key}` must be text; put {n} in quotes"));
                None
            }
            Some(_) => {
                self.error("bad-property", key, format!("`{key}` must be a single line of text"));
                None
            }
        }
    }

    fn strings(&mut self, key: &str) -> Vec<String> {
        match self.map.get(key).cloned() {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::String(s)) => vec![s.trim().to_string()],
            Some(Value::Array(items)) => {
                let mut out = Vec::new();
                for item in items {
                    match item {
                        Value::String(s) => out.push(s.trim().to_string()),
                        _ => self.error("bad-property", key, format!("every entry of `{key}` must be text")),
                    }
                }
                out
            }
            Some(_) => {
                self.error("bad-property", key, format!("`{key}` must be a list"));
                Vec::new()
            }
        }
    }

    fn links(&mut self, key: &str) -> Vec<LinkRef> {
        let line = self.line_of(key);
        let mut out = Vec::new();
        for s in self.strings(key) {
            match parse_wikilink(&s) {
                Some(target) => out.push(LinkRef { target, line }),
                None => self.error(
                    "bad-property",
                    key,
                    format!("`{key}` entries must be quoted wikilinks such as \"[[Generalization]]\", found \"{s}\""),
                ),
            }
        }
        out
    }

    fn int(&mut self, key: &str) -> Option<i64> {
        match self.map.get(key) {
            None | Some(Value::Null) => None,
            Some(Value::Number(n)) if n.is_i64() => n.as_i64(),
            Some(_) => {
                self.error("bad-property", key, format!("`{key}` must be a whole number"));
                None
            }
        }
    }
}

fn parse_note(rel: &str, display_path: &str, raw: String, diags: &mut Vec<Diagnostic>) -> Option<Note> {
    let name = rel.rsplit('/').next().unwrap_or(rel).trim_end_matches(".md").to_string();
    let folder = match rel.rsplit_once('/') {
        Some((dir, _)) => dir.split('/').next().unwrap_or(""),
        None => "",
    };

    let Some((yaml, body, body_line)) = split_front_matter(&raw) else {
        diags.push(Diagnostic::error(
            "no-front-matter",
            display_path,
            Some(1),
            "the note must start with YAML front matter between two `---` lines".to_string(),
        ));
        return None;
    };
    let map: Map<String, Value> = match serde_yaml_ng::from_str::<Value>(yaml) {
        Ok(Value::Object(map)) => map,
        Ok(_) => {
            diags.push(Diagnostic::error(
                "bad-front-matter",
                display_path,
                Some(1),
                "front matter must be a list of `key: value` properties".to_string(),
            ));
            return None;
        }
        Err(e) => {
            let hint = if e.to_string().contains("mapping values are not allowed") {
                " (a value that contains a colon followed by a space must be put in quotes)"
            } else {
                ""
            };
            diags.push(Diagnostic::error(
                "bad-front-matter",
                display_path,
                Some(1),
                format!("front matter is not valid YAML: {e}{hint}"),
            ));
            return None;
        }
    };
    let mut p = Props {
        map,
        yaml,
        path: display_path,
        diags,
    };

    // Type, and its agreement with the folder.
    let from_folder = NoteType::from_folder(folder);
    let kind = match p.string("type") {
        Some(key) => match NoteType::from_key(&key) {
            Some(kind) => kind,
            None => {
                let known: Vec<&str> = NoteType::ALL.iter().map(|t| t.key()).collect();
                p.error(
                    "bad-type",
                    "type",
                    format!("unknown type \"{key}\"; use one of: {}", known.join(", ")),
                );
                from_folder.unwrap_or(NoteType::Meta)
            }
        },
        None => {
            p.error("bad-type", "type", "the `type` property is required".to_string());
            from_folder.unwrap_or(NoteType::Meta)
        }
    };
    if rel.contains('/') != (kind != NoteType::Home) || (kind != NoteType::Home && kind.folder() != folder) {
        let expected = if kind == NoteType::Home {
            "the vault root".to_string()
        } else {
            format!("the `{}/` folder", kind.folder())
        };
        p.error(
            "wrong-folder",
            "type",
            format!("notes of type \"{}\" belong in {expected}", kind.key()),
        );
    }

    // File name.
    if kind == NoteType::Paper {
        if !is_citekey(&name) {
            p.error(
                "bad-file-name",
                "type",
                format!("paper notes are named by citation key: first author's surname, year, first title word, all lowercase (for example `belkin2019reconciling`), found \"{name}\""),
            );
        }
    } else if !is_valid_name(&name) {
        p.error(
            "bad-file-name",
            "type",
            format!("file names may use only ASCII letters, digits, spaces and - , ' ( ), found \"{name}\"; put typographic titles in the `title` property"),
        );
    }

    // Unknown properties are almost always typos.
    let allowed = allowed_keys(kind);
    let unknown: Vec<String> = p.map.keys().filter(|k| !allowed.contains(&k.as_str())).cloned().collect();
    for key in unknown {
        p.error(
            "unknown-property",
            &key,
            format!(
                "`{key}` is not a property of {} notes (allowed: {})",
                kind.key(),
                allowed.join(", ")
            ),
        );
    }

    let title = p.string("title").filter(|t| !t.is_empty()).unwrap_or_else(|| name.clone());
    let aliases = p.strings("aliases");
    let summary = p.string("summary").unwrap_or_default();
    if summary.is_empty() {
        p.error(
            "no-summary",
            "summary",
            "`summary` is required: one sentence that says what this is".to_string(),
        );
    } else if summary.chars().count() > 240 {
        p.error(
            "long-summary",
            "summary",
            "`summary` must be one sentence of at most 240 characters".to_string(),
        );
    }

    let status = p.string("status");
    match &status {
        Some(s) if value_label(&STATUS_VALUES, s).is_none() => {
            let known: Vec<&str> = STATUS_VALUES.iter().map(|(k, _)| *k).collect();
            p.error(
                "bad-status",
                "status",
                format!("unknown status \"{s}\"; use one of: {}", known.join(", ")),
            );
        }
        None if matches!(kind, NoteType::Concept | NoteType::Phenomenon | NoteType::OpenProblem) => {
            p.error(
                "bad-status",
                "status",
                "`status` is required: established, partial, contested or open".to_string(),
            );
        }
        _ => {}
    }
    let review = p.string("review");
    match &review {
        Some(s) if value_label(&REVIEW_VALUES, s).is_none() => {
            let known: Vec<&str> = REVIEW_VALUES.iter().map(|(k, _)| *k).collect();
            p.error(
                "bad-review",
                "review",
                format!("unknown review state \"{s}\"; use one of: {}", known.join(", ")),
            );
        }
        None if kind.is_knowledge() || kind == NoteType::Paper => {
            p.error(
                "bad-review",
                "review",
                "`review` is required: stub, draft, source-checked or expert-reviewed".to_string(),
            );
        }
        _ => {}
    }

    let home = p.links("home");
    if kind.is_knowledge() && home.is_empty() {
        p.error(
            "no-home",
            "home",
            "`home` is required: the hub page this note belongs to, for example \"[[Generalization]]\"".to_string(),
        );
    }
    let prerequisites = p.links("prerequisites");
    let frameworks = p.links("frameworks");
    let models = p.links("models");
    let architectures = p.links("architectures");
    let explains = p.links("explains");

    // Bibliographic data.
    let authors = p.strings("authors");
    let year = p.int("year");
    let venue = p.string("venue");
    let arxiv = p.string("arxiv");
    let doi = p.string("doi");
    let url = p.string("url");
    if kind == NoteType::Paper {
        if authors.is_empty() {
            p.error("bad-paper", "authors", "`authors` is required: a list of full names".to_string());
        }
        match year {
            Some(y) if !(1900..=2100).contains(&y) => p.error("bad-paper", "year", format!("implausible year {y}")),
            None => p.error("bad-paper", "year", "`year` is required".to_string()),
            _ => {}
        }
        if !p.map.contains_key("title") {
            p.error("bad-paper", "title", "`title` is required: the paper's full title".to_string());
        }
        if arxiv.is_none() && doi.is_none() && url.is_none() {
            p.error(
                "bad-paper",
                "arxiv",
                "give at least one of `arxiv`, `doi` or `url` so the paper can be verified".to_string(),
            );
        }
        if let Some(id) = &arxiv
            && !is_arxiv_id(id)
        {
            p.error(
                "bad-paper",
                "arxiv",
                format!("\"{id}\" is not an arXiv identifier; write it as \"1812.11118\", in quotes"),
            );
        }
        if let Some(d) = &doi
            && !(d.starts_with("10.") && d.contains('/'))
        {
            p.error(
                "bad-paper",
                "doi",
                format!("\"{d}\" is not a DOI; write the bare identifier, for example 10.1073/pnas.1903070116"),
            );
        }
        if let Some(u) = &url
            && !u.starts_with("https://")
            && !u.starts_with("http://")
        {
            p.error("bad-paper", "url", "`url` must be a full web address".to_string());
        }
    }

    Some(Note {
        display_path: display_path.to_string(),
        slug: slugify(&name),
        name,
        kind,
        title,
        aliases,
        summary,
        status,
        review,
        home,
        prerequisites,
        frameworks,
        models,
        architectures,
        explains,
        authors,
        year,
        venue,
        arxiv,
        doi,
        url,
        cite: String::new(),
        body: body.to_string(),
        body_line,
        raw,
    })
}

fn allowed_keys(kind: NoteType) -> Vec<&'static str> {
    let mut keys = vec!["type", "title", "aliases", "summary", "tags"];
    if kind.is_knowledge() {
        keys.extend([
            "home",
            "prerequisites",
            "frameworks",
            "models",
            "architectures",
            "explains",
            "status",
            "review",
        ]);
    }
    match kind {
        NoteType::Paper => keys.extend(["authors", "year", "venue", "arxiv", "doi", "url", "review"]),
        NoteType::Path => keys.extend(["prerequisites", "review"]),
        _ => {}
    }
    keys
}

/// The target of `[[target#heading|display]]`, or `None` if the text is not a wikilink.
pub fn parse_wikilink(s: &str) -> Option<String> {
    let inner = s.trim().strip_prefix("[[")?.strip_suffix("]]")?;
    let target = inner.split(['|', '#']).next().unwrap_or("").trim();
    if target.is_empty() || target.contains("[[") {
        None
    } else {
        Some(target.to_string())
    }
}

/// Canonical form for comparing names: lower case, single spaces, plain hyphens and apostrophes.
pub fn norm(s: &str) -> String {
    let mut out = String::new();
    let mut pending_space = false;
    for c in s.trim().chars() {
        let c = match c {
            '\u{2010}' | '\u{2011}' | '\u{2013}' | '\u{2014}' => '-',
            '\u{2019}' => '\'',
            c => c,
        };
        if c.is_whitespace() {
            pending_space = true;
            continue;
        }
        if pending_space && !out.is_empty() {
            out.push(' ');
        }
        pending_space = false;
        out.extend(c.to_lowercase());
    }
    out
}

/// Web address component: lower-case ASCII letters and digits separated by single hyphens.
pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut pending_dash = false;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            if pending_dash && !out.is_empty() {
                out.push('-');
            }
            pending_dash = false;
            out.push(c.to_ascii_lowercase());
        } else {
            pending_dash = true;
        }
    }
    out
}

/// Whether `name` may be used as the file name of a note.
pub fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.trim() == name
        && name.chars().all(|c| c.is_ascii_alphanumeric() || " -,'()".contains(c))
        && name.chars().any(|c| c.is_ascii_alphanumeric())
}

fn is_citekey(name: &str) -> bool {
    let letters = name.chars().take_while(|c| c.is_ascii_lowercase()).count();
    let rest = &name[letters..];
    let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
    let tail = &rest[digits..];
    letters > 0 && digits == 4 && tail.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

fn is_arxiv_id(id: &str) -> bool {
    let all_digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    match id.split_once('.') {
        // New scheme, e.g. 1812.11118
        Some((a, b)) if all_digits(a) => a.len() == 4 && all_digits(b) && (4..=5).contains(&b.len()),
        // Old scheme, e.g. cond-mat/9503107 or math.PR/0601001
        _ => match id.split_once('/') {
            Some((archive, number)) => {
                all_digits(number)
                    && number.len() == 7
                    && archive.chars().all(|c| c.is_ascii_alphabetic() || c == '-' || c == '.')
                    && !archive.is_empty()
            }
            None => false,
        },
    }
}

/// Surname of an author written as "First Last" or "Last, First".
pub fn surname(author: &str) -> String {
    if let Some((last, _)) = author.split_once(',') {
        return last.trim().to_string();
    }
    let parts: Vec<&str> = author.split_whitespace().collect();
    let Some(mut start) = parts.len().checked_sub(1) else {
        return String::new();
    };
    const PARTICLES: [&str; 9] = ["van", "von", "der", "den", "de", "del", "di", "la", "le"];
    while start > 0 && PARTICLES.contains(&parts[start - 1]) {
        start -= 1;
    }
    parts[start..].join(" ")
}

/// "First Last" for an author written either way round.
pub fn display_author(author: &str) -> String {
    match author.split_once(',') {
        Some((last, first)) => format!("{} {}", first.trim(), last.trim()),
        None => author.trim().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_compare_ignoring_case_spacing_and_dash_style() {
        assert_eq!(norm("  Bias–variance   Decomposition "), "bias-variance decomposition");
        assert_eq!(norm("Double descent"), norm("double  DESCENT"));
    }

    #[test]
    fn slugs_are_url_safe() {
        assert_eq!(slugify("Double descent"), "double-descent");
        assert_eq!(slugify("PAC-Bayes bounds (survey)"), "pac-bayes-bounds-survey");
    }

    #[test]
    fn wikilink_targets() {
        assert_eq!(parse_wikilink("[[Generalization]]").as_deref(), Some("Generalization"));
        assert_eq!(parse_wikilink("[[Double descent#History|dd]]").as_deref(), Some("Double descent"));
        assert_eq!(parse_wikilink("Generalization"), None);
    }

    #[test]
    fn citekeys_and_arxiv_ids() {
        assert!(is_citekey("belkin2019reconciling"));
        assert!(!is_citekey("Belkin2019"));
        assert!(!is_citekey("belkin19"));
        assert!(is_arxiv_id("1812.11118"));
        assert!(is_arxiv_id("cond-mat/9503107"));
        assert!(!is_arxiv_id("1812.111"));
    }

    #[test]
    fn surnames() {
        assert_eq!(surname("Mikhail Belkin"), "Belkin");
        assert_eq!(surname("Laurens van der Maaten"), "van der Maaten");
        assert_eq!(surname("Ben Arous, Gérard"), "Ben Arous");
        assert_eq!(display_author("Ben Arous, Gérard"), "Gérard Ben Arous");
    }

    #[test]
    fn front_matter_split_reports_body_line() {
        let (yaml, body, line) = split_front_matter("---\ntype: hub\n---\nBody\n").unwrap();
        assert_eq!((yaml, body, line), ("type: hub\n", "Body\n", 4));
        assert!(split_front_matter("no front matter").is_none());
    }
}
