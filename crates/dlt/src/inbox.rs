//! The literature inbox: papers that are new on arXiv and may belong on a page of the wiki.
//! The wiki watches for the name of every article that a hub lists, written or planned. A
//! paper is a candidate for a page when its title or its abstract has that name, and the
//! wiki has no note for the paper yet. Nobody has judged a candidate: the list says where to
//! look, and whoever takes one opens the paper.
//!
//! The matching reads text that was fetched and is tested without the network. The fetching
//! sends the names of pages to arXiv, through the `curl` program, and nothing else.

use std::collections::{BTreeMap, BTreeSet};
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Result, bail};

use dlt_core::analyze::Analysis;
use dlt_core::bib::arxiv_key;
use dlt_core::cite::{Listing, parse_arxiv_listings};
use dlt_core::model::NoteType;
use dlt_core::vault::Vault;

use crate::verify::{Answer, fetch};

/// The parts of arXiv in which the theory of deep learning appears.
const CATEGORIES: [&str; 6] = ["cs.LG", "stat.ML", "cs.NE", "math.ST", "cond-mat.dis-nn", "math.OC"];
/// arXiv asks for no more than one request in three seconds.
const PAUSE: Duration = Duration::from_secs(3);
/// How many names one request asks for, so that its address stays short.
const NAMES_IN_A_REQUEST: usize = 6;
/// How many papers one request can return.
const PAPERS_IN_AN_ANSWER: usize = 100;

/// A name that the wiki watches for, and the page it belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Term {
    pub hub: String,
    pub page: String,
    /// Whether the page is written.
    pub written: bool,
    /// The name in small letters, with one space between its words.
    pub words: String,
    /// A name of one word says too little in the middle of an abstract: it counts in a title.
    pub title_only: bool,
}

/// Small letters, digits and single spaces: what two spellings of a name have in common.
fn folded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out.trim().to_string()
}

/// The names that the wiki watches for: the name of every article that a hub lists, written
/// or planned, and the other names of a written one. In the order of the hubs, and of the
/// pages by name within a hub. `only` keeps one hub.
pub fn terms(vault: &Vault, an: &Analysis, only: Option<usize>) -> Vec<Term> {
    let mut terms = Vec::new();
    let mut hubs: Vec<usize> = (0..vault.notes.len())
        .filter(|&i| vault.notes[i].kind == NoteType::Hub)
        .filter(|&i| only.is_none_or(|hub| hub == i))
        .collect();
    hubs.sort_by_key(|&i| vault.notes[i].title.to_lowercase());
    for hub in hubs {
        let mut pages: Vec<(String, bool, Vec<String>)> = Vec::new();
        for &page in &an.links[hub] {
            let note = &vault.notes[page];
            if note.kind.is_knowledge() {
                let mut names = vec![note.title.clone()];
                names.extend(note.aliases.iter().cloned());
                pages.push((note.name.clone(), true, names));
            }
        }
        for wanted in an.wanted.values() {
            if wanted.listed_on.contains(&hub) && wanted.kind.is_knowledge() {
                pages.push((wanted.name.clone(), false, vec![wanted.name.clone()]));
            }
        }
        pages.sort_by_key(|(name, _, _)| name.to_lowercase());
        pages.dedup_by(|a, b| a.0 == b.0);
        for (page, written, names) in pages {
            let mut seen = BTreeSet::new();
            for name in names {
                let words = folded(&name);
                // A name of fewer than four letters is an abbreviation that means many things.
                if words.len() < 4 || !seen.insert(words.clone()) {
                    continue;
                }
                terms.push(Term {
                    hub: vault.notes[hub].name.clone(),
                    page: page.clone(),
                    written,
                    title_only: !words.contains(' '),
                    words,
                });
            }
        }
    }
    terms
}

/// Whether a folded text has the words of a name, as whole words. A plural counts.
fn has(text: &str, words: &str) -> bool {
    let padded = format!(" {text} ");
    padded.contains(&format!(" {words} ")) || padded.contains(&format!(" {words}s "))
}

/// A paper that may belong on a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub paper: Listing,
    /// The name is in the title, and not only in the abstract.
    pub in_title: bool,
}

/// The candidates of one page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub hub: String,
    pub page: String,
    pub written: bool,
    /// Those with the name in the title first, and the newest first among them.
    pub candidates: Vec<Candidate>,
}

/// Puts each paper on the pages whose name it has. A paper that the wiki has a note for is
/// no candidate. The pages are in the order of the terms, and a page without a candidate is
/// left out.
pub fn sort(terms: &[Term], papers: &[Listing], known: &BTreeSet<String>) -> Vec<Page> {
    let mut pages: Vec<Page> = Vec::new();
    let folded_papers: Vec<(String, String)> = papers.iter().map(|paper| (folded(&paper.title), folded(&paper.summary))).collect();
    for term in terms {
        let at = match pages.iter().position(|page| page.hub == term.hub && page.page == term.page) {
            Some(at) => at,
            None => {
                pages.push(Page {
                    hub: term.hub.clone(),
                    page: term.page.clone(),
                    written: term.written,
                    candidates: Vec::new(),
                });
                pages.len() - 1
            }
        };
        for (paper, (title, summary)) in papers.iter().zip(&folded_papers) {
            if known.contains(&paper.id) {
                continue;
            }
            let in_title = has(title, &term.words);
            if !in_title && (term.title_only || !has(summary, &term.words)) {
                continue;
            }
            match pages[at].candidates.iter_mut().find(|candidate| candidate.paper.id == paper.id) {
                Some(candidate) => candidate.in_title |= in_title,
                None => pages[at].candidates.push(Candidate {
                    paper: paper.clone(),
                    in_title,
                }),
            }
        }
    }
    for page in &mut pages {
        page.candidates.sort_by(|a, b| {
            b.in_title
                .cmp(&a.in_title)
                .then_with(|| b.paper.published.cmp(&a.paper.published))
                .then_with(|| a.paper.id.cmp(&b.paper.id))
        });
    }
    pages.retain(|page| !page.candidates.is_empty());
    pages
}

/// The identifiers of the papers that the wiki has a note for.
pub fn known(vault: &Vault) -> BTreeSet<String> {
    vault
        .notes
        .iter()
        .filter(|note| note.kind == NoteType::Paper)
        .filter_map(|note| note.arxiv.as_deref().map(arxiv_key))
        .collect()
}

/// A text as part of an address.
fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' => out.push(byte as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// The address that asks arXiv for the papers of these days that have one of these names.
/// The days are written "20261202".
pub fn query(names: &[&str], from: &str, to: &str) -> String {
    let categories: Vec<String> = CATEGORIES.iter().map(|category| format!("cat:{category}")).collect();
    let fields: Vec<String> = names
        .iter()
        .flat_map(|name| [format!("ti:\"{name}\""), format!("abs:\"{name}\"")])
        .collect();
    let search = format!(
        "({}) AND submittedDate:[{from}0000 TO {to}2359] AND ({})",
        categories.join(" OR "),
        fields.join(" OR ")
    );
    format!(
        "https://export.arxiv.org/api/query?search_query={}&sortBy=submittedDate&sortOrder=descending&max_results={PAPERS_IN_AN_ANSWER}",
        encode(&search)
    )
}

/// What arXiv lists for these terms in these days, each paper once. The second value counts
/// the requests that were cut off at the most that one answer holds.
pub fn fetch_papers(terms: &[Term], from: &str, to: &str) -> Result<(Vec<Listing>, usize)> {
    let mut names: Vec<&str> = terms.iter().map(|term| term.words.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    let mut papers: BTreeMap<String, Listing> = BTreeMap::new();
    let mut cut_off = 0;
    for (k, chunk) in names.chunks(NAMES_IN_A_REQUEST).enumerate() {
        if k > 0 {
            sleep(PAUSE);
        }
        let url = query(chunk, from, to);
        let feed = match fetch(&url, None)? {
            Answer::Found(feed) if feed.contains("<feed") => feed,
            Answer::Found(_) | Answer::Missing => bail!("arXiv gave no usable answer; run the command again later"),
            Answer::Unreachable(why) => bail!("arXiv could not be asked ({why}); run the command again later"),
        };
        let listed = parse_arxiv_listings(&feed);
        if listed.len() >= PAPERS_IN_AN_ANSWER {
            cut_off += 1;
        }
        for paper in listed {
            papers.entry(paper.id.clone()).or_insert(paper);
        }
    }
    Ok((papers.into_values().collect(), cut_off))
}

/// The authors of a paper in a few words: "Ann Smith", "Ann Smith and Bo Chen", "Ann Smith et al.".
pub fn authors(paper: &Listing) -> String {
    match paper.authors.as_slice() {
        [] => "no author named".to_string(),
        [one] => one.clone(),
        [one, two] => format!("{one} and {two}"),
        [one, ..] => format!("{one} et al."),
    }
}

/// What an issue holds is 65536 characters; the list stops before that.
const ISSUE_HOLDS: usize = 60_000;

/// The list as Markdown, for an issue: a heading for each hub, a line for each page, and
/// under it at most `limit` candidates. A list that an issue cannot hold is cut, and says so.
pub fn markdown(pages: &[Page], from: &str, to: &str, limit: usize, cut_off: usize) -> String {
    let papers: BTreeSet<&str> = pages
        .iter()
        .flat_map(|page| &page.candidates)
        .map(|candidate| candidate.paper.id.as_str())
        .collect();
    if pages.is_empty() {
        return format!(
            "No paper that was put on arXiv from {from} to {to} has the name of one of these pages in its title or its abstract, apart from those that the wiki has a note for.\n"
        );
    }
    let mut out = format!(
        "Papers that were put on arXiv from {from} to {to} and that have the name of a page of the wiki in their title or their abstract: \
         {} for {}. The wiki has no note for any of them.\n\n\
         Nobody has judged them. A name in a title is a better sign than a name in an abstract, and many of these will turn out to belong nowhere. \
         To take one, open the paper, and follow `AGENTS.md`: a paper note, the statements with the passages that state them, and the page they belong on. \
         `./dlt inbox` prints this list for today.\n",
        papers.len(),
        if pages.len() == 1 {
            "1 page".to_string()
        } else {
            format!("{} pages", pages.len())
        }
    );
    let mut hub = "";
    for (k, page) in pages.iter().enumerate() {
        let mut part = String::new();
        if page.hub != hub {
            part.push_str(&format!("\n## {}\n", page.hub));
        }
        part.push_str(&format!(
            "\n**{}**{}\n\n",
            page.page,
            if page.written { "" } else { " (planned, not written)" }
        ));
        for candidate in page.candidates.iter().take(limit) {
            let paper = &candidate.paper;
            part.push_str(&format!(
                "- [{}](https://arxiv.org/abs/{}). {}, {}.{}\n",
                paper.title.replace('[', "(").replace(']', ")"),
                paper.id,
                authors(paper),
                paper.published,
                if candidate.in_title { " In the title." } else { "" }
            ));
        }
        if page.candidates.len() > limit {
            part.push_str(&format!("- and {} more\n", page.candidates.len() - limit));
        }
        if out.len() + part.len() > ISSUE_HOLDS {
            out.push_str(&format!(
                "\nThe list stops here, because it is longer than an issue holds: {} more pages have candidates. `./dlt inbox` prints all of them.\n",
                pages.len() - k
            ));
            break;
        }
        hub = &page.hub;
        out.push_str(&part);
    }
    if cut_off > 0 {
        out.push_str(&format!(
            "\nThe list is not complete: {cut_off} of the requests to arXiv returned as many papers as one answer holds, and the older ones of those days are missing.\n"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term(page: &str, words: &str) -> Term {
        Term {
            hub: "Topic".to_string(),
            page: page.to_string(),
            written: true,
            words: words.to_string(),
            title_only: !words.contains(' '),
        }
    }

    fn paper(id: &str, title: &str, summary: &str, published: &str) -> Listing {
        Listing {
            id: id.to_string(),
            title: title.to_string(),
            authors: vec!["Ann Smith".to_string(), "Bo Chen".to_string(), "Cy Diaz".to_string()],
            published: published.to_string(),
            summary: summary.to_string(),
        }
    }

    #[test]
    fn a_name_is_found_as_whole_words_in_any_spelling() {
        assert_eq!(folded("Bias–variance  Trade-off"), "bias variance trade off");
        assert!(has(&folded("On Double-Descent curves"), "double descent"));
        assert!(has(&folded("Neural tangent kernels at finite width"), "neural tangent kernel"));
        assert!(!has(&folded("Undouble descenting"), "double descent"));
    }

    #[test]
    fn a_paper_goes_to_the_pages_whose_name_it_has() {
        let terms = [term("Double descent", "double descent"), term("Grokking", "grokking")];
        let papers = [
            paper("2612.00001", "A theory of double descent", "We study it.", "2026-12-01"),
            paper(
                "2612.00002",
                "Regression in high dimension",
                "We observe double descent.",
                "2026-12-03",
            ),
            paper("2612.00003", "Delayed generalization", "A form of grokking appears.", "2026-12-04"),
            paper("2612.00004", "Grokking as a phase transition", "We explain it.", "2026-12-02"),
            paper("2612.00005", "Double descent, again", "Known already.", "2026-12-05"),
        ];
        let known = BTreeSet::from(["2612.00005".to_string()]);
        let pages = sort(&terms, &papers, &known);
        let ids = |page: &Page| page.candidates.iter().map(|c| c.paper.id.clone()).collect::<Vec<_>>();
        assert_eq!(pages.len(), 2);
        // The name in the title comes first, and the paper that the wiki has is left out.
        assert_eq!(ids(&pages[0]), ["2612.00001", "2612.00002"]);
        assert!(pages[0].candidates[0].in_title && !pages[0].candidates[1].in_title);
        // A name of one word counts in a title only.
        assert_eq!(ids(&pages[1]), ["2612.00004"]);

        let text = markdown(&pages, "2026-12-01", "2026-12-07", 1, 0);
        assert!(text.contains("3 for 2 pages"), "{text}");
        assert!(
            text.contains("## Topic\n\n**Double descent**\n\n- [A theory of double descent](https://arxiv.org/abs/2612.00001). Ann Smith et al., 2026-12-01. In the title.\n- and 1 more\n"),
            "{text}"
        );
    }

    #[test]
    fn the_request_names_the_days_the_categories_and_the_names() {
        let url = query(&["double descent"], "20261201", "20261207");
        assert!(
            url.starts_with("https://export.arxiv.org/api/query?search_query=%28cat%3Acs.LG+OR+cat%3Astat.ML"),
            "{url}"
        );
        assert!(url.contains("submittedDate%3A%5B202612010000+TO+202612072359%5D"), "{url}");
        assert!(url.contains("ti%3A%22double+descent%22+OR+abs%3A%22double+descent%22"), "{url}");
        assert!(url.ends_with("&sortBy=submittedDate&sortOrder=descending&max_results=100"), "{url}");
    }
}
