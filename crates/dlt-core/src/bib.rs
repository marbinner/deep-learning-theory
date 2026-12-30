//! The bibliography: author names, BibTeX, and the checks that keep one note for each paper
//! and one spelling for each author.

use std::collections::BTreeMap;

use crate::model::{Diagnostic, NoteType};
use crate::vault::{Note, Vault, display_author, surname};

/// An author's name in its two parts.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Name {
    pub given: String,
    pub family: String,
}

impl Name {
    /// Read a name written as "Given Family" or "Family, Given".
    pub fn parse(author: &str) -> Name {
        let full = display_author(author);
        let family = surname(author);
        let given = full.strip_suffix(family.as_str()).unwrap_or(&full).trim().to_string();
        Name { given, family }
    }

    /// "Family, Given", as BibTeX and an index write it.
    pub fn inverted(&self) -> String {
        if self.given.is_empty() {
            self.family.clone()
        } else {
            format!("{}, {}", self.family, self.given)
        }
    }

    /// "Given Family".
    pub fn full(&self) -> String {
        if self.given.is_empty() {
            self.family.clone()
        } else {
            format!("{} {}", self.given, self.family)
        }
    }

    /// The key an index sorts by: family name first, without accents or case. A particle such
    /// as "van" or "d'" does not count, so that d'Ascoli is found under A.
    pub fn sort_key(&self) -> String {
        let family = fold(&self.family);
        let mut words: Vec<&str> = family.split_whitespace().collect();
        while words.len() > 1 && PARTICLES.contains(&words[0]) {
            words.remove(0);
        }
        let family = words.join(" ");
        let family = family.strip_prefix("d'").unwrap_or(&family);
        format!("{family}, {}", fold(&self.given))
    }

    /// The page of the author index that lists the name: the first letter of the family name as
    /// the index sorts it, and "other" for a name that does not begin with a letter.
    pub fn index_page(&self) -> String {
        match self.sort_key().chars().next().filter(char::is_ascii_alphabetic) {
            Some(letter) => letter.to_ascii_lowercase().to_string(),
            None => "other".to_string(),
        }
    }

    /// The base of the anchor in the author index. Several spellings can have the same base.
    pub fn slug(&self) -> String {
        let mut slug = String::new();
        for c in fold(&self.full()).chars() {
            if c.is_ascii_alphanumeric() {
                slug.push(c);
            } else if !slug.ends_with('-') {
                slug.push('-');
            }
        }
        slug.trim_matches('-').to_string()
    }

    /// Whether two different spellings could be the same person: the family names agree, each
    /// given name that both write agrees with the other's or abbreviates it, and the given names
    /// that one writes beyond the other are initials. "R. Tibshirani" and "Ryan J. Tibshirani"
    /// are such a pair; "Jason Lee" and "Jaehoon Lee" are not, nor are "Li Zhang" and
    /// "Li Lyna Zhang", nor "Jun Jin" and "J. H. Jin": the spelling with more given names may
    /// not abbreviate one that the other writes in full.
    pub fn may_be(&self, other: &Name) -> bool {
        fold(&self.family) == fold(&other.family) && given_may_be(&given_parts(&self.given), &given_parts(&other.given))
    }
}

/// Whether the given names of two people with one family name, each as `given_parts` reads
/// them, could be those of one person.
fn given_may_be(a: &[String], b: &[String]) -> bool {
    if a.is_empty() || b.is_empty() {
        return true;
    }
    // The given names that both write must agree; what one writes beyond the other may only
    // be initials. "Li Zhang" and "Li Lyna Zhang" are as likely two people as one.
    let (shorter, longer) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let extra = &longer[shorter.len()..];
    shorter.iter().zip(longer.iter()).all(|(x, y)| same_given(x, y))
        && extra.iter().all(|part| part.split('-').all(|piece| piece.chars().count() == 1))
        // An initial where the other writes a name, together with initials that the other
        // does not write, is too little to go by: in "J. H. Jin" the initials are as likely
        // the two syllables of one given name as a name and a middle initial, and
        // "J. H. Jin" is "Jiahao Jin" as often as "Jun Jin".
        && (extra.is_empty() || shorter.iter().zip(longer.iter()).all(|(x, y)| !abbreviates(y, x)))
}

/// Whether the given name `x` writes as an initial a piece that `y` writes in full.
fn abbreviates(x: &str, y: &str) -> bool {
    x.split('-')
        .zip(y.split('-'))
        .any(|(p, q)| p.chars().count() == 1 && q.chars().count() > 1)
}

/// Whether two given names may be one: equal, or one the initial of the other. A hyphenated
/// name is one name, whose pieces are compared in turn: "J.-P." may be "Jean-Pierre", and
/// "Yu" is not "Yu-Xiang".
fn same_given(x: &str, y: &str) -> bool {
    let xs: Vec<&str> = x.split('-').collect();
    let ys: Vec<&str> = y.split('-').collect();
    xs.len() == ys.len()
        && xs
            .iter()
            .zip(&ys)
            .all(|(p, q)| p == q || (p.chars().count() == 1 && q.starts_with(p)) || (q.chars().count() == 1 && p.starts_with(q)))
}

const PARTICLES: [&str; 9] = ["van", "von", "der", "den", "de", "del", "di", "la", "le"];

/// The given names of an author, folded, with the full stop of an initial removed. A hyphenated
/// name stays one name, with its hyphens: "J.-P." is "j-p".
fn given_parts(given: &str) -> Vec<String> {
    fold(given)
        .replace(".-", "-")
        .replace('.', " ")
        .split_whitespace()
        .map(|part| part.split('-').filter(|piece| !piece.is_empty()).collect::<Vec<_>>().join("-"))
        .filter(|part| !part.is_empty())
        .collect()
}

/// Lower case and without accents, for comparing and sorting names and titles.
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let plain = match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' | 'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'Ā' => "a",
            'ç' | 'ć' | 'č' | 'Ç' | 'Ć' | 'Č' => "c",
            'ď' | 'đ' | 'Ď' | 'Đ' => "d",
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' | 'È' | 'É' | 'Ê' | 'Ë' | 'Ē' | 'Ě' => "e",
            'ğ' | 'Ğ' => "g",
            'ì' | 'í' | 'î' | 'ï' | 'ī' | 'ı' | 'Ì' | 'Í' | 'Î' | 'Ï' | 'İ' => "i",
            'ł' | 'Ł' => "l",
            'ñ' | 'ń' | 'ň' | 'Ñ' | 'Ń' | 'Ň' => "n",
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' | 'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ő' => "o",
            'ř' | 'Ř' => "r",
            'ś' | 'š' | 'ş' | 'Ś' | 'Š' | 'Ş' => "s",
            'ß' => "ss",
            'ť' | 'Ť' => "t",
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' | 'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ů' | 'Ű' => "u",
            'ý' | 'ÿ' | 'Ý' => "y",
            'ź' | 'ż' | 'ž' | 'Ź' | 'Ż' | 'Ž' => "z",
            'æ' | 'Æ' => "ae",
            'œ' | 'Œ' => "oe",
            '’' | '‘' => "'",
            _ => {
                out.extend(c.to_lowercase());
                continue;
            }
        };
        out.push_str(plain);
    }
    out
}

/// A title reduced to its letters and digits, to tell whether two records are the same paper.
pub fn title_key(title: &str) -> String {
    fold(title).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// An arXiv identifier without its version.
pub fn arxiv_key(id: &str) -> String {
    let id = id.trim().to_ascii_lowercase();
    match id.rfind('v') {
        Some(at) if at > 0 && id[at + 1..].chars().all(|c| c.is_ascii_digit()) && !id[at + 1..].is_empty() => id[..at].to_string(),
        _ => id,
    }
}

/// The address at which a paper can be read: its DOI, its arXiv page, or the address given.
pub fn link(paper: &Note) -> Option<String> {
    if let Some(doi) = &paper.doi {
        Some(format!("https://doi.org/{doi}"))
    } else if let Some(id) = &paper.arxiv {
        Some(format!("https://arxiv.org/abs/{id}"))
    } else {
        paper.url.clone()
    }
}

/// The BibTeX entry of a paper note. The venue of a note is one line of text, so the entry is
/// a `@misc` that carries it in `howpublished`.
pub fn bibtex(paper: &Note) -> String {
    let authors: Vec<String> = paper.authors.iter().map(|a| Name::parse(a).inverted()).collect();
    let mut fields: Vec<(&str, String)> = vec![
        ("author", escape(&authors.join(" and "))),
        ("title", format!("{{{}}}", escape(&paper.title))),
    ];
    if let Some(year) = paper.year {
        fields.push(("year", year.to_string()));
    }
    if let Some(venue) = &paper.venue {
        fields.push(("howpublished", escape(venue)));
    }
    if let Some(id) = &paper.arxiv {
        fields.push(("eprint", id.clone()));
        fields.push(("archiveprefix", "arXiv".to_string()));
    }
    if let Some(doi) = &paper.doi {
        fields.push(("doi", doi.clone()));
    }
    if let Some(url) = link(paper) {
        fields.push(("url", url));
    }
    let width = fields.iter().map(|(key, _)| key.len()).max().unwrap_or(0);
    let mut out = format!("@misc{{{},\n", paper.name);
    for (i, (key, value)) in fields.iter().enumerate() {
        let comma = if i + 1 < fields.len() { "," } else { "" };
        out.push_str(&format!("  {key:width$} = {{{value}}}{comma}\n"));
    }
    out.push_str("}\n");
    out
}

/// Text as BibTeX wants it: the characters that TeX reads as commands are escaped, and a dash
/// between page numbers is written as TeX writes it. Formulas are left alone.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_math = false;
    for c in text.chars() {
        match c {
            '$' => {
                in_math = !in_math;
                out.push(c);
            }
            '&' | '%' | '#' | '_' if !in_math => {
                out.push('\\');
                out.push(c);
            }
            '–' if !in_math => out.push_str("--"),
            '—' if !in_math => out.push_str("---"),
            _ => out.push(c),
        }
    }
    out
}

/// An author with the papers they wrote, oldest first.
#[derive(Clone, Debug)]
pub struct Author {
    pub name: Name,
    pub papers: Vec<usize>,
}

/// Every author of the vault, sorted as an index sorts them, with the papers of each.
pub fn authors(vault: &Vault) -> Vec<Author> {
    let mut by_name: BTreeMap<(String, String), Author> = BTreeMap::new();
    for (i, note) in vault.notes.iter().enumerate() {
        if note.kind != NoteType::Paper {
            continue;
        }
        for author in &note.authors {
            let name = Name::parse(author);
            let entry = by_name
                .entry((name.sort_key(), name.full()))
                .or_insert_with(|| Author { name, papers: Vec::new() });
            if !entry.papers.contains(&i) {
                entry.papers.push(i);
            }
        }
    }
    let mut out: Vec<Author> = by_name.into_values().collect();
    for author in &mut out {
        author.papers.sort_by_key(|&i| (vault.notes[i].year, vault.notes[i].name.clone()));
    }
    out
}

/// Papers in the order of a reference list: newest first, then by first author and title.
pub fn papers(vault: &Vault) -> Vec<usize> {
    let mut papers: Vec<usize> = (0..vault.notes.len()).filter(|&i| vault.notes[i].kind == NoteType::Paper).collect();
    papers.sort_by_key(|&i| {
        let note = &vault.notes[i];
        let first = note.authors.first().map(|a| Name::parse(a).sort_key()).unwrap_or_default();
        (std::cmp::Reverse(note.year), first, fold(&note.title))
    });
    papers
}

/// One note for each paper, and one spelling for each author.
pub fn check(vault: &Vault, diags: &mut Vec<Diagnostic>) {
    let papers: Vec<usize> = (0..vault.notes.len()).filter(|&i| vault.notes[i].kind == NoteType::Paper).collect();

    // The same paper under two names.
    let mut seen: BTreeMap<(&str, String), usize> = BTreeMap::new();
    for &i in &papers {
        let note = &vault.notes[i];
        let mut keys: Vec<(&str, String)> = vec![("title", title_key(&note.title))];
        if let Some(id) = &note.arxiv {
            keys.push(("arXiv identifier", arxiv_key(id)));
        }
        if let Some(doi) = &note.doi {
            keys.push(("DOI", doi.trim().to_ascii_lowercase()));
        }
        let mut reported = false;
        for key in keys {
            if key.1.is_empty() {
                continue;
            }
            match seen.get(&key) {
                Some(&first) if !reported => {
                    reported = true;
                    diags.push(Diagnostic::error(
                        "duplicate-paper",
                        &note.display_path,
                        None,
                        format!(
                            "this is the same paper as [[{}]]: the two notes have the same {}; keep one note and cite it everywhere",
                            vault.notes[first].name, key.0
                        ),
                    ));
                }
                Some(_) => {}
                None => {
                    seen.insert(key, i);
                }
            }
        }
    }

    // One author written in two ways. The fuller spelling is taken as the right one.
    let mut spellings: BTreeMap<String, (Name, usize)> = BTreeMap::new();
    for &i in &papers {
        for author in &vault.notes[i].authors {
            let name = Name::parse(author);
            spellings.entry(name.full()).or_insert((name, i));
        }
    }
    // Two spellings can be one author only if their family names agree, so a spelling is
    // compared with those of its family name and not with every other: the work grows with the
    // number of authors and not with its square. What the comparison reads of a spelling is
    // worked out once.
    struct Spelling {
        name: Name,
        paper: usize,
        full: String,
        given: Vec<String>,
    }
    let spellings: Vec<Spelling> = spellings
        .into_values()
        .map(|(name, paper)| Spelling {
            full: name.full(),
            given: given_parts(&name.given),
            name,
            paper,
        })
        .collect();
    let mut by_family: BTreeMap<String, Vec<&Spelling>> = BTreeMap::new();
    for spelling in &spellings {
        by_family.entry(fold(&spelling.name.family)).or_default().push(spelling);
    }
    for Spelling {
        name,
        paper: i,
        full,
        given,
    } in &spellings
    {
        let fuller = by_family[&fold(&name.family)]
            .iter()
            .filter(|other| &other.full != full && given_may_be(given, &other.given))
            .filter(|other| (other.full.len(), &other.full) > (full.len(), full))
            .max_by_key(|other| other.full.len())
            .map(|other| (&other.name, &other.paper));
        if let Some((other, j)) = fuller {
            diags.push(Diagnostic::warning(
                "author-variant",
                &vault.notes[*i].display_path,
                None,
                format!(
                    "the author \"{}\" may be \"{}\", as [[{}]] writes the name; write an author's name in one way, in full",
                    name.full(),
                    other.full(),
                    vault.notes[*j].name
                ),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_split_sorted_and_compared() {
        let name = Name::parse("Ryan J. Tibshirani");
        assert_eq!((name.given.as_str(), name.family.as_str()), ("Ryan J.", "Tibshirani"));
        assert_eq!(name.inverted(), "Tibshirani, Ryan J.");
        assert_eq!(Name::parse("Tibshirani, Ryan J."), name);
        assert_eq!(Name::parse("Laurens van der Maaten").family, "van der Maaten");
        assert_eq!(Name::parse("Laurens van der Maaten").sort_key(), "maaten, laurens");
        assert_eq!(Name::parse("Stéphane d'Ascoli").sort_key(), "ascoli, stephane");
        assert_eq!(Name::parse("Stéphane d'Ascoli").slug(), "stephane-d-ascoli");

        assert!(name.may_be(&Name::parse("R. Tibshirani")));
        assert!(name.may_be(&Name::parse("Ryan Tibshirani")));
        assert!(name.may_be(&Name::parse("R J Tibshirani")));
        assert!(!name.may_be(&Name::parse("Robert Tibshirani")));
        assert!(!Name::parse("Jason D. Lee").may_be(&Name::parse("Jaehoon Lee")));
        assert!(Name::parse("Song Mei").may_be(&Name::parse("Song Méi")));
        // What one writes beyond the other may only be initials, and a hyphenated given name is
        // one name.
        assert!(Name::parse("Ian Goodfellow").may_be(&Name::parse("Ian J. Goodfellow")));
        assert!(!Name::parse("Li Zhang").may_be(&Name::parse("Li Lyna Zhang")));
        assert!(!Name::parse("Yu Wang").may_be(&Name::parse("Yu-Xiang Wang")));
        assert!(Name::parse("Yi-Ling Chen").may_be(&Name::parse("Yi-ling Chen")));
        assert!(Name::parse("Jean-Pierre Serre").may_be(&Name::parse("J.-P. Serre")));
        assert!(!Name::parse("Jean-Pierre Serre").may_be(&Name::parse("Jean Serre")));
        // The spelling with more given names may not abbreviate one that the other writes in
        // full: its initials may be the syllables of one name.
        assert!(Name::parse("Andrew Dai").may_be(&Name::parse("Andrew M. Dai")));
        assert!(!Name::parse("Jun Jin").may_be(&Name::parse("J. H. Jin")));
        assert!(!Name::parse("Y. K. Li").may_be(&Name::parse("Yin Li")));
        assert!(!Name::parse("Ryan Tibshirani").may_be(&Name::parse("R. J. Tibshirani")));
        assert!(Name::parse("J. Smith").may_be(&Name::parse("John Smith")));
    }

    #[test]
    fn keys_ignore_what_does_not_identify_a_paper() {
        assert_eq!(arxiv_key("1903.08560v5"), "1903.08560");
        assert_eq!(arxiv_key("1903.08560"), "1903.08560");
        assert_eq!(arxiv_key("math/0406456v1"), "math/0406456");
        assert_eq!(
            title_key("Benign overfitting in linear regression"),
            title_key("Benign Overfitting in Linear  Regression.")
        );
    }

    #[test]
    fn a_paper_note_becomes_a_bibtex_entry() {
        let raw = "---\ntype: paper\ntitle: \"Surprises in high-dimensional ridgeless least squares interpolation\"\nauthors: [Trevor Hastie, Ryan J. Tibshirani]\nyear: 2022\nvenue: The Annals of Statistics 50(2), 949–986\narxiv: \"1903.08560\"\ndoi: 10.1214/21-AOS2133\nsummary: A paper.\nreview: draft\n---\nText.\n";
        let mut diags = Vec::new();
        let note = crate::vault::parse_note(
            "papers/hastie2022surprises.md",
            "wiki/papers/hastie2022surprises.md",
            raw.to_string(),
            &mut diags,
        )
        .unwrap();
        assert!(diags.is_empty(), "{diags:#?}");
        assert_eq!(
            bibtex(&note),
            "@misc{hastie2022surprises,
  author        = {Hastie, Trevor and Tibshirani, Ryan J.},
  title         = {{Surprises in high-dimensional ridgeless least squares interpolation}},
  year          = {2022},
  howpublished  = {The Annals of Statistics 50(2), 949--986},
  eprint        = {1903.08560},
  archiveprefix = {arXiv},
  doi           = {10.1214/21-AOS2133},
  url           = {https://doi.org/10.1214/21-AOS2133}
}
"
        );
        assert_eq!(link(&note).as_deref(), Some("https://doi.org/10.1214/21-AOS2133"));
    }

    #[test]
    fn bibtex_escapes_and_keeps_formulas() {
        assert_eq!(
            escape("Science & Nature 5–7, 50% of $a_b$"),
            r"Science \& Nature 5--7, 50\% of $a_b$"
        );
    }
}
