//! The search itself: which pages match what was typed, and in what order.

use crate::index::{ALIAS, Group, Index, Name, TEXT, TITLE, place_weight};
use crate::text::{close, is_small, stem, words};

/// What narrows a search.
#[derive(Default)]
pub struct Options {
    /// Only what belongs to this group.
    pub group: Option<Group>,
    /// Only what is of this type, as [`crate::Entry::key`] names it.
    pub key: Option<String>,
    /// At most this many. Zero is no limit.
    pub limit: usize,
}

#[derive(Debug)]
pub struct Hit {
    /// The page, as its place in [`Index::docs`].
    pub doc: usize,
    pub score: f32,
    /// Whether it was found by what names it: by a word of its title or of another of its
    /// names, or by their first letters.
    pub named: bool,
    /// Words of the running text that matched, where nothing that names the page did.
    pub in_text: Vec<String>,
}

#[derive(Default, Debug)]
pub struct Found {
    /// The words that were looked for.
    pub words: Vec<String>,
    /// The best matches first, narrowed and cut as the options say.
    pub hits: Vec<Hit>,
    /// How many matched in each group, before narrowing: in the order of [`Group::ALL`].
    pub groups: [usize; 6],
    /// How many matched after narrowing, of which `hits` holds the first.
    pub total: usize,
}

/// How a typed word matches a page.
#[derive(Clone, Copy, Default)]
struct Held {
    /// How well, times how much the place counts.
    score: f32,
    /// The places of the word that matched best.
    places: u8,
    /// That word.
    term: u32,
}

/// A typed word, its stem, and how much it counts among the words of the query.
type Typed = (String, String, f32);

/// How much a name of a page adds, for the words of a query: the more of the name the query
/// covers and the more of the query is in the name, the more.
fn name_bonus(name: &Name, typed: &[Typed]) -> f32 {
    if name.words.is_empty() {
        return 0.0;
    }
    let mut covered = vec![0.0f32; name.words.len()];
    let mut in_name = 0.0;
    for (word, word_stem, counts) in typed {
        let best = name
            .words
            .iter()
            .zip(&name.stems)
            .enumerate()
            .filter_map(|(i, (written, written_stem))| close(word, word_stem, written, written_stem).map(|(score, _)| (i, score)))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, score)) = best {
            covered[i] = covered[i].max(score);
            in_name += counts * score;
        }
    }
    let cover = covered.iter().sum::<f32>() / covered.len() as f32;
    let mut bonus = 6.0 * cover * in_name;
    // The name itself, word for word.
    if typed.len() == name.words.len() && typed.iter().zip(&name.words).all(|((word, _, _), written)| word == written) {
        bonus += 4.0;
    }
    // Its first letters, as in `ntk`.
    if let [(word, _, _)] = typed
        && (2..=6).contains(&word.len())
        && name.words.len() >= 2
        && name.initials.contains(word)
    {
        bonus = bonus.max(14.0);
    }
    if name.alias { 0.9 * bonus } else { bonus }
}

impl Index {
    /// For each typed word, how it matches each page: the best of the words of the page.
    fn held(&self, typed: &[String], stems: &[String]) -> Vec<Vec<Held>> {
        let mut held = vec![vec![Held::default(); self.docs.len()]; typed.len()];
        let mut keep = |which: usize, term: usize, closeness: f32| {
            for &(doc, places) in &self.postings[term] {
                let score = closeness * place_weight(places);
                let slot: &mut Held = &mut held[which][doc as usize];
                if score > slot.score {
                    *slot = Held {
                        score,
                        places,
                        term: term as u32,
                    };
                }
            }
        };
        for (which, (word, word_stem)) in typed.iter().zip(stems).enumerate() {
            // A small word is looked for as it is: `do` is not the start of `dots`.
            if is_small(word) {
                if let Ok(term) = self.terms.binary_search(word) {
                    keep(which, term, 1.0);
                }
                continue;
            }
            for (term, (written, written_stem)) in self.terms.iter().zip(&self.stems).enumerate() {
                if let Some((closeness, _)) = close(word, word_stem, written, written_stem) {
                    keep(which, term, closeness);
                }
            }
        }
        // Two words that a page writes as one: `over parameterized` for `overparameterized`.
        for which in 0..typed.len().saturating_sub(1) {
            let joined = format!("{}{}", typed[which], typed[which + 1]);
            if let Ok(term) = self.terms.binary_search(&joined) {
                keep(which, term, 0.9);
                keep(which + 1, term, 0.9);
            }
        }
        held
    }

    pub fn search(&self, query: &str, options: &Options) -> Found {
        let typed: Vec<String> = words(query).into_iter().map(|word| word.text).collect();
        let mut found = Found {
            words: typed.clone(),
            ..Found::default()
        };
        if typed.is_empty() || self.docs.is_empty() {
            return found;
        }
        let stems: Vec<String> = typed.iter().map(|word| stem(word)).collect();
        let held = self.held(&typed, &stems);

        // A word counts the more the fewer pages have it, and a small word hardly at all.
        let pages = self.docs.len() as f32;
        let mut counts: Vec<f32> = held
            .iter()
            .zip(&typed)
            .map(|(row, word)| {
                let with = row.iter().filter(|slot| slot.score > 0.0).count() as f32;
                let rare = (1.0 + pages / (1.0 + with)).ln();
                if is_small(word) { 0.05 * rare } else { rare }
            })
            .collect();
        let sum: f32 = counts.iter().sum();
        counts.iter_mut().for_each(|count| *count /= sum);
        let weighed: Vec<Typed> = typed
            .iter()
            .zip(&stems)
            .zip(&counts)
            .map(|((word, word_stem), &count)| (word.clone(), word_stem.clone(), count))
            .collect();

        // The words that a page has to have: all but the small ones, which a question is full
        // of and which say nothing about the page that answers it.
        let mut needed: Vec<bool> = typed.iter().map(|word| !is_small(word)).collect();
        if !needed.contains(&true) {
            needed.fill(true);
        }
        let all: f32 = counts
            .iter()
            .zip(&needed)
            .filter(|&(_, &needed)| needed)
            .map(|(count, _)| count)
            .sum();

        // Every page that has any of the words: how many of the words that it has to have are
        // there, and its score.
        let mut scored: Vec<(usize, f32, f32, bool)> = Vec::new();
        for (doc, entry) in self.docs.iter().enumerate() {
            let (mut base, mut has, mut there, mut named) = (0.0, 0.0, 0.0, false);
            for ((row, &count), &needed) in held.iter().zip(&counts).zip(&needed) {
                let slot = row[doc];
                if slot.score > 0.0 {
                    base += count * slot.score;
                    has += count;
                    there += if needed { count } else { 0.0 };
                    named |= slot.places & (TITLE | ALIAS) != 0;
                }
            }
            let mut score = base * has * has.sqrt();
            // First letters are not words of the index, so a single word is tried on every name.
            if named || typed.len() == 1 {
                let bonus = self.names[doc].iter().map(|name| name_bonus(name, &weighed)).fold(0.0, f32::max);
                // The first letters of a name are no word of the index: they are the whole query.
                if bonus > 0.0 && has == 0.0 {
                    there = all;
                }
                named |= bonus > 0.0;
                score += bonus;
            }
            if score > 0.0 && there > 0.0 {
                scored.push((doc, there / all, score * entry.weight, named));
            }
        }
        // A page has to have all of the words. Where none has, those that have the most do.
        let most = scored.iter().map(|&(_, has, _, _)| has).fold(0.0, f32::max);
        let least = if most > 0.999 { 0.999 } else { most - 0.34 };
        scored.retain(|&(_, has, _, _)| has >= least);
        scored.sort_by(|a, b| {
            b.2.total_cmp(&a.2)
                .then_with(|| self.docs[a.0].title.len().cmp(&self.docs[b.0].title.len()))
                .then_with(|| self.docs[a.0].title.cmp(&self.docs[b.0].title))
        });

        for &(doc, _, _, _) in &scored {
            let group = self.docs[doc].group;
            found.groups[Group::ALL.iter().position(|other| *other == group).expect("every group is listed")] += 1;
        }
        let wanted = |doc: usize| {
            options.group.is_none_or(|group| self.docs[doc].group == group)
                && options.key.as_ref().is_none_or(|key| self.docs[doc].key == *key)
        };
        scored.retain(|&(doc, _, _, _)| wanted(doc));
        found.total = scored.len();
        if options.limit > 0 {
            scored.truncate(options.limit);
        }
        found.hits = scored
            .into_iter()
            .map(|(doc, _, score, named)| {
                let mut in_text: Vec<String> = held
                    .iter()
                    .map(|row| row[doc])
                    .filter(|slot| slot.score > 0.0 && slot.places == TEXT)
                    .map(|slot| self.terms[slot.term as usize].clone())
                    .collect();
                in_text.dedup();
                // One word that names the page needs no word of the text to explain the match.
                if named && typed.len() == 1 {
                    in_text.clear();
                }
                Hit {
                    doc,
                    score,
                    named,
                    in_text,
                }
            })
            .collect();
        found
    }
}

impl Index {
    /// The pages whose names are nearest to `name`, the nearest first, each with how near it
    /// is, from 0 to 1: what to look at before a page of that name is written, in case it
    /// exists under another. A name is near if most of its words are in `name` and most of
    /// the words of `name` are in it, whatever the text of the page says.
    pub fn alike(&self, name: &str, limit: usize) -> Vec<(usize, f32)> {
        let typed: Vec<(String, String)> = words(name)
            .into_iter()
            .filter(|word| !is_small(&word.text))
            .map(|word| {
                let word_stem = stem(&word.text);
                (word.text, word_stem)
            })
            .collect();
        if typed.is_empty() {
            return Vec::new();
        }
        let near = |other: &Name| -> f32 {
            let mut covered = vec![0.0f32; other.words.len()];
            let mut matched = 0.0;
            for (word, word_stem) in &typed {
                let best = other
                    .words
                    .iter()
                    .zip(&other.stems)
                    .enumerate()
                    .filter_map(|(i, (written, written_stem))| close(word, word_stem, written, written_stem).map(|(score, _)| (i, score)))
                    .max_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((i, score)) = best {
                    covered[i] = covered[i].max(score);
                    matched += score;
                }
            }
            let counted: Vec<f32> = other
                .words
                .iter()
                .zip(&covered)
                .filter(|(word, _)| !is_small(word))
                .map(|(_, &score)| score)
                .collect();
            if counted.is_empty() {
                return 0.0;
            }
            (counted.iter().sum::<f32>() / counted.len() as f32) * (matched / typed.len() as f32)
        };
        let mut found: Vec<(usize, f32)> = self
            .names
            .iter()
            .enumerate()
            .map(|(doc, names)| (doc, names.iter().map(&near).fold(0.0, f32::max)))
            .filter(|&(_, score)| score >= 0.3)
            .collect();
        found.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| self.docs[a.0].title.cmp(&self.docs[b.0].title)));
        found.truncate(limit);
        found
    }
}

/// The parts of `text` that match a word of the query, as ranges of bytes: what a list of
/// results shows in bold.
pub fn marks(typed: &[String], text: &str) -> Vec<(usize, usize)> {
    let stems: Vec<String> = typed.iter().map(|word| stem(word)).collect();
    words(text)
        .into_iter()
        .filter(|written| {
            let written_stem = stem(&written.text);
            typed.iter().zip(&stems).any(|(word, word_stem)| {
                !is_small(word) && close(word, word_stem, &written.text, &written_stem).is_some_and(|(score, _)| score >= 0.45)
            })
        })
        .map(|written| (written.start, written.end))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::Entry;

    fn page(title: &str, aliases: &[&str], summary: &str, text: &str) -> Entry {
        Entry {
            title: title.to_string(),
            kind: "Concept".to_string(),
            key: "concept".to_string(),
            summary: summary.to_string(),
            aliases: aliases.iter().map(|alias| alias.to_string()).collect(),
            text: text.to_string(),
            weight: 1.0,
            ..Entry::default()
        }
    }

    const PAPER: &str = "belkin2019reconciling: Reconciling modern machine-learning practice and the classical bias–variance trade-off";

    fn wiki() -> Index {
        let mut entries = vec![
            page(
                "Double descent",
                &[],
                "Test error falls, rises near the interpolation threshold and falls again.",
                "In over-parameterized models the peak is at the interpolation threshold.",
            ),
            page(
                "Benign overfitting",
                &["Harmless interpolation"],
                "A model fits noisy training data exactly and still predicts well.",
                "The minimum-norm interpolator of a linear regression can generalize.",
            ),
            page(
                "Neural tangent kernel",
                &["NTK"],
                "The kernel that describes gradient descent on a wide network.",
                "At infinite width the kernel stays fixed during training.",
            ),
            page(
                "Edge of stability",
                &[],
                "The sharpness rises to two over the learning rate and stays there.",
                "Gradient descent with a fixed learning rate; see also the catapult mechanism.",
            ),
            page(
                "Implicit bias of gradient descent",
                &["Implicit regularization"],
                "Among the solutions that fit the data, gradient descent prefers some.",
                "On separable data it converges to the maximum-margin classifier.",
            ),
            page(
                "Gradient descent",
                &["GD"],
                "The basic first-order method.",
                "Each step moves against the gradient of the loss.",
            ),
            page(
                "Kernel",
                &[],
                "A symmetric positive-definite function.",
                "A kernel defines a Hilbert space.",
            ),
            page(
                "Stability of the algorithm",
                &[],
                "How much the output changes with one example.",
                "Uniform stability implies generalization.",
            ),
        ];
        entries.push(Entry {
            title: PAPER.to_string(),
            kind: "Paper".to_string(),
            key: "paper".to_string(),
            group: Some(Group::Paper),
            names: vec!["Mikhail Belkin".to_string(), "Daniel Hsu".to_string(), "2019".to_string()],
            summary: "Names double descent.".to_string(),
            weight: 0.9,
            ..Entry::default()
        });
        Index::build(entries)
    }

    fn titles(index: &Index, query: &str) -> Vec<String> {
        index
            .search(query, &Options::default())
            .hits
            .iter()
            .map(|hit| index.docs[hit.doc].title.clone())
            .collect()
    }

    fn first(index: &Index, query: &str) -> String {
        titles(index, query)
            .into_iter()
            .next()
            .unwrap_or_else(|| format!("nothing for {query}"))
    }

    #[test]
    fn a_page_is_found_by_its_name_however_it_is_typed() {
        let index = wiki();
        for (query, title) in [
            ("double descent", "Double descent"),
            ("descent double", "Double descent"),
            ("Double Descent!", "Double descent"),
            ("doub", "Double descent"),
            ("double decent", "Double descent"),
            ("dobule descnet", "Double descent"),
            ("bening overfiting", "Benign overfitting"),
            ("benign overfit", "Benign overfitting"),
            ("overfitting", "Benign overfitting"),
            ("harmless interpolation", "Benign overfitting"),
            ("ntk", "Neural tangent kernel"),
            ("tangent kernels", "Neural tangent kernel"),
            ("neural tangant", "Neural tangent kernel"),
            ("eos", "Edge of stability"),
            ("edge stability", "Edge of stability"),
            ("stability", "Edge of stability"),
            ("implicit regularisation", "Implicit bias of gradient descent"),
            ("gradient descent", "Gradient descent"),
            ("gd", "Gradient descent"),
            ("kernel", "Kernel"),
            ("belkin 2019", PAPER),
            ("bias variance tradeoff", PAPER),
        ] {
            assert_eq!(first(&index, query), title, "for {query}: {:?}", titles(&index, query));
        }
    }

    #[test]
    fn a_page_is_found_by_what_it_says() {
        let index = wiki();
        assert_eq!(first(&index, "catapult"), "Edge of stability");
        assert_eq!(first(&index, "maximum margin"), "Implicit bias of gradient descent");
        assert_eq!(first(&index, "over parameterized"), "Double descent");
        assert_eq!(first(&index, "overparameterized models"), "Double descent");
        assert_eq!(first(&index, "sharpness learning rate"), "Edge of stability");
        let found = index.search("catapult", &Options::default());
        assert_eq!(found.hits[0].in_text, ["catapult"]);
        assert!(!found.hits[0].named);
        assert!(index.search("sharpness", &Options::default()).hits[0].in_text.is_empty());
        // A page that its first letters find is found by its name, whatever its text says.
        let found = index.search("eos", &Options::default());
        assert!(found.hits[0].named && found.hits[0].in_text.is_empty());
        // A number is the number that was typed, or begins with it: 2017 is not 2019.
        assert_eq!(crate::text::closeness("2018", "2019"), None);
        assert!(crate::text::closeness("201", "2019").is_some());
        assert!(crate::text::closeness("belkin2019", "belkin2019reconciling").is_some());
    }

    #[test]
    fn the_name_counts_more_than_the_text_and_all_words_more_than_some() {
        let index = wiki();
        // The page that the words name, then the one whose name holds them, then the one whose
        // summary does, and last the one that has them in its running text.
        assert_eq!(
            titles(&index, "gradient descent"),
            [
                "Gradient descent",
                "Implicit bias of gradient descent",
                "Neural tangent kernel",
                "Edge of stability"
            ]
        );
        assert_eq!(titles(&index, "kernel")[..2], ["Kernel", "Neural tangent kernel"]);
        // A page that lacks a word is left out while another has them all.
        assert_eq!(titles(&index, "interpolation threshold peak"), ["Double descent"]);
        // No page has all of these, and the search still answers.
        assert_eq!(
            first(&index, "why is the tangent kernel constant at infinite width"),
            "Neural tangent kernel"
        );
        // The small words of a question do not have to be on the page.
        assert_eq!(titles(&index, "what is a kernel")[..2], ["Kernel", "Neural tangent kernel"]);
        assert_eq!(titles(&index, "why does it have an edge of stability"), ["Edge of stability"]);
        assert!(titles(&index, "zzzz").is_empty());
        assert!(titles(&index, "  ").is_empty());
    }

    #[test]
    fn a_search_is_narrowed_counted_and_cut() {
        let index = wiki();
        let all = index.search("descent", &Options::default());
        assert_eq!(all.groups, [5, 0, 1, 0, 0, 0]);
        assert_eq!((all.total, all.hits.len()), (6, 6));
        let papers = index.search(
            "descent",
            &Options {
                group: Some(Group::Paper),
                ..Options::default()
            },
        );
        assert_eq!((papers.total, papers.groups), (1, [5, 0, 1, 0, 0, 0]));
        let cut = index.search(
            "descent",
            &Options {
                limit: 2,
                key: Some("concept".to_string()),
                ..Options::default()
            },
        );
        assert_eq!((cut.total, cut.hits.len()), (5, 2));
        assert!(cut.hits[0].score >= cut.hits[1].score);
    }

    #[test]
    fn the_names_nearest_to_a_new_name_are_found() {
        let index = wiki();
        let alike = |name: &str| -> Vec<String> {
            index
                .alike(name, 3)
                .into_iter()
                .map(|(doc, _)| index.docs[doc].title.clone())
                .collect()
        };
        // A page under a longer name, a shorter one, another spelling and another of its names.
        assert_eq!(alike("Benign overfiting in regression")[0], "Benign overfitting");
        assert_eq!(alike("Tangent kernel")[0], "Neural tangent kernel");
        assert_eq!(alike("Implicit regularisation")[0], "Implicit bias of gradient descent");
        assert_eq!(alike("The edge of stability")[0], "Edge of stability");
        // The text of a page does not make its name near.
        assert!(alike("Catapult mechanism").is_empty());
        assert!(alike("Maximum margin").is_empty());
        assert!(alike("of the").is_empty());
        let (_, same) = index.alike("Double descent", 1)[0];
        assert!(same > 0.99);
    }

    #[test]
    fn the_words_that_matched_are_marked() {
        let typed = vec!["tangant".to_string(), "kern".to_string(), "of".to_string()];
        let text = "Neural tangent kernel of a network";
        let marked: Vec<&str> = marks(&typed, text).into_iter().map(|(start, end)| &text[start..end]).collect();
        assert_eq!(marked, ["tangent", "kernel"]);
    }
}
