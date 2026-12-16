//! Loading the vault: files, front matter, and the name index used to resolve wikilinks.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Map, Value};

use crate::catalogue::{Datum, families_with};
use crate::model::{
    Axis, CONJECTURE_STATUS_VALUES, DEFINITION_KIND_VALUES, Diagnostic, Family, FamilyProp, Form, LINK_PROPS, NoteType, PROVENANCE_VALUES,
    RESULT_KIND_VALUES, REVIEW_VALUES, RIGOR_VALUES, STATUS_VALUES, allowed_keys, article_keys, family_keys, link_prop, value_label,
};

/// The longest formula that a hub may have as its symbol, in characters of LaTeX.
const SYMBOL_LENGTH: usize = 32;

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
    /// Values of the link properties, in the order of [`LINK_PROPS`].
    pub links: Vec<Vec<LinkRef>>,
    /// How a result is known: proved, heuristic or empirical.
    pub rigor: Option<String>,
    /// What a proved result is called: theorem, proposition, lemma or corollary.
    pub result_kind: Option<String>,
    /// What a definition defines: an object, a quantity, a property or a procedure.
    pub definition_kind: Option<String>,
    /// For a definition that is an entry of the catalogue: its family.
    pub family: Option<&'static Family>,
    /// For an entry of the catalogue: the value it gives each property of its family, in the
    /// order of [`Family::props`], and `None` where it gives none.
    pub values: Vec<Option<Datum>>,
    /// The parts of the setup that an assumption restricts, or that a definition fixes. A note
    /// that has any is a condition: a statement can hold under it.
    pub axes: Vec<Axis>,
    /// For a result or a conjecture: the parts of the setup on which it does not depend.
    pub independent_of: Vec<Axis>,
    /// For an empirical result: the parts of the setup that its source does not report.
    pub unreported: Vec<Axis>,
    /// Where a statement comes from: published or original.
    pub provenance: Option<String>,
    /// Where in the source a published statement is found, e.g. "Theorem 1".
    pub locator: Option<String>,
    /// Who contributed an original statement: a person, or a model with its version.
    pub author: Option<String>,
    /// When an original statement was contributed, as YYYY-MM-DD.
    pub date: Option<String>,
    /// Who checked the page, when its `review` says that somebody did.
    pub checked_by: Option<String>,
    /// The experiment behind a result or conjecture, by its name in `dlt-experiments`.
    pub experiment: Option<String>,
    /// The figure that stands for the page where the page shows none itself, by its name in
    /// `dlt-figures`.
    pub image: Option<String>,
    /// The figures that `figure` blocks in the note define, by their names.
    pub figures: Vec<String>,
    /// For a hub: the type of the pages on its list, unless an entry of the list names another.
    pub lists: Option<NoteType>,
    /// For a hub: the formula that stands for it wherever the site names it, as LaTeX.
    pub symbol: Option<String>,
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

/// The two parts of a statement note's body.
pub struct StatementParts<'a> {
    /// The statement itself: everything before the first heading.
    pub statement: &'a str,
    /// Proof, remarks and other sections.
    pub rest: &'a str,
    /// Line of the file on which `rest` starts (1-based).
    pub rest_line: usize,
}

impl Note {
    /// The links given in one link property, e.g. `note.linked("home")`.
    pub fn linked(&self, key: &str) -> &[LinkRef] {
        &self.links[link_prop(key)]
    }

    pub fn is_original(&self) -> bool {
        self.provenance.as_deref() == Some("original")
    }

    /// Whether a statement can hold under this note: an assumption or a definition that says
    /// which part of the setup it fixes.
    pub fn is_condition(&self) -> bool {
        !self.axes.is_empty()
    }

    /// Whether the note says that somebody has checked it: against its source, independently
    /// of its author, or as an expert.
    pub fn is_checked(&self) -> bool {
        matches!(
            self.review.as_deref(),
            Some("source-checked" | "independently-checked" | "expert-reviewed")
        )
    }

    /// The value that an entry of the catalogue gives a property of its family.
    pub fn value(&self, key: &str) -> Option<&Datum> {
        let at = self.family?.position(key)?;
        self.values.get(at)?.as_ref()
    }

    /// Whether the note keeps the words of its source, in a `quote` block.
    pub fn has_quote(&self) -> bool {
        !crate::quote::blocks(&self.body).is_empty()
    }

    /// What a statement is called where it is shown: "Theorem", "Definition", "Empirical finding".
    pub fn statement_label(&self) -> &'static str {
        match self.kind {
            NoteType::Result => match self.rigor.as_deref() {
                Some("heuristic") => "Heuristic result",
                Some("empirical") => "Empirical finding",
                _ => self
                    .result_kind
                    .as_deref()
                    .and_then(|k| value_label(&RESULT_KIND_VALUES, k))
                    .unwrap_or("Theorem"),
            },
            other => other.label(),
        }
    }

    /// Split the body of a statement note at its first heading.
    pub fn statement_parts(&self) -> StatementParts<'_> {
        let mut offset = 0;
        let mut in_fence = false;
        for (k, line) in self.body.split_inclusive('\n').enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                in_fence = !in_fence;
            } else if !in_fence && trimmed.starts_with('#') && trimmed.trim_start_matches('#').starts_with(' ') {
                return StatementParts {
                    statement: &self.body[..offset],
                    rest: &self.body[offset..],
                    rest_line: self.body_line + k,
                };
            }
            offset += line.len();
        }
        StatementParts {
            statement: &self.body,
            rest: "",
            rest_line: self.body_line + self.body.lines().count(),
        }
    }

    /// Whether the body has a section whose heading starts with `title`.
    fn has_section(&self, title: &str) -> bool {
        self.body.lines().any(|line| {
            let line = line.trim_start();
            line.starts_with("## ") && line[3..].trim_start().to_ascii_lowercase().starts_with(&title.to_ascii_lowercase())
        })
    }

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
    /// The outline of each type of article: the headings of its template, in their order.
    outlines: Vec<(NoteType, Vec<String>)>,
    /// The lines of each template that tell the author what to write.
    placeholders: Vec<(NoteType, Vec<String>)>,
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
            outlines: Vec::new(),
            placeholders: Vec::new(),
            diagnostics: Vec::new(),
        };
        // The template of a type of article is its outline too: a page of that type has the
        // sections of the template. And what a template tells the author to write is not left
        // standing in a page. Both are checked with the links.
        for kind in NoteType::ALL {
            let Ok(template) = fs::read_to_string(root.join("meta/templates").join(format!("{}.md", kind.key()))) else {
                continue;
            };
            if kind.is_knowledge() {
                let headings = template
                    .lines()
                    .filter_map(|line| line.strip_prefix("## "))
                    .map(|title| title.trim().to_string());
                vault.outlines.push((kind, headings.collect()));
            }
            vault.placeholders.push((kind, placeholders(&template)));
        }
        let read = read_all(root, files)?;
        // The figures that `figure` blocks define come first, since a note may name one that a
        // later note defines.
        dlt_figures::formula::forget();
        let mut defined = Vec::with_capacity(read.len());
        for (rel, raw) in &read {
            let display_path = format!("{display_prefix}/{rel}");
            let mut ids = Vec::new();
            for (line, spec) in figure_blocks(raw) {
                match dlt_figures::formula::define(&spec, &display_path) {
                    Ok(figure) => {
                        for (k, name) in dlt_figures::formula::out_of_sight(&spec, figure) {
                            vault.diagnostics.push(Diagnostic::warning(
                                "series-out-of-sight",
                                &display_path,
                                Some(line + 1 + k),
                                format!(
                                    "the series `{name}` shows nothing when the figure opens: at the defaults of the controls it has no value within the axes anywhere. Correct its formula, a default or the range of an axis (a control that holds a logarithm goes into the formula as a power, `10^name`); if the series is meant to appear only once a control is moved, say so in `about`"
                                ),
                            ));
                        }
                        ids.push(figure.id.to_string())
                    }
                    Err((k, message)) => {
                        vault
                            .diagnostics
                            .push(Diagnostic::error("bad-figure", &display_path, Some(line + 1 + k), message))
                    }
                }
            }
            defined.push(ids);
        }
        for ((rel, raw), ids) in read.into_iter().zip(defined) {
            let display_path = format!("{display_prefix}/{rel}");
            if let Some(mut note) = parse_note(&rel, &display_path, raw, &mut vault.diagnostics) {
                note.figures = ids;
                vault.notes.push(note);
            }
        }
        vault.index_names();
        vault.assign_citations();
        Ok(vault)
    }

    /// The sections that an article of this type has, in their order. Empty if the vault has
    /// no template for the type.
    pub fn outline(&self, kind: NoteType) -> &[String] {
        self.outlines
            .iter()
            .find(|(of, _)| *of == kind)
            .map_or(&[], |(_, headings)| headings)
    }

    /// The lines of the template of this type that tell the author what to write, with
    /// `{{title}}` where the name of the note goes.
    pub fn placeholders(&self, kind: NoteType) -> &[String] {
        self.placeholders.iter().find(|(of, _)| *of == kind).map_or(&[], |(_, lines)| lines)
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
        // Another name of a note keeps a web address too, which leads to the note. It must not
        // be the address of another note, nor of another note's other name.
        for i in 0..self.notes.len() {
            let note = &self.notes[i];
            for alias in &note.aliases {
                let slug = slugify(alias);
                match slugs.get(&slug) {
                    Some(&other) if other != i => self.diagnostics.push(Diagnostic::error(
                        "slug-collision",
                        &note.display_path,
                        Some(1),
                        format!(
                            "the alias \"{alias}\" would get the same web address as {}",
                            self.notes[other].display_path
                        ),
                    )),
                    Some(_) => {}
                    None if slug.is_empty() => {}
                    None => {
                        slugs.insert(slug, i);
                    }
                }
            }
        }
    }

    /// The web addresses that lead to a note besides its own: one for each of its other names.
    pub fn old_slugs(&self, note: &Note) -> Vec<String> {
        let mut slugs: Vec<String> = note
            .aliases
            .iter()
            .map(|alias| slugify(alias))
            .filter(|slug| !slug.is_empty() && *slug != note.slug)
            .collect();
        slugs.sort();
        slugs.dedup();
        slugs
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

    /// The hub that lists the pages of a type: the first that names the type in `lists`.
    pub fn hub_of(&self, kind: NoteType) -> Option<usize> {
        self.notes
            .iter()
            .position(|note| note.kind == NoteType::Hub && note.lists == Some(kind))
    }
}

/// The text of every file, in the order of `files`. A vault is thousands of small files, and on
/// a network drive each one is a wait of its own, so a few threads read at once: reading is all
/// they do, and what they read is put back in order.
fn read_all(root: &Path, files: Vec<String>) -> Result<Vec<(String, String)>> {
    let threads = std::thread::available_parallelism().map_or(1, |count| count.get().min(8));
    let share = files.len().div_ceil(threads).max(1);
    let texts: Vec<Result<Vec<String>>> = std::thread::scope(|scope| {
        let readers: Vec<_> = files
            .chunks(share)
            .map(|part| {
                scope.spawn(move || {
                    part.iter()
                        .map(|rel| fs::read_to_string(root.join(rel)).with_context(|| format!("cannot read {rel}")))
                        .collect::<Result<Vec<String>>>()
                })
            })
            .collect();
        readers
            .into_iter()
            .map(|reader| reader.join().expect("a thread that only reads files does not panic"))
            .collect()
    });
    let mut read = Vec::with_capacity(files.len());
    let mut names = files.into_iter();
    for part in texts {
        for raw in part? {
            read.push((names.next().expect("as many texts as files"), raw));
        }
    }
    Ok(read)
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

    /// Parts of a setup, written as one name or as a list of names.
    fn axes(&mut self, key: &str) -> Vec<Axis> {
        let mut out = Vec::new();
        for name in self.strings(key) {
            match Axis::from_key(&name) {
                Some(axis) if out.contains(&axis) => self.error("bad-value", key, format!("`{key}` names `{name}` twice")),
                Some(axis) => out.push(axis),
                None => self.error(
                    "bad-value",
                    key,
                    format!(
                        "unknown part of a setup \"{name}\" in `{key}`; use one of: {}",
                        Axis::keys(&Axis::ALL)
                    ),
                ),
            }
        }
        out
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

    /// A value from a controlled list.
    fn choice(&mut self, key: &'static str, values: &[(&'static str, &'static str)], required: bool) -> Option<String> {
        let known = || values.iter().map(|(k, _)| *k).collect::<Vec<_>>().join(", ");
        match self.string(key) {
            Some(value) if value_label(values, &value).is_none() => {
                self.error("bad-value", key, format!("unknown {key} \"{value}\"; use one of: {}", known()));
                Some(value)
            }
            // Absent or left empty. A value of the wrong type has already been reported.
            None if required && self.map.get(key).is_none_or(Value::is_null) => {
                self.error("bad-value", key, format!("`{key}` is required: one of {}", known()));
                None
            }
            other => other,
        }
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

    /// The family of a definition that is an entry of the catalogue. The second value says
    /// whether the note names a family that does not exist.
    fn family(&mut self) -> (Option<&'static Family>, bool) {
        let Some(key) = self.string("family") else {
            return (None, false);
        };
        match crate::model::family(&key) {
            Some(family) => (Some(family), false),
            None => {
                self.error(
                    "unknown-family",
                    "family",
                    format!("there is no family \"{key}\"; the families are {}", family_keys()),
                );
                (None, true)
            }
        }
    }

    /// The value that an entry gives a property of its family, if it gives one.
    fn datum(&mut self, prop: &FamilyProp) -> Option<Datum> {
        let key = prop.key;
        let value = self.map.get(key).cloned().filter(|value| !value.is_null())?;
        let found = match &value {
            Value::String(text) => format!("\"{text}\""),
            other => other.to_string(),
        };
        let wrong = format!("`{key}` takes {}, and {found} is not that", crate::schema::form(prop.form));
        let texts = |value: &Value| -> Option<Vec<String>> {
            match value {
                Value::String(text) => Some(vec![text.trim().to_string()]),
                Value::Array(items) => items.iter().map(|item| item.as_str().map(|text| text.trim().to_string())).collect(),
                _ => None,
            }
        };
        let datum = match (prop.form, &value) {
            (Form::YesNo, Value::Bool(yes)) => Some(Datum::YesNo(*yes)),
            (Form::YesNo, Value::String(text)) => match text.trim().to_ascii_lowercase().as_str() {
                "yes" => Some(Datum::YesNo(true)),
                "no" => Some(Datum::YesNo(false)),
                _ => None,
            },
            (Form::Choice(values), Value::String(text)) => value_label(values, text.trim()).map(|_| Datum::Choice(text.trim().to_string())),
            (Form::Choices(values), _) => match texts(&value) {
                Some(keys) if !keys.is_empty() && keys.iter().all(|key| value_label(values, key).is_some()) => {
                    let mut seen = keys.clone();
                    seen.sort();
                    seen.dedup();
                    if seen.len() < keys.len() {
                        self.error("bad-value", key, format!("`{key}` names a value twice"));
                    }
                    Some(Datum::Choices(keys))
                }
                _ => None,
            },
            (Form::Count, Value::Number(number)) => number.as_u64().map(Datum::Count),
            (Form::Amount, Value::Number(number)) => number.as_f64().filter(|x| x.is_finite() && *x >= 0.0).map(Datum::Amount),
            (Form::Amount, Value::String(text))
                if text
                    .trim()
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-')) =>
            {
                text.trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite() && *x >= 0.0)
                    .map(Datum::Amount)
            }
            (Form::Text, Value::String(text)) if !text.trim().is_empty() => Some(Datum::Text(text.trim().to_string())),
            (Form::Text, Value::Number(number)) => Some(Datum::Text(number.to_string())),
            (Form::Month, Value::String(text)) if is_month(text.trim()) => Some(Datum::Month(text.trim().to_string())),
            (Form::Address, Value::String(text))
                if (text.starts_with("https://") || text.starts_with("http://")) && !text.trim().contains(char::is_whitespace) =>
            {
                Some(Datum::Address(text.trim().to_string()))
            }
            (Form::Formula, Value::String(text)) => {
                let tex = text.trim().trim_matches('$').trim().to_string();
                match crate::math::render(&tex, false) {
                    Ok(_) if !tex.is_empty() => Some(Datum::Formula(tex)),
                    Ok(_) => None,
                    Err(why) => {
                        self.error("bad-value", key, format!("`{key}` is not a formula that can be set: {why}"));
                        return None;
                    }
                }
            }
            (Form::Entries { many, .. }, _) => {
                let line = self.line_of(key);
                match texts(&value) {
                    Some(written) if !written.is_empty() => {
                        if !many && written.len() > 1 {
                            self.error("bad-value", key, format!("`{key}` takes a single link"));
                        }
                        let mut links = Vec::new();
                        for text in &written {
                            match parse_wikilink(text) {
                                Some(target) => links.push(LinkRef { target, line }),
                                None => self.error(
                                    "bad-value",
                                    key,
                                    format!(
                                        "`{key}` takes {}, written as quoted wikilinks such as \"[[RMSNorm]]\", and \"{text}\" is not one",
                                        crate::schema::form(prop.form)
                                    ),
                                ),
                            }
                        }
                        return (!links.is_empty()).then_some(Datum::Links(links));
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        if datum.is_none() {
            self.error("bad-value", key, wrong);
        }
        datum
    }
}

/// Whether `s` is a month written as YYYY-MM, or a day written as YYYY-MM-DD.
fn is_month(s: &str) -> bool {
    is_iso_date(s) || is_iso_date(&format!("{s}-01"))
}

pub(crate) fn parse_note(rel: &str, display_path: &str, raw: String, diags: &mut Vec<Diagnostic>) -> Option<Note> {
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
            format!("file names may use only ASCII letters, digits, spaces and - , ' ( ), and a dot between two letters or digits, found \"{name}\"; put typographic titles in the `title` property"),
        );
    } else if name.len() > NAME_MOST {
        p.error(
            "long-file-name",
            "type",
            format!(
                "the name of the note has {} characters, and a name has at most {NAME_MOST}: with a longer one the file cannot be checked out where a path is limited to 260 characters, as on Windows. Name the note by its claim in fewer words; the summary and the statement say the rest",
                name.len()
            ),
        );
    }

    // A definition with a `family` is an entry of the catalogue, and has the properties of its
    // family besides those of every definition.
    let (family, unknown_family) = if kind == NoteType::Definition { p.family() } else { (None, false) };

    // Unknown properties are almost always typos.
    let mut allowed = allowed_keys(kind);
    if let Some(family) = family {
        allowed.extend(family.props().map(|prop| prop.key));
    }
    let unknown: Vec<String> = p.map.keys().filter(|k| !allowed.contains(&k.as_str())).cloned().collect();
    for key in unknown {
        let owners = families_with(&key);
        if kind == NoteType::Definition && !owners.is_empty() && unknown_family {
            // The family is misspelt, and that is reported already.
            continue;
        }
        let message = match family {
            Some(family) => format!(
                "`{key}` is not a property of the family \"{}\" (its properties: {}; and those of every definition: {})",
                family.key,
                family.keys(),
                allowed_keys(kind).join(", ")
            ),
            None if kind == NoteType::Definition && !owners.is_empty() => format!(
                "`{key}` is a property of the entries of the catalogue in the family {}: give the definition its `family` first",
                owners.join(", ")
            ),
            None => format!(
                "`{key}` is not a property of {} notes (allowed: {})",
                kind.key(),
                allowed.join(", ")
            ),
        };
        p.error("unknown-property", &key, message);
    }
    let values: Vec<Option<Datum>> = match family {
        Some(family) => family.props().map(|prop| p.datum(prop)).collect(),
        None => Vec::new(),
    };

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

    let status_values: &[(&str, &str)] = if kind == NoteType::Conjecture {
        &CONJECTURE_STATUS_VALUES
    } else {
        &STATUS_VALUES
    };
    let status_required = matches!(
        kind,
        NoteType::Concept | NoteType::Phenomenon | NoteType::OpenProblem | NoteType::Conjecture
    );
    let status = p.choice("status", status_values, status_required);
    let review = p.choice(
        "review",
        &REVIEW_VALUES,
        kind.is_knowledge() || kind.is_statement() || kind == NoteType::Paper,
    );

    let mut links: Vec<Vec<LinkRef>> = Vec::with_capacity(LINK_PROPS.len());
    for prop in &LINK_PROPS {
        let values = if prop.on.contains(&kind) { p.links(prop.key) } else { Vec::new() };
        if prop.single && values.len() > 1 {
            p.error("bad-property", prop.key, format!("`{}` takes a single link", prop.key));
        }
        links.push(values);
    }
    if kind.is_knowledge() && links[link_prop("home")].is_empty() {
        p.error(
            "no-home",
            "home",
            "`home` is required: the hub page this note belongs to, for example \"[[Generalization]]\"".to_string(),
        );
    }

    // Statements: how the claim is known and where it comes from.
    let rigor = p.choice("rigor", &RIGOR_VALUES, kind == NoteType::Result);
    let result_kind = if kind == NoteType::Result {
        p.choice("kind", &RESULT_KIND_VALUES, false)
    } else {
        None
    };
    if result_kind.is_some() && rigor.as_deref().is_some_and(|r| r != "proved") {
        p.error(
            "bad-property",
            "kind",
            "`kind` names a proved result (theorem, proposition, lemma, corollary); remove it or set `rigor: proved`".to_string(),
        );
    }
    let provenance = p.choice(
        "provenance",
        &PROVENANCE_VALUES,
        matches!(kind, NoteType::Result | NoteType::Conjecture),
    );
    let locator = p.string("locator");
    let author = p.string("author");
    let date = p.string("date");
    if kind.is_statement() {
        let has_source = !links[link_prop("source")].is_empty();
        if provenance.as_deref() == Some("original") {
            if has_source || locator.is_some() {
                p.error(
                    "bad-provenance",
                    "source",
                    "an original statement has no `source` or `locator`; cite related work in the text".to_string(),
                );
            }
            if author.as_deref().is_none_or(str::is_empty) {
                p.error(
                    "bad-provenance",
                    "author",
                    "`author` is required for an original statement: your name, or the model and version that wrote it".to_string(),
                );
            }
            if !date.as_deref().is_some_and(is_iso_date) {
                p.error(
                    "bad-provenance",
                    "date",
                    "`date` is required for an original statement, as \"YYYY-MM-DD\" in quotes".to_string(),
                );
            }
            if links[link_prop("about")].is_empty() {
                p.error(
                    "bad-provenance",
                    "about",
                    "`about` is required for an original statement: the article or articles it belongs with, so that readers can find it"
                        .to_string(),
                );
            }
            if matches!(review.as_deref(), Some("source-checked")) {
                p.error(
                    "bad-review",
                    "review",
                    "an original statement has no source to check; a second contributor sets `independently-checked`".to_string(),
                );
            }
        } else {
            if author.is_some() || date.is_some() {
                p.error(
                    "bad-provenance",
                    "author",
                    "`author` and `date` belong to original statements; a published one names its `source`".to_string(),
                );
            }
            if !has_source && matches!(kind, NoteType::Result | NoteType::Conjecture) && provenance.is_some() {
                p.error(
                    "no-source",
                    "source",
                    "`source` is required for a published statement: the paper note it comes from, for example \"[[hastie2022surprises]]\""
                        .to_string(),
                );
            }
            if locator.is_some() && !has_source {
                p.error("bad-property", "locator", "`locator` needs a `source`".to_string());
            }
            if matches!(review.as_deref(), Some("independently-checked")) {
                p.error(
                    "bad-review",
                    "review",
                    "`independently-checked` is for original statements; a published one becomes `source-checked`".to_string(),
                );
            }
        }
    } else if matches!(review.as_deref(), Some("independently-checked")) {
        p.error(
            "bad-review",
            "review",
            "`independently-checked` is for original statements".to_string(),
        );
    }

    // What a definition defines, and which part of a setup a condition fixes.
    let definition_kind = if kind == NoteType::Definition {
        p.choice("kind", &DEFINITION_KIND_VALUES, false)
    } else {
        None
    };
    if kind == NoteType::Definition && p.map.get("kind").is_none_or(Value::is_null) {
        p.error(
            "no-kind",
            "type",
            "a definition says what it defines: add `kind:` with one of object, quantity, property, procedure".to_string(),
        );
    }
    let axes = p.axes("axis");
    if !axes.is_empty() && definition_kind.as_deref() == Some("quantity") {
        p.error(
            "bad-property",
            "axis",
            "a quantity is measured in a setup and is no part of one: remove `axis`, or give the definition another `kind`".to_string(),
        );
    }
    if let Some(family) = family {
        if family.needs_axis && axes.is_empty() && p.map.get("axis").is_none_or(Value::is_null) {
            p.error(
                "no-axis",
                "family",
                format!(
                    "an entry of the family \"{}\" is part of a setup: add `axis:`, usually {}",
                    family.key,
                    family.axis.iter().map(|axis| axis.key()).collect::<Vec<_>>().join(", ")
                ),
            );
        }
        if links[link_prop("source")].is_empty() && provenance.as_deref() != Some("original") {
            p.error(
                "no-source",
                "family",
                "an entry of the catalogue names its `source`: the paper, report or page that introduces or describes it, as a paper note"
                    .to_string(),
            );
        }
    } else if kind == NoteType::Definition && !unknown_family {
        for key in ["variant-of", "built-from"] {
            if !links[link_prop(key)].is_empty() {
                p.error(
                    "unknown-property",
                    key,
                    format!("`{key}` links entries of the catalogue: give the definition its `family` first"),
                );
            }
        }
    }
    if kind == NoteType::Assumption && axes.len() > 2 {
        p.error(
            "bundled-assumption",
            "axis",
            format!(
                "an assumption is one condition, and this one restricts {} parts of the setup: write each condition as a note of its own, and keep this note without `axis` as the list of them if the source treats them as one",
                axes.len()
            ),
        );
    }
    // What a result does not depend on, and what its source does not say.
    let independent_of = p.axes("independent-of");
    let unreported = p.axes("unreported");
    for (key, list) in [("independent-of", &independent_of), ("unreported", &unreported)] {
        if list.contains(&Axis::Trajectory) {
            p.error(
                "bad-value",
                key,
                format!("`trajectory` is no part of the setup, and `{key}` lists parts of the setup: a statement that assumes nothing about the run names no condition there"),
            );
        }
    }
    if !independent_of.is_empty() && rigor.as_deref() == Some("empirical") {
        p.error(
            "bad-property",
            "independent-of",
            "an observation was made in the setups that were tried, and does not show that a part of the setup is free: name the conditions that were tried, or list the part under `unreported` if the source does not say".to_string(),
        );
    }
    if !unreported.is_empty() && rigor.as_deref() != Some("empirical") {
        p.error(
            "bad-property",
            "unreported",
            "`unreported` is for an empirical result whose source does not say how a part of the setup was chosen; a result that holds whatever is chosen there lists the part under `independent-of`".to_string(),
        );
    }
    if let Some(axis) = independent_of.iter().find(|axis| unreported.contains(axis)) {
        p.error(
            "bad-property",
            "unreported",
            format!("`{}` is listed under both `independent-of` and `unreported`", axis.key()),
        );
    }

    // Who checked the page. A review state that says somebody did names that somebody, and
    // for an original statement it is not the author.
    let checked_by = p.string("checked-by");
    let same = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    // A state that this kind of page cannot have is reported above, and once is enough.
    let original = provenance.as_deref() == Some("original");
    let state_fits = match review.as_deref() {
        Some("source-checked") => !original,
        Some("independently-checked") => original,
        _ => true,
    };
    match (review.as_deref(), checked_by.as_deref()) {
        _ if !state_fits => {}
        (Some(state @ ("source-checked" | "independently-checked" | "expert-reviewed")), None | Some("")) => p.error(
            "bad-review",
            "checked-by",
            format!("`checked-by` is required with `review: {state}`: the person, or the model and its version, who checked the page"),
        ),
        (Some("stub" | "draft") | None, Some(_)) => p.error(
            "bad-review",
            "checked-by",
            "`checked-by` goes with a `review` that says the page has been checked; set both in the same change".to_string(),
        ),
        (_, Some(checker)) if author.as_deref().is_some_and(|author| same(author, checker)) => p.error(
            "bad-review",
            "checked-by",
            "an original statement is checked by somebody other than its author".to_string(),
        ),
        _ => {}
    }

    // The experiment behind the statement.
    let experiment = p.string("experiment");
    if let Some(id) = &experiment
        && dlt_experiments::find(id).is_none()
    {
        let known: Vec<&str> = dlt_experiments::all().iter().map(|experiment| experiment.id).collect();
        p.error(
            "unknown-experiment",
            "experiment",
            format!("there is no experiment `{id}`; `dlt experiments` lists them: {}", known.join(", ")),
        );
    }

    // The picture of the page.
    let image = p.string("image");
    if let Some(id) = &image
        && dlt_figures::find(id).is_none()
    {
        let known: Vec<&str> = dlt_figures::all().iter().map(|figure| figure.id).collect();
        p.error(
            "unknown-image",
            "image",
            format!("there is no figure `{id}`; `dlt figures` lists them: {}", known.join(", ")),
        );
    }

    // What a hub plans the pages on its list to be.
    let lists = p.string("lists").and_then(|key| {
        let kind = NoteType::from_key(&key).filter(|kind| kind.is_plannable());
        if kind.is_none() {
            p.error(
                "bad-lists",
                "lists",
                format!(
                    "`lists` names the type of the pages that the hub lists, and \"{key}\" is no type of article; the types are {}, and path for learning paths",
                    article_keys()
                ),
            );
        }
        kind
    });

    // The symbol of a hub: a short formula, shown beside its name.
    let symbol = p.string("symbol").map(|tex| tex.trim().to_string());
    if let Some(tex) = &symbol {
        if tex.is_empty() || tex.chars().count() > SYMBOL_LENGTH {
            p.error(
                "bad-symbol",
                "symbol",
                format!(
                    "`symbol` is a short formula in LaTeX, of at most {SYMBOL_LENGTH} characters and without dollar signs, such as \\nabla"
                ),
            );
        } else if let Err(why) = crate::math::render(tex, false) {
            p.error("bad-symbol", "symbol", format!("`symbol` is not a formula that can be set: {why}"));
        }
    }

    // Bibliographic data. A name without a letter or a digit is no author: a registry that reads
    // "BigScience Workshop: Teven Le Scao" gives the colon as an author of its own.
    let mut authors = p.strings("authors");
    if let Some(stray) = authors.iter().find(|name| !name.chars().any(char::is_alphanumeric)).cloned() {
        let line = p.line_of("authors");
        p.diags.push(Diagnostic::warning(
            "nameless-author",
            p.path,
            Some(line),
            format!(
                "`authors` lists \"{stray}\", which is no name: the record of a paper by a group gives the colon after the group's name as an author. Take it out of the list"
            ),
        ));
        authors.retain(|name| name.chars().any(char::is_alphanumeric));
    }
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

    let note = Note {
        display_path: display_path.to_string(),
        slug: slugify(&name),
        name,
        kind,
        title,
        aliases,
        summary,
        status,
        review,
        links,
        rigor,
        result_kind,
        definition_kind,
        family,
        values,
        axes,
        independent_of,
        unreported,
        provenance,
        locator,
        author,
        date,
        checked_by,
        experiment,
        image,
        figures: Vec::new(),
        lists,
        symbol,
        authors,
        year,
        venue,
        arxiv,
        doi,
        url,
        cite: String::new(),
        body: body.to_string(),
        body_line,
        raw: String::new(),
    };

    // The body of a statement note: the statement first, and for original work its support.
    if kind.is_statement() {
        if note.statement_parts().statement.trim().is_empty() {
            p.diags.push(Diagnostic::error(
                "empty-statement",
                display_path,
                Some(body_line),
                "the note must open with the statement itself, before any heading".to_string(),
            ));
        }
        if note.is_original() && kind == NoteType::Result {
            let (section, what) = match note.rigor.as_deref() {
                Some("proved") => ("Proof", "a complete proof"),
                Some("heuristic") => ("Derivation", "the derivation"),
                _ => ("Method", "how the experiment was run, in enough detail to repeat it"),
            };
            if !note.has_section(section) {
                p.diags.push(Diagnostic::error(
                    "unsupported-original",
                    display_path,
                    Some(body_line),
                    format!("an original result of this rigor needs a `## {section}` section giving {what}"),
                ));
            }
            if note.rigor.as_deref() == Some("empirical") && note.experiment.is_none() {
                p.diags.push(Diagnostic::error(
                    "unsupported-original",
                    display_path,
                    Some(1),
                    "an original empirical result names its `experiment`: the computation in `crates/dlt-experiments` that measures \
                     what it says and is run again on every change. A finding that cannot be rerun there is recorded as a conjecture"
                        .to_string(),
                ));
            }
        }
        if note.is_original() && kind == NoteType::Conjecture && !note.has_section("Evidence") {
            p.diags.push(Diagnostic::error(
                "unsupported-original",
                display_path,
                Some(body_line),
                "an original conjecture needs a `## Evidence` section: what speaks for it, in enough detail to check, and how far that reaches"
                    .to_string(),
            ));
        }
    }
    Some(Note { raw, ..note })
}

/// Whether pages of this type have a picture: the articles, the statements and the hubs.
/// The `figure` blocks of a note: the line of each opening fence, counted from 1, and what
/// the block holds. A block inside another fenced block, such as an example of one in a page
/// of rules, is text and defines nothing.
pub fn figure_blocks(raw: &str) -> Vec<(usize, String)> {
    let mut blocks = Vec::new();
    let mut open: Option<(usize, String)> = None;
    // The fence of another block that is open: its character and its length.
    let mut other: Option<(char, usize)> = None;
    let fence = |line: &str| -> Option<(char, usize)> {
        let line = line.trim_start();
        let c = line.chars().next().filter(|c| *c == '`' || *c == '~')?;
        let length = line.chars().take_while(|d| *d == c).count();
        (length >= 3).then_some((c, length))
    };
    for (k, line) in raw.lines().enumerate() {
        if let Some((start, spec)) = &mut open {
            if line.trim_end() == "```" {
                blocks.push((*start, std::mem::take(spec)));
                open = None;
            } else {
                spec.push_str(line);
                spec.push('\n');
            }
        } else if let Some((c, length)) = other {
            // A closing fence is the same character, at least as long, and nothing after it.
            if fence(line).is_some_and(|(d, n)| d == c && n >= length) && line.trim().chars().all(|d| d == c) {
                other = None;
            }
        } else if line.trim_end() == "```figure" {
            open = Some((k + 1, String::new()));
        } else if let Some(found) = fence(line) {
            other = Some(found);
        }
    }
    blocks
}

#[cfg(test)]
mod figure_block_tests {
    use super::figure_blocks;

    #[test]
    fn a_figure_block_is_found_where_it_stands_and_not_inside_another() {
        let raw = "---\ntype: result\n---\nText.\n\n```figure\nid: a\nx: b\n```\n\n````markdown\n```figure\nid: example\n```\n````\n\n~~~\n```figure\n~~~\n```figure\nid: c\n```\n";
        assert_eq!(figure_blocks(raw), [(6, "id: a\nx: b\n".to_string()), (20, "id: c\n".to_string())]);
    }
}

pub fn has_picture(kind: NoteType) -> bool {
    kind.is_knowledge() || kind.is_statement() || kind == NoteType::Hub
}

/// The lines of a template that are instructions to the author: its sentences of text, and the
/// first line of each of its comments. Headings, short lines and the properties are not.
fn placeholders(template: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut dashes = 0;
    let mut comment = false;
    for line in template.lines() {
        let text = line.trim();
        if dashes < 2 {
            dashes += usize::from(text == "---");
            continue;
        }
        let opens = !comment && text.starts_with("<!--");
        if (opens || !comment) && text.len() >= 20 && !text.starts_with('#') {
            out.push(text.to_string());
        }
        if opens || comment {
            comment = !text.contains("-->");
        }
    }
    out
}

/// Whether `s` is a calendar date written as YYYY-MM-DD.
fn is_iso_date(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    let [y, m, d] = parts.as_slice() else { return false };
    let number = |t: &str, len: usize| if t.len() == len { t.parse::<u32>().ok() } else { None };
    matches!(
        (number(y, 4), number(m, 2), number(d, 2)),
        (Some(1900..=2100), Some(1..=12), Some(1..=31))
    )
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
/// The most characters that the name of a note has. The name is the name of its file, and a
/// path of more than 260 characters cannot be checked out on Windows as Git is set up there:
/// the folder of the wiki, the folder of the type and the extension take about twenty of them,
/// and the folder that a reader clones the repository into takes the rest.
pub const NAME_MOST: usize = 150;

pub fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.trim() == name
        && name.chars().all(|c| c.is_ascii_alphanumeric() || " -,'().".contains(c))
        && name.chars().any(|c| c.is_ascii_alphanumeric())
        && dots_between_letters(name)
}

/// A dot in a name stands between two letters or digits, as in a version number ("DeepSeek-V3.1",
/// "Claude Opus 4.5"), so that it can never be taken for the start of a file's extension or a
/// folder that is hidden.
fn dots_between_letters(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.iter().enumerate().all(|(i, &b)| {
        b != b'.' || (i > 0 && i + 1 < bytes.len() && bytes[i - 1].is_ascii_alphanumeric() && bytes[i + 1].is_ascii_alphanumeric())
    })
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
    fn dates() {
        assert!(is_iso_date("2026-12-08"));
        assert!(!is_iso_date("2026-13-08"));
        assert!(!is_iso_date("8 December 2026"));
    }

    #[test]
    fn front_matter_split_reports_body_line() {
        let (yaml, body, line) = split_front_matter("---\ntype: hub\n---\nBody\n").unwrap();
        assert_eq!((yaml, body, line), ("type: hub\n", "Body\n", 4));
        assert!(split_front_matter("no front matter").is_none());
    }
}

#[cfg(test)]
mod name_tests {
    use super::is_valid_name;

    #[test]
    fn names_may_have_a_dot_between_letters() {
        assert!(is_valid_name("DeepSeek-V3.1"));
        assert!(is_valid_name("Claude Opus 4.5"));
        assert!(is_valid_name("BitNet b1.58 2B4T"));
        assert!(!is_valid_name("Version 3."));
        assert!(!is_valid_name(".hidden"));
        assert!(!is_valid_name("A..B"));
        assert!(!is_valid_name("Name .md"));
    }
}
