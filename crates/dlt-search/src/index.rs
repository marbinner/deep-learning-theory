//! The index: every page with what names it, and for every word the pages that have it.

use std::collections::BTreeMap;

use crate::text::{is_small, stem, terms, words};

/// What a reader narrows a search to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    /// An article or a hub.
    Page,
    /// A definition, an assumption, a result or a conjecture.
    Statement,
    Paper,
    Figure,
    /// A page that a hub plans and nobody has written.
    Planned,
    /// A page of the site that is not a note: the bibliography, the graph and so on.
    Site,
}

impl Group {
    pub const ALL: [Group; 6] = [
        Group::Page,
        Group::Statement,
        Group::Paper,
        Group::Figure,
        Group::Planned,
        Group::Site,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Group::Page => "page",
            Group::Statement => "statement",
            Group::Paper => "paper",
            Group::Figure => "figure",
            Group::Planned => "planned",
            Group::Site => "site",
        }
    }

    /// What a reader calls several of them.
    pub fn plural(self) -> &'static str {
        match self {
            Group::Page => "Pages",
            Group::Statement => "Statements",
            Group::Paper => "Papers",
            Group::Figure => "Figures",
            Group::Planned => "Not written yet",
            Group::Site => "Parts of the site",
        }
    }

    pub fn from_key(key: &str) -> Option<Group> {
        Group::ALL.into_iter().find(|group| group.key() == key)
    }
}

/// Where a word stands in what is known of a page. The earlier, the more a match counts.
pub const TITLE: u8 = 1;
pub const ALIAS: u8 = 2;
/// Other words that name it: the authors, the year and the citation key of a paper.
pub const NAMES: u8 = 4;
pub const HEADING: u8 = 8;
pub const SUMMARY: u8 = 16;
pub const TEXT: u8 = 32;

/// How much a match in each of these places counts.
const WEIGHTS: [(u8, f32); 6] = [
    (TITLE, 10.0),
    (ALIAS, 8.0),
    (NAMES, 6.0),
    (HEADING, 3.5),
    (SUMMARY, 3.0),
    (TEXT, 1.0),
];

/// How much a word counts for a page that has it in these places: the best of the places,
/// and a little for each of the others.
pub fn place_weight(places: u8) -> f32 {
    let held = WEIGHTS.iter().filter(|(place, _)| places & place != 0).map(|&(_, weight)| weight);
    let best = held.clone().fold(0.0, f32::max);
    best + 0.15 * (held.sum::<f32>() - best)
}

/// Something that can be found, as the index is built from it.
#[derive(Clone, Default)]
pub struct Entry {
    pub title: String,
    /// What it is, as a reader is told: `Phenomenon`, `Theorem`, `Paper`.
    pub kind: String,
    /// The type by which the command-line tool narrows a search: `phenomenon`, `result`.
    pub key: String,
    pub group: Option<Group>,
    /// Its address in the site, from the root.
    pub address: String,
    /// Its file in the repository, if it has one.
    pub file: String,
    pub summary: String,
    pub aliases: Vec<String>,
    /// Other words that name it.
    pub names: Vec<String>,
    pub headings: Vec<String>,
    /// Its running text.
    pub text: String,
    /// How much more or less than another it is worth finding: 1 for an ordinary page.
    pub weight: f32,
}

/// The same once it is in the index: what is shown of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Doc {
    pub title: String,
    pub kind: String,
    pub key: String,
    pub group: Group,
    pub address: String,
    pub file: String,
    pub summary: String,
    pub aliases: Vec<String>,
    pub weight: f32,
}

/// A name of a page, the title or an alias, as its words.
pub struct Name {
    pub words: Vec<String>,
    pub stems: Vec<String>,
    /// The first letters of its words, with and without the small words: `eos` and `es`.
    pub initials: [String; 2],
    pub alias: bool,
}

pub struct Index {
    pub docs: Vec<Doc>,
    /// Every word, in order.
    pub terms: Vec<String>,
    /// For each word, the pages that have it and where: sorted by page.
    pub postings: Vec<Vec<(u32, u8)>>,
    // What follows is worked out from the above when the index is made or read.
    pub stems: Vec<String>,
    pub names: Vec<Vec<Name>>,
}

const HEAD: &str = "dlt-search 1";

/// A text on one line and without tabs, as the file of the index holds it.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn base36(mut value: u32, out: &mut String) {
    let mut digits = [0u8; 7];
    let mut length = 0;
    loop {
        digits[length] = b"0123456789abcdefghijklmnopqrstuvwxyz"[(value % 36) as usize];
        length += 1;
        value /= 36;
        if value == 0 {
            break;
        }
    }
    out.extend(digits[..length].iter().rev().map(|&digit| digit as char));
}

impl Index {
    pub fn build(entries: Vec<Entry>) -> Index {
        let mut found: BTreeMap<String, Vec<(u32, u8)>> = BTreeMap::new();
        let mut docs = Vec::with_capacity(entries.len());
        for (doc, entry) in entries.into_iter().enumerate() {
            let mut add = |text: &str, place: u8| {
                for term in terms(text) {
                    // The small words of the running text would fill the index and say nothing.
                    if place == TEXT && is_small(&term) {
                        continue;
                    }
                    let list = found.entry(term).or_default();
                    match list.last_mut() {
                        Some((last, places)) if *last == doc as u32 => *places |= place,
                        _ => list.push((doc as u32, place)),
                    }
                }
            };
            add(&entry.title, TITLE);
            entry.aliases.iter().for_each(|alias| add(alias, ALIAS));
            entry.names.iter().for_each(|name| add(name, NAMES));
            entry.headings.iter().for_each(|heading| add(heading, HEADING));
            add(&entry.summary, SUMMARY);
            add(&entry.text, TEXT);
            docs.push(Doc {
                title: flat(&entry.title),
                kind: flat(&entry.kind),
                key: flat(&entry.key),
                group: entry.group.unwrap_or(Group::Page),
                address: flat(&entry.address),
                file: flat(&entry.file),
                summary: flat(&entry.summary),
                aliases: entry.aliases.iter().map(|alias| flat(alias).replace('|', "/")).collect(),
                weight: if entry.weight > 0.0 { entry.weight } else { 1.0 },
            });
        }
        let (terms, postings) = found.into_iter().unzip();
        Index::with(docs, terms, postings)
    }

    fn with(docs: Vec<Doc>, terms: Vec<String>, postings: Vec<Vec<(u32, u8)>>) -> Index {
        let stems = terms.iter().map(|term| stem(term)).collect();
        let name = |text: &str, alias: bool| {
            let words: Vec<String> = words(text).into_iter().map(|word| word.text).collect();
            let first = |keep: &dyn Fn(&str) -> bool| -> String {
                words
                    .iter()
                    .filter(|word| keep(word))
                    .filter_map(|word| word.chars().next())
                    .collect()
            };
            Name {
                stems: words.iter().map(|word| stem(word)).collect(),
                initials: [first(&|_| true), first(&|word| !is_small(word))],
                words,
                alias,
            }
        };
        let names = docs
            .iter()
            .map(|doc| {
                let mut names = vec![name(&doc.title, false)];
                names.extend(doc.aliases.iter().map(|alias| name(alias, true)));
                names
            })
            .collect();
        Index {
            docs,
            terms,
            postings,
            stems,
            names,
        }
    }

    /// The index as a text, for the file that the site serves to the reader's browser.
    ///
    /// After the first line and the number of pages there is one line for each page, with
    /// tabs between its parts, and then one line for each word: the word, a tab, and the
    /// pages that have it. A page is written as how far its number lies after the one
    /// before, in base 36, and a colon and the places in base 36 unless the word is in the
    /// running text alone.
    pub fn to_text(&self) -> String {
        let mut out = format!("{HEAD}\n{}\n", self.docs.len());
        for doc in &self.docs {
            let parts = [
                doc.title.as_str(),
                &doc.kind,
                &doc.key,
                doc.group.key(),
                &doc.address,
                &doc.file,
                &doc.summary,
                &doc.aliases.join("|"),
                &format!("{}", doc.weight),
            ];
            out.push_str(&parts.join("\t"));
            out.push('\n');
        }
        for (term, list) in self.terms.iter().zip(&self.postings) {
            out.push_str(term);
            out.push('\t');
            let mut before = 0;
            for (i, &(doc, places)) in list.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                base36(doc - before, &mut out);
                before = doc;
                if places != TEXT {
                    out.push(':');
                    base36(u32::from(places), &mut out);
                }
            }
            out.push('\n');
        }
        out
    }

    pub fn from_text(text: &str) -> Result<Index, String> {
        let mut lines = text.lines();
        if lines.next() != Some(HEAD) {
            return Err(format!("this is not an index of the kind `{HEAD}`"));
        }
        let count: usize = lines
            .next()
            .and_then(|line| line.parse().ok())
            .ok_or("the index does not say how many pages it has")?;
        let mut docs = Vec::with_capacity(count);
        for _ in 0..count {
            let line = lines.next().ok_or("the index ends before its last page")?;
            let parts: Vec<&str> = line.split('\t').collect();
            let [title, kind, key, group, address, file, summary, aliases, weight] = parts[..] else {
                return Err(format!("a page of the index has {} parts instead of 9", parts.len()));
            };
            docs.push(Doc {
                title: title.to_string(),
                kind: kind.to_string(),
                key: key.to_string(),
                group: Group::from_key(group).ok_or_else(|| format!("the index has a page of the unknown group `{group}`"))?,
                address: address.to_string(),
                file: file.to_string(),
                summary: summary.to_string(),
                aliases: aliases.split('|').filter(|alias| !alias.is_empty()).map(str::to_string).collect(),
                weight: weight.parse().map_err(|_| format!("`{weight}` is not a weight"))?,
            });
        }
        let number = |digits: &str| u32::from_str_radix(digits, 36).map_err(|_| format!("`{digits}` is not a number of the index"));
        let (mut terms, mut postings) = (Vec::new(), Vec::new());
        for line in lines.filter(|line| !line.is_empty()) {
            let (term, list) = line.split_once('\t').ok_or("a word of the index has no pages")?;
            let mut doc = 0;
            let mut found = Vec::new();
            for entry in list.split(' ') {
                let (step, places) = match entry.split_once(':') {
                    Some((step, places)) => (number(step)?, number(places)? as u8),
                    None => (number(entry)?, TEXT),
                };
                doc += step;
                if doc as usize >= docs.len() {
                    return Err(format!("the word `{term}` is on a page that the index does not have"));
                }
                found.push((doc, places));
            }
            terms.push(term.to_string());
            postings.push(found);
        }
        Ok(Index::with(docs, terms, postings))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn example() -> Vec<Entry> {
        vec![
            Entry {
                title: "Double descent".to_string(),
                kind: "Phenomenon".to_string(),
                key: "phenomenon".to_string(),
                address: "wiki/double-descent/".to_string(),
                file: "wiki/phenomena/Double descent.md".to_string(),
                summary: "Test error falls, rises and\tfalls again as the model grows.".to_string(),
                aliases: vec!["Deep double descent".to_string()],
                headings: vec!["The phenomenon".to_string()],
                text: "The peak is at the interpolation threshold of the over-parameterized model.".to_string(),
                weight: 1.2,
                ..Entry::default()
            },
            Entry {
                title: "belkin2019reconciling: Reconciling modern machine-learning practice".to_string(),
                kind: "Paper".to_string(),
                key: "paper".to_string(),
                group: Some(Group::Paper),
                names: vec!["Mikhail Belkin".to_string(), "2019".to_string()],
                ..Entry::default()
            },
        ]
    }

    #[test]
    fn every_word_knows_its_pages_and_places() {
        let index = Index::build(example());
        let places = |term: &str| -> Vec<(u32, u8)> {
            let at = index
                .terms
                .binary_search(&term.to_string())
                .unwrap_or_else(|_| panic!("no word `{term}`"));
            index.postings[at].clone()
        };
        assert_eq!(places("descent"), [(0, TITLE | ALIAS)]);
        assert_eq!(places("phenomenon"), [(0, HEADING)]);
        assert_eq!(places("falls"), [(0, SUMMARY)]);
        assert_eq!(places("overparameterized"), [(0, TEXT)]);
        assert_eq!(places("belkin"), [(1, NAMES)]);
        assert_eq!(
            places("the"),
            [(0, HEADING | SUMMARY)],
            "a small word is not taken from the running text"
        );
        assert!(index.terms.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(index.names[0][1].initials, ["ddd".to_string(), "ddd".to_string()]);
        assert_eq!(index.docs[0].summary, "Test error falls, rises and falls again as the model grows.");
        assert_eq!(index.docs[1].group, Group::Paper);
    }

    #[test]
    fn the_index_is_read_back_as_it_was_written() {
        let index = Index::build(example());
        let text = index.to_text();
        let back = Index::from_text(&text).expect("the index is well formed");
        assert_eq!(back.docs, index.docs);
        assert_eq!(back.terms, index.terms);
        assert_eq!(back.postings, index.postings);
        assert_eq!(back.to_text(), text);
        assert!(Index::from_text("something else").is_err());
        assert!(Index::from_text(&text.replace("\tphenomenon\tpage\t", "\tphenomenon\tunknown\t")).is_err());
        assert!(Index::from_text(&text.replace("descent\t0:3", "descent\t7:3")).is_err());
    }

    #[test]
    fn a_word_counts_most_where_it_names_the_page() {
        assert!(place_weight(TITLE) > place_weight(ALIAS));
        assert!(place_weight(SUMMARY) > place_weight(TEXT));
        assert!(place_weight(TITLE | TEXT) > place_weight(TITLE));
        assert!(place_weight(SUMMARY | TEXT) < place_weight(HEADING | SUMMARY));
    }
}
