//! The wiki's notation: which symbol means what, and where.
//!
//! Symbols are declared in lists of the form `- $symbol$ — what it stands for.` A list in a
//! notation note (`notation/`) fixes the symbol for the whole wiki. A list in a `[!notation]`
//! callout of any other note declares symbols for that note and for the notes that build on
//! it. Every symbol in every formula must have a declaration in reach, so no formula can use
//! a letter that the reader has not been told the meaning of, and no note can quietly give a
//! wiki-wide symbol another meaning.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::model::{Diagnostic, NoteType};
use crate::render::Formula;
use crate::tex::{self, Pattern};
use crate::vault::Vault;

/// One declared symbol.
#[derive(Clone, Debug)]
pub struct Entry {
    /// The name by which a page refers to the symbol and under which the site keeps its
    /// preview: made of the note that declares it and its spelling, so that it is the same in
    /// every build, whatever else the wiki declares. See [`tag`].
    pub tag: String,
    /// The note that declares it.
    pub note: usize,
    pub line: usize,
    /// The spelling formulas are matched against, such as `\hat{\beta}` or `\psi_{1}`.
    pub key: String,
    /// The formula as written in the list, such as `f(x; \theta)`.
    pub tex: String,
    /// What the symbol stands for, as Markdown.
    pub meaning: String,
    /// Declared in a notation note, and therefore the same on every page.
    pub global: bool,
    /// The heading the entry stands under.
    pub section: String,
}

/// A spelling the wiki does not use, and the one it uses instead.
#[derive(Clone, Debug)]
pub struct Spelling {
    pub note: usize,
    pub line: usize,
    pub bad: String,
    /// The replacement, as Markdown.
    pub good: String,
    pub reason: String,
    pattern: Pattern,
}

#[derive(Default)]
pub struct Notation {
    pub entries: Vec<Entry>,
    pub spellings: Vec<Spelling>,
    /// Wiki-wide symbols by key.
    global: HashMap<String, usize>,
    /// For each note, the entries it declares for itself.
    pub local: Vec<Vec<usize>>,
    /// For each note, the meaning of every symbol that is not wiki-wide: its own declarations
    /// and those of the notes it builds on.
    pub scopes: Vec<BTreeMap<String, usize>>,
    /// For each entry, the notes whose formulas use it.
    pub used_by: Vec<BTreeSet<usize>>,
    /// For each note, the entries it declares or uses, once each.
    pub by_note: Vec<Vec<usize>>,
}

impl Notation {
    /// The declaration that gives `key` its meaning in `note`.
    pub fn resolve(&self, note: usize, key: &str) -> Option<usize> {
        self.global
            .get(key)
            .or_else(|| self.scopes.get(note).and_then(|scope| scope.get(key)))
            .copied()
    }

    /// The wiki-wide entries, in the order the notation notes list them.
    pub fn global_entries(&self) -> impl Iterator<Item = (usize, &Entry)> {
        self.entries.iter().enumerate().filter(|(_, e)| e.global)
    }
}

const ENTRY_FORM: &str = "write a notation entry as `- $symbol$ — what it stands for.`";

/// Split `$a$, $b$ — meaning` into its formulas and its meaning.
/// The name of a symbol: ten letters and digits from the address of the note that declares it
/// and the spelling that formulas are matched against. A page that shows the symbol carries
/// the name in its markup, so a name that depended on how many symbols the wiki has, as a
/// running number does, would change nearly every page whenever a symbol is added anywhere.
///
/// Two symbols get the same name once in 10^14 pairs. `taken` holds the names in use: the later
/// of two such symbols is named again, from its first name.
fn tag(slug: &str, key: &str, taken: &mut BTreeSet<String>) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut source = format!("{slug}\u{1f}{key}");
    loop {
        // FNV-1a, folded to 48 bits.
        let mut print = 0xcbf2_9ce4_8422_2325_u64;
        for byte in source.bytes() {
            print = (print ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        let mut rest = (print ^ (print >> 48)) & 0xffff_ffff_ffff;
        let mut name = [b'0'; 10];
        for digit in name.iter_mut().rev() {
            *digit = DIGITS[(rest % 36) as usize];
            rest /= 36;
        }
        let name = String::from_utf8_lossy(&name).into_owned();
        if taken.insert(name.clone()) {
            return name;
        }
        source = name;
    }
}

fn parse_entry(item: &str) -> Result<(Vec<String>, String), String> {
    let mut formulas = Vec::new();
    let mut rest = item;
    loop {
        let Some(after) = rest.strip_prefix('$').filter(|after| !after.starts_with('$')) else {
            return Err(ENTRY_FORM.to_string());
        };
        let Some(end) = after.find('$') else {
            return Err("the formula is not closed with `$`".to_string());
        };
        let formula = after[..end].trim();
        if formula.is_empty() {
            return Err(ENTRY_FORM.to_string());
        }
        formulas.push(formula.to_string());
        rest = &after[end + 1..];
        match rest.strip_prefix(", ").or_else(|| rest.strip_prefix(" and ")) {
            Some(more) if more.starts_with('$') => rest = more,
            _ => break,
        }
    }
    match rest.strip_prefix(" — ").map(str::trim) {
        Some(meaning) if !meaning.is_empty() => Ok((formulas, meaning.to_string())),
        _ => Err(format!("{ENTRY_FORM}, with a long dash between the two")),
    }
}

/// Split `` `bad` → `good` — reason `` into its three parts.
fn parse_spelling(item: &str) -> Option<(String, String, String)> {
    let after = item.strip_prefix('`')?;
    let end = after.find('`')?;
    let bad = after[..end].trim();
    let rest = after[end + 1..].trim_start().strip_prefix('→')?.trim();
    let (good, reason) = match rest.split_once(" — ") {
        Some((good, reason)) => (good.trim(), reason.trim()),
        None => (rest, ""),
    };
    (!bad.is_empty() && !good.is_empty()).then(|| (bad.to_string(), good.to_string(), reason.to_string()))
}

/// Read every declaration in the vault. Scopes and uses are filled in by [`check`].
pub fn load(vault: &Vault, diags: &mut Vec<Diagnostic>) -> Notation {
    let mut notation = Notation {
        by_note: vec![Vec::new(); vault.notes.len()],
        local: vec![Vec::new(); vault.notes.len()],
        scopes: vec![BTreeMap::new(); vault.notes.len()],
        ..Notation::default()
    };
    let mut tags = BTreeSet::new();
    // Notation notes first, so that a clash is reported on the note that redefines a symbol.
    let mut order: Vec<usize> = (0..vault.notes.len()).collect();
    order.sort_by_key(|&i| vault.notes[i].kind != NoteType::Notation);

    for idx in order {
        let note = &vault.notes[idx];
        // Project pages show the syntax in examples; they declare nothing.
        if note.kind == NoteType::Meta {
            continue;
        }
        let registry = note.kind == NoteType::Notation;
        let mut fence: Option<&str> = None;
        let mut in_comment = false;
        let mut in_block = false;
        let mut section = String::new();
        for (offset, raw) in note.body.lines().enumerate() {
            let line = note.body_line + offset;
            let trimmed = raw.trim_start();
            // What is commented out declares nothing.
            if in_comment || (fence.is_none() && trimmed.starts_with("<!--")) {
                in_comment = !raw.contains("-->");
                continue;
            }
            if let Some(mark) = ["```", "~~~"].into_iter().find(|mark| trimmed.starts_with(mark)) {
                fence = match fence {
                    None => Some(mark),
                    Some(open) if open == mark => None,
                    open => open,
                };
                continue;
            }
            if fence.is_some() {
                continue;
            }
            let item = if registry {
                if trimmed.starts_with('#') {
                    section = trimmed.trim_start_matches('#').trim().to_string();
                }
                trimmed.strip_prefix("- ")
            } else {
                let Some(quoted) = trimmed.strip_prefix('>').map(str::trim) else {
                    in_block = false;
                    continue;
                };
                if quoted.to_ascii_lowercase().starts_with("[!notation]") {
                    in_block = true;
                    continue;
                }
                if !in_block || quoted.is_empty() {
                    continue;
                }
                match quoted.strip_prefix("- ") {
                    Some(item) => Some(item),
                    None => {
                        diags.push(Diagnostic::error(
                            "bad-notation-entry",
                            &note.display_path,
                            Some(line),
                            format!("a notation block holds only its entries: {ENTRY_FORM}"),
                        ));
                        continue;
                    }
                }
            };
            let Some(item) = item else { continue };

            if registry && item.starts_with('`') {
                match parse_spelling(item).and_then(|(bad, good, reason)| Pattern::new(&bad).map(|p| (bad, good, reason, p))) {
                    Some((bad, good, reason, pattern)) => notation.spellings.push(Spelling {
                        note: idx,
                        line,
                        bad,
                        good,
                        reason,
                        pattern,
                    }),
                    None => diags.push(Diagnostic::error(
                        "bad-spelling-rule",
                        &note.display_path,
                        Some(line),
                        "write a spelling rule as ``- `unwanted` → `wanted` — reason.``".to_string(),
                    )),
                }
                continue;
            }
            if registry && !item.starts_with('$') {
                // Ordinary list items are allowed in a notation note.
                continue;
            }
            let (formulas, meaning) = match parse_entry(item) {
                Ok(parsed) => parsed,
                Err(message) => {
                    diags.push(Diagnostic::error("bad-notation-entry", &note.display_path, Some(line), message));
                    continue;
                }
            };
            for formula in formulas {
                let Some(key) = tex::head(&formula) else {
                    diags.push(Diagnostic::error(
                        "bad-notation-entry",
                        &note.display_path,
                        Some(line),
                        format!("`${formula}$` contains no symbol to declare"),
                    ));
                    continue;
                };
                let earlier = notation
                    .global
                    .get(&key)
                    .copied()
                    .or_else(|| notation.local[idx].iter().copied().find(|&e| notation.entries[e].key == key));
                if let Some(earlier) = earlier {
                    let first = &notation.entries[earlier];
                    let (code, message) = if first.global && !registry {
                        (
                            "reserved-symbol",
                            format!(
                                "`${key}$` has one meaning throughout the wiki ({}, in [[{}]]) and cannot be given another here; choose a different symbol",
                                first.meaning, vault.notes[first.note].name
                            ),
                        )
                    } else {
                        (
                            "duplicate-symbol",
                            format!(
                                "`${key}$` is already declared in [[{}]], line {}",
                                vault.notes[first.note].name, first.line
                            ),
                        )
                    };
                    diags.push(Diagnostic::error(code, &note.display_path, Some(line), message));
                    continue;
                }
                let entry = notation.entries.len();
                notation.by_note[idx].push(entry);
                notation.entries.push(Entry {
                    tag: tag(&note.slug, &key, &mut tags),
                    note: idx,
                    line,
                    key: key.clone(),
                    tex: formula,
                    meaning: meaning.clone(),
                    global: registry,
                    section: section.clone(),
                });
                if registry {
                    notation.global.insert(key, entry);
                } else {
                    notation.local[idx].push(entry);
                }
            }
        }
    }
    notation.used_by = vec![BTreeSet::new(); notation.entries.len()];
    notation
}

/// Check every formula against the declarations in reach. `builds_on[i]` lists the notes whose
/// declarations note `i` may use: the statements it embeds and depends on, directly or not.
pub fn check(vault: &Vault, notation: &mut Notation, builds_on: &[Vec<usize>], formulas: &[Vec<Formula>], diags: &mut Vec<Diagnostic>) {
    for (idx, note) in vault.notes.iter().enumerate() {
        if note.kind == NoteType::Meta {
            continue;
        }
        // Own declarations first: they give a symbol its meaning in the note's own text, whatever
        // the notes in reach say. Two notes in reach that give a symbol the note does not declare
        // different meanings leave its text unclear, but only where the text uses the symbol:
        // each embedded statement is shown with the meanings of its own reach.
        let mut scope: BTreeMap<String, usize> = BTreeMap::new();
        let mut clashes: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for source in std::iter::once(idx).chain(builds_on[idx].iter().copied()) {
            for &entry in &notation.local[source] {
                let declared = &notation.entries[entry];
                match scope.get(&declared.key) {
                    None => {
                        scope.insert(declared.key.clone(), entry);
                    }
                    Some(&first) if notation.entries[first].note != idx && notation.entries[first].meaning != declared.meaning => {
                        clashes.entry(declared.key.clone()).or_insert((first, entry));
                    }
                    Some(_) => {}
                }
            }
        }
        notation.scopes[idx] = scope;

        let mut unknown: BTreeSet<String> = BTreeSet::new();
        let mut unwanted: BTreeSet<usize> = BTreeSet::new();
        for formula in &formulas[idx] {
            for (s, spelling) in notation.spellings.iter().enumerate() {
                if spelling.pattern.occurs_in(&formula.tex) && unwanted.insert(s) {
                    let reason = if spelling.reason.is_empty() {
                        String::new()
                    } else {
                        format!(" ({})", spelling.reason.trim_end_matches('.'))
                    };
                    diags.push(Diagnostic::error(
                        "unwanted-spelling",
                        &note.display_path,
                        Some(formula.line),
                        format!(
                            "this wiki writes {} where the formula has `{}`{reason}; see [[{}]]",
                            spelling.good, spelling.bad, vault.notes[spelling.note].name
                        ),
                    ));
                }
            }
            let atoms = tex::atoms(&formula.tex, &|key| notation.resolve(idx, key).is_some());
            for atom in atoms {
                match notation.resolve(idx, &atom.key).filter(|_| atom.known) {
                    Some(entry) => {
                        if notation.used_by[entry].insert(idx) && notation.entries[entry].note != idx {
                            notation.by_note[idx].push(entry);
                        }
                        if let Some((first, other)) = clashes.remove(&atom.key) {
                            let (first, other) = (&notation.entries[first], &notation.entries[other]);
                            diags.push(Diagnostic::warning(
                                "notation-clash",
                                &note.display_path,
                                Some(formula.line),
                                format!(
                                    "`${}$` has two meanings here: \"{}\" (from [[{}]]) and \"{}\" (from [[{}]]); declare which this note means, or rename one of them",
                                    atom.key,
                                    first.meaning,
                                    vault.notes[first.note].name,
                                    other.meaning,
                                    vault.notes[other.note].name
                                ),
                            ));
                        }
                    }
                    None => {
                        if unknown.insert(atom.key.clone()) {
                            diags.push(Diagnostic::error(
                                "undeclared-symbol",
                                &note.display_path,
                                Some(formula.line),
                                format!(
                                    "`${}$` has no declared meaning here: use the wiki's symbol for this quantity (see [[Notation]]), or declare it with `- ${}$ — what it stands for.` in a `> [!notation]` block of this note",
                                    atom.key, atom.key
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries() {
        assert_eq!(
            parse_entry("$n$ — number of training examples.").unwrap(),
            (vec!["n".to_string()], "number of training examples.".to_string())
        );
        let (formulas, meaning) = parse_entry(r"$\psi_1 = N/d$, $\psi_2 = n/d$ — the two ratios.").unwrap();
        assert_eq!(formulas, [r"\psi_1 = N/d", r"\psi_2 = n/d"]);
        assert_eq!(meaning, "the two ratios.");
        assert!(parse_entry("$n$ - number of training examples.").is_err());
        assert!(parse_entry("$n$ —").is_err());
        assert!(parse_entry("n — number").is_err());
        assert!(parse_entry("$n — number").is_err());
    }

    #[test]
    fn a_symbol_is_named_by_its_note_and_its_spelling() {
        let mut taken = BTreeSet::new();
        let name = tag("ridge-regression", r"\hat{\beta}", &mut taken);
        // The same in every build: a page that shows the symbol carries this name.
        assert_eq!(name, "2pyxhxfd7f");
        assert_ne!(tag("ridge-regression", r"\lambda", &mut taken), name);
        assert_ne!(tag("lasso", r"\hat{\beta}", &mut taken), name);
        // Two symbols never share a name: the later one is named again.
        let again = tag("ridge-regression", r"\hat{\beta}", &mut taken);
        assert_ne!(again, name);
        assert!(again.len() == 10 && again.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()));
    }

    #[test]
    fn spellings() {
        assert_eq!(
            parse_spelling(r"`^T` → `^\top` — the transpose."),
            Some(("^T".to_string(), r"`^\top`".to_string(), "the transpose.".to_string()))
        );
        assert_eq!(
            parse_spelling(r"`\epsilon` → `\varepsilon`"),
            Some((r"\epsilon".to_string(), r"`\varepsilon`".to_string(), String::new()))
        );
        assert_eq!(parse_spelling("`x` and `y`"), None);
    }
}
