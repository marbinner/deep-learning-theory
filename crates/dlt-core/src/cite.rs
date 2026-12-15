//! What arXiv and the DOI registry say about a paper, and the comparison of a paper note with
//! it. This module reads text that the caller has fetched; it makes no request itself.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::bib::{Name, arxiv_key, fold, title_key};
use crate::vault::{Note, surname};

/// A paper as a registry records it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// Where the record comes from, as a contributor would write it: "arXiv:1903.08560".
    pub source: String,
    pub title: String,
    /// Family names of the authors, in order.
    pub families: Vec<String>,
    /// The earliest and the latest year that the record gives for the paper.
    pub years: Option<(i64, i64)>,
    /// The record is of a preprint: the paper may have been published later, elsewhere.
    pub preprint: bool,
}

/// Read the answer of the arXiv API to a query for a list of identifiers. The records are
/// keyed by identifier without version; an identifier that arXiv does not know is absent.
pub fn parse_arxiv(feed: &str) -> BTreeMap<String, Record> {
    let mut records = BTreeMap::new();
    for entry in feed.split("<entry>").skip(1) {
        let entry = entry.split("</entry>").next().unwrap_or(entry);
        let Some(id) = tag(entry, "id").first().and_then(|id| id.split("/abs/").nth(1).map(arxiv_key)) else {
            continue;
        };
        let Some(title) = tag(entry, "title").into_iter().next() else {
            continue;
        };
        let year = |name: &str| tag(entry, name).first().and_then(|date| date.get(..4)?.parse::<i64>().ok());
        let years = year("published").map(|first| (first, year("updated").unwrap_or(first).max(first)));
        records.insert(
            id.clone(),
            Record {
                source: format!("arXiv:{id}"),
                title,
                families: tag(entry, "name").iter().map(|name| surname(name)).collect(),
                years,
                preprint: true,
            },
        );
    }
    records
}

/// A paper as a listing of arXiv shows it: what a reader needs to decide whether to open it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    /// The identifier without its version.
    pub id: String,
    pub title: String,
    /// The authors' names as arXiv has them, in order.
    pub authors: Vec<String>,
    /// The day of the first version, "2026-12-07".
    pub published: String,
    pub summary: String,
}

/// Read the answer of the arXiv API to a search: every paper it lists, in its order.
pub fn parse_arxiv_listings(feed: &str) -> Vec<Listing> {
    let mut listings = Vec::new();
    for entry in feed.split("<entry>").skip(1) {
        let entry = entry.split("</entry>").next().unwrap_or(entry);
        let Some(id) = tag(entry, "id").first().and_then(|id| id.split("/abs/").nth(1).map(arxiv_key)) else {
            continue;
        };
        let Some(title) = tag(entry, "title").into_iter().next() else {
            continue;
        };
        listings.push(Listing {
            id,
            title,
            authors: tag(entry, "name"),
            published: tag(entry, "published")
                .first()
                .and_then(|date| date.get(..10))
                .unwrap_or_default()
                .to_string(),
            summary: tag(entry, "summary").into_iter().next().unwrap_or_default(),
        });
    }
    listings
}

/// The contents of every `<name>...</name>` element, as plain text on one line.
fn tag(xml: &str, name: &str) -> Vec<String> {
    let open = format!("<{name}");
    let close = format!("</{name}>");
    let mut found = Vec::new();
    let mut rest = xml;
    while let Some(at) = rest.find(&open) {
        let after = &rest[at + open.len()..];
        // `<name>` and `<name attr="...">`, but not `<namespace>`.
        let Some(end_of_tag) = after.find('>').filter(|_| after.starts_with(['>', ' '])) else {
            rest = after;
            continue;
        };
        let body = &after[end_of_tag + 1..];
        let Some(end) = body.find(&close) else { break };
        found.push(plain(&body[..end]));
        rest = &body[end + close.len()..];
    }
    found
}

/// Text without markup: tags removed, entities resolved, white space collapsed.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_tag = false;
    for c in text.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    let mut resolved = String::with_capacity(out.len());
    let mut rest = out.as_str();
    while let Some(at) = rest.find('&') {
        resolved.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let entity = after.find(';').filter(|&end| end <= 8).map(|end| &after[..end]);
        let character = entity.and_then(|entity| match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => {
                let code = entity.strip_prefix('#')?;
                let number = match code.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                    None => code.parse().ok()?,
                };
                char::from_u32(number)
            }
        });
        match (entity, character) {
            (Some(entity), Some(character)) => {
                resolved.push(character);
                rest = &after[entity.len() + 1..];
            }
            _ => {
                resolved.push('&');
                rest = after;
            }
        }
    }
    resolved.push_str(rest);
    resolved.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Read a record that the DOI registry returns in the CSL JSON format. `source` says which
/// identifier it is the record of, as in "doi:10.1214/21-AOS2133".
pub fn parse_csl(source: &str, json: &str) -> Result<Record, String> {
    let value: Value = serde_json::from_str(json).map_err(|e| format!("the record is not JSON: {e}"))?;
    let title = match &value["title"] {
        Value::String(title) => plain(title),
        Value::Array(titles) => titles.first().and_then(Value::as_str).map(plain).unwrap_or_default(),
        _ => String::new(),
    };
    if title.is_empty() {
        return Err("the record has no title".to_string());
    }
    let families = value["author"]
        .as_array()
        .map(|authors| {
            authors
                .iter()
                .filter_map(|author| {
                    let family = author["family"].as_str().map(str::to_string);
                    family.or_else(|| author["literal"].as_str().or(author["name"].as_str()).map(surname))
                })
                .collect()
        })
        .unwrap_or_default();
    let mut years: Vec<i64> = ["issued", "published", "published-print", "published-online"]
        .iter()
        .filter_map(|key| value[key]["date-parts"][0][0].as_i64())
        .collect();
    years.sort_unstable();
    Ok(Record {
        source: source.to_string(),
        title,
        families,
        years: years.first().copied().zip(years.last().copied()),
        preprint: false,
    })
}

/// Whether two titles are of the same paper: equal up to case, accents and punctuation, one
/// the other with a subtitle, or nearly the same words.
fn titles_agree(a: &str, b: &str) -> bool {
    let (x, y) = (title_key(a), title_key(b));
    if x == y {
        return true;
    }
    let (short, long) = if x.len() <= y.len() { (&x, &y) } else { (&y, &x) };
    if short.len() >= 20 && long.starts_with(short.as_str()) {
        return true;
    }
    let words = |title: &str| -> Vec<String> {
        let folded = fold(title);
        let mut words: Vec<String> = folded
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_string)
            .collect();
        words.sort();
        words.dedup();
        words
    };
    let (p, q) = (words(a), words(b));
    let common = p.iter().filter(|word| q.contains(word)).count();
    let all = p.len() + q.len() - common;
    all > 0 && common * 5 >= all * 4
}

/// A family name reduced to its letters, so that "Vanden-Eijnden" and "vanden Eijnden" agree.
fn family_key(family: &str) -> String {
    fold(family).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Whether two family names are of the same author. Registries differ on whether a particle
/// or the first half of a double name belongs to the family name, so one may end with the other.
fn families_agree(a: &str, b: &str) -> bool {
    let (x, y) = (family_key(a), family_key(b));
    let (short, long) = if x.len() <= y.len() { (&x, &y) } else { (&y, &x) };
    x == y || (short.len() >= 3 && long.ends_with(short.as_str()))
}

/// Whether two lists name the same authors in the same order. A name without a letter or a
/// digit is no author: a registry that reads "BigScience Workshop: Teven Le Scao" gives the
/// colon as an author of its own, and neither list is held to it.
fn authors_agree(a: &[String], b: &[String]) -> bool {
    let named = |names: &[String]| -> Vec<String> { names.iter().filter(|name| !family_key(name).is_empty()).cloned().collect() };
    let (a, b) = (named(a), named(b));
    a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| families_agree(x, y))
}

/// How many years after its last revision as a preprint a paper may be published.
const PUBLICATION_LAG: i64 = 5;

/// Compare a paper note with the records found for its identifiers. Each message names one
/// thing in the note that no record supports.
pub fn compare(paper: &Note, records: &[Record]) -> Vec<String> {
    let mut problems = Vec::new();
    if records.is_empty() {
        return problems;
    }
    let sources = records.iter().map(|r| r.source.as_str()).collect::<Vec<_>>().join(" and ");

    // Two identifiers that point to different papers.
    if let [first, second] = records
        && !titles_agree(&first.title, &second.title)
        && !authors_agree(&first.families, &second.families)
    {
        problems.push(format!(
            "{} and {} are different papers: \"{}\" and \"{}\"; the note must give identifiers of one paper",
            first.source, second.source, first.title, second.title
        ));
        return problems;
    }

    if !records.iter().any(|r| titles_agree(&paper.title, &r.title)) {
        problems.push(format!(
            "the title \"{}\" is not the title in {}, which is \"{}\"",
            paper.title, records[0].source, records[0].title
        ));
    }

    let families: Vec<String> = paper.authors.iter().map(|a| Name::parse(a).family).collect();
    if !records.iter().any(|r| authors_agree(&families, &r.families)) {
        let record = &records[0];
        let same_people =
            families.len() == record.families.len() && families.iter().all(|a| record.families.iter().any(|b| families_agree(a, b)));
        problems.push(if same_people {
            format!(
                "the authors are not in the order of {}: {}",
                record.source,
                record.families.join(", ")
            )
        } else {
            format!(
                "the authors ({}) are not the authors in {} ({}); list every author, in the paper's order",
                families.join(", "),
                record.source,
                record.families.join(", ")
            )
        });
    }

    // A preprint says when the paper was first posted. Publication may follow some years later,
    // and a published version says when.
    let first = records.iter().filter_map(|r| r.years).map(|span| span.0).min();
    let published = records
        .iter()
        .filter(|r| !r.preprint)
        .filter_map(|r| r.years)
        .map(|span| span.1)
        .max();
    let posted = records.iter().filter_map(|r| r.years).map(|span| span.1).max();
    if let (Some(year), Some(first), Some(posted)) = (paper.year, first, posted) {
        let (first, last) = match published {
            Some(published) => (first, published),
            None => (first - 1, posted + PUBLICATION_LAG),
        };
        if !(first..=last).contains(&year) {
            problems.push(if first == last {
                format!("the year {year} is not {first}, the year in {sources}")
            } else {
                format!("the year {year} is outside the range {first} to {last} given by {sources}")
            });
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title type="html">ArXiv Query</title>
  <entry>
    <id>http://arxiv.org/abs/2003.01054v2</id>
    <updated>2020-04-03T07:42:38Z</updated>
    <published>2020-03-02T17:39:31Z</published>
    <title>Double Trouble in Double Descent : Bias and Variance(s) in the Lazy
  Regime</title>
    <author><name>Stéphane d'Ascoli</name></author>
    <author><name>Maria Refinetti</name><arxiv:affiliation xmlns:arxiv="http://arxiv.org/schemas/atom">ENS</arxiv:affiliation></author>
    <author><name>Giulio Biroli</name></author>
    <author><name>Florent Krzakala</name></author>
  </entry>
  <entry>
    <id>http://arxiv.org/abs/1903.08560v5</id>
    <updated>2020-12-07T17:59:02Z</updated>
    <published>2019-03-19T16:53:11Z</published>
    <title>Surprises in High-Dimensional Ridgeless Least Squares Interpolation</title>
    <author><name>Trevor Hastie</name></author>
    <author><name>Andrea Montanari</name></author>
    <author><name>Saharon Rosset</name></author>
    <author><name>Ryan J. Tibshirani</name></author>
  </entry>
</feed>"#;

    const CSL: &str = r#"{"title": "Surprises in high-dimensional ridgeless least squares interpolation",
        "author": [{"family": "Hastie", "given": "Trevor"}, {"family": "Montanari", "given": "Andrea"},
                   {"family": "Rosset", "given": "Saharon"}, {"family": "Tibshirani", "given": "Ryan J."}],
        "issued": {"date-parts": [[2022, 4, 1]]}, "published-online": {"date-parts": [[2021, 11]]}}"#;

    fn paper(title: &str, authors: &[&str], year: i64) -> Note {
        let raw = format!(
            "---\ntype: paper\ntitle: \"{title}\"\nauthors: [{}]\nyear: {year}\narxiv: \"1903.08560\"\nsummary: A paper.\nreview: draft\n---\nText.\n",
            authors.join(", ")
        );
        let mut diags = Vec::new();
        let note = crate::vault::parse_note(
            "papers/hastie2022surprises.md",
            "wiki/papers/hastie2022surprises.md",
            raw,
            &mut diags,
        );
        assert!(diags.is_empty(), "{diags:#?}");
        note.expect("a paper note")
    }

    #[test]
    fn a_search_listing_of_arxiv_is_read_paper_by_paper() {
        let feed = "<feed><title>query</title>\
            <entry><id>http://arxiv.org/abs/2612.00001v2</id><updated>2026-12-03T10:00:00Z</updated><published>2026-12-01T09:00:00Z</published>\
            <title>A theory of\n  double descent</title><summary>  We study &lt;it&gt;\n at length. </summary>\
            <author><name>Ann Smith</name></author><author><name>Bo Chen</name></author></entry>\
            <entry><id>http://arxiv.org/abs/2612.00002v1</id><published>2026-12-02T09:00:00Z</published><title>Second</title><summary>Short.</summary></entry></feed>";
        let listings = parse_arxiv_listings(feed);
        assert_eq!(listings.len(), 2);
        assert_eq!(
            listings[0],
            Listing {
                id: "2612.00001".to_string(),
                title: "A theory of double descent".to_string(),
                authors: vec!["Ann Smith".to_string(), "Bo Chen".to_string()],
                published: "2026-12-01".to_string(),
                summary: "We study <it> at length.".to_string(),
            }
        );
        assert_eq!((listings[1].id.as_str(), listings[1].authors.len()), ("2612.00002", 0));
    }

    #[test]
    fn a_colon_after_the_name_of_a_group_is_no_author() {
        let names = |list: &[&str]| list.iter().map(|name| name.to_string()).collect::<Vec<_>>();
        let record = names(&["Workshop", ":", "Scao", "Fan"]);
        assert!(authors_agree(&names(&["Workshop", "Scao", "Fan"]), &record));
        assert!(authors_agree(&record, &record));
        assert!(!authors_agree(&names(&["Workshop", "Fan", "Scao"]), &record));
        assert!(!authors_agree(&names(&["Workshop", "Scao"]), &record));
    }

    #[test]
    fn records_are_read() {
        let records = parse_arxiv(FEED);
        assert_eq!(records.keys().collect::<Vec<_>>(), ["1903.08560", "2003.01054"]);
        let lazy = &records["2003.01054"];
        assert_eq!(
            lazy.title,
            "Double Trouble in Double Descent : Bias and Variance(s) in the Lazy Regime"
        );
        assert_eq!(lazy.families, ["d'Ascoli", "Refinetti", "Biroli", "Krzakala"]);
        assert_eq!(lazy.years, Some((2020, 2020)));
        assert_eq!(records["1903.08560"].years, Some((2019, 2020)));
        assert!(lazy.preprint);

        let record = parse_csl("doi:10.1214/21-AOS2133", CSL).unwrap();
        assert_eq!(record.source, "doi:10.1214/21-AOS2133");
        assert_eq!(record.families, ["Hastie", "Montanari", "Rosset", "Tibshirani"]);
        assert_eq!(record.years, Some((2021, 2022)));
        assert!(parse_csl("doi:10.1/x", "<html>").is_err());
        assert_eq!(
            plain("Bias&#8211;variance <i>trade-off</i> &amp;  more"),
            "Bias–variance trade-off & more"
        );
    }

    #[test]
    fn a_faithful_note_agrees_with_its_records() {
        let records = [
            parse_arxiv(FEED).remove("1903.08560").unwrap(),
            parse_csl("doi:10.1214/21-AOS2133", CSL).unwrap(),
        ];
        let authors = ["Trevor Hastie", "Andrea Montanari", "Saharon Rosset", "Ryan J. Tibshirani"];
        let note = paper(
            "Surprises in high-dimensional ridgeless least squares interpolation",
            &authors,
            2022,
        );
        assert_eq!(compare(&note, &records), Vec::<String>::new());
        // The year of the preprint is as good as the year of the journal.
        let note = paper(
            "Surprises in High-Dimensional Ridgeless Least Squares Interpolation",
            &authors,
            2019,
        );
        assert_eq!(compare(&note, &records), Vec::<String>::new());
    }

    #[test]
    fn what_no_record_supports_is_reported() {
        let records = [
            parse_arxiv(FEED).remove("1903.08560").unwrap(),
            parse_csl("doi:10.1214/21-AOS2133", CSL).unwrap(),
        ];
        let authors = ["Trevor Hastie", "Andrea Montanari", "Saharon Rosset", "Ryan J. Tibshirani"];

        let wrong_title = paper("Surprises in overparameterized regression", &authors, 2022);
        let found = compare(&wrong_title, &records);
        assert!(
            found.len() == 1 && found[0].contains("is not the title in arXiv:1903.08560"),
            "{found:#?}"
        );

        let missing_author = paper(
            "Surprises in high-dimensional ridgeless least squares interpolation",
            &authors[..3],
            2022,
        );
        let found = compare(&missing_author, &records);
        assert!(found.len() == 1 && found[0].contains("list every author"), "{found:#?}");

        let reordered = ["Andrea Montanari", "Trevor Hastie", "Saharon Rosset", "Ryan J. Tibshirani"];
        let found = compare(
            &paper(
                "Surprises in high-dimensional ridgeless least squares interpolation",
                &reordered,
                2022,
            ),
            &records,
        );
        assert!(found.len() == 1 && found[0].contains("not in the order"), "{found:#?}");

        let found = compare(
            &paper(
                "Surprises in high-dimensional ridgeless least squares interpolation",
                &authors,
                2016,
            ),
            &records,
        );
        assert!(found.len() == 1 && found[0].contains("the year 2016 is outside"), "{found:#?}");

        // An arXiv identifier and a DOI of two different papers.
        let mixed = [
            parse_arxiv(FEED).remove("2003.01054").unwrap(),
            parse_csl("doi:10.1214/21-AOS2133", CSL).unwrap(),
        ];
        let found = compare(
            &paper(
                "Surprises in high-dimensional ridgeless least squares interpolation",
                &authors,
                2022,
            ),
            &mixed,
        );
        assert!(found.len() == 1 && found[0].contains("are different papers"), "{found:#?}");
    }

    #[test]
    fn names_and_titles_are_compared_loosely() {
        assert!(families_agree("van der Maaten", "Maaten"));
        assert!(families_agree("Ben Arous", "Arous"));
        assert!(families_agree("Vanden-Eijnden", "vanden Eijnden"));
        assert!(families_agree("d'Ascoli", "D’Ascoli"));
        assert!(!families_agree("Li", "Liang"));
        assert!(titles_agree(
            "The generalization error of random features regression: Precise asymptotics and the double descent curve",
            "The Generalization Error of Random Features Regression"
        ));
        assert!(!titles_agree(
            "Deep double descent: where bigger models and more data hurt",
            "Deep learning"
        ));
        assert!(titles_agree(
            "Reconciling modern machine-learning practice and the classical bias–variance trade-off",
            "Reconciling modern machine learning practice and the bias-variance trade-off"
        ));
        assert!(!titles_agree(
            "Benign overfitting in linear regression",
            "Benign overfitting in ridge regression"
        ));
    }
}
