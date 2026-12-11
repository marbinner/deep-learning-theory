//! The search as a page of the site asks for it: the index is handed over once, and each
//! search is answered with the list of what was found, as HTML that the page shows as it is.
//!
//! A request is a command on the first line. `load` takes the text of the index on the lines
//! that follow. `find` takes one `name=value` on each line:
//!
//! - `q`: what the reader typed.
//! - `shape`: `menu` for the short list under the search box, `page` for the page of results.
//! - `limit`: how many to show at most.
//! - `in`: the key of a [`Group`], to show that group only.
//! - `prefix`: what leads from the page that asks to the root of the site, as in `../../`.

use std::cell::RefCell;

use crate::index::{Group, Index};
use crate::query::{Found, Hit, Options, marks};

thread_local! {
    static INDEX: RefCell<Option<Index>> = const { RefCell::new(None) };
}

pub fn respond(request: &str) -> Result<String, String> {
    let (command, rest) = request.split_once('\n').unwrap_or((request, ""));
    match command.trim() {
        "load" => {
            let index = Index::from_text(rest)?;
            let pages = index.docs.len();
            INDEX.with(|held| *held.borrow_mut() = Some(index));
            Ok(pages.to_string())
        }
        "find" => INDEX.with(|held| {
            let held = held.borrow();
            let index = held.as_ref().ok_or("the index has not been handed over")?;
            find(index, rest)
        }),
        other => Err(format!("search does not know `{other}`")),
    }
}

/// The addresses of what a search finds, the best first, once the index has been handed over:
/// for a page that shows what is found in a way of its own, as the graph of all pages does.
pub fn addresses(query: &str, limit: usize) -> Option<Vec<String>> {
    INDEX.with(|held| {
        let held = held.borrow();
        let index = held.as_ref()?;
        let options = Options {
            group: None,
            key: None,
            limit,
        };
        let found = index.search(query, &options);
        Some(found.hits.iter().map(|hit| index.docs[hit.doc].address.clone()).collect())
    })
}

/// What a `find` asks for.
struct Asked<'a> {
    query: &'a str,
    page: bool,
    limit: usize,
    group: Option<Group>,
    prefix: &'a str,
}

fn find(index: &Index, request: &str) -> Result<String, String> {
    let mut asked = Asked {
        query: "",
        page: false,
        limit: 8,
        group: None,
        prefix: "",
    };
    for line in request.lines() {
        let (name, value) = line
            .split_once('=')
            .ok_or_else(|| format!("`{line}` is not of the form name=value"))?;
        match name {
            "q" => asked.query = value.trim(),
            "shape" => {
                asked.page = match value {
                    "menu" => false,
                    "page" => true,
                    _ => return Err(format!("there is no shape `{value}`")),
                }
            }
            "limit" => asked.limit = value.parse().map_err(|_| format!("`{value}` is not a number"))?,
            "in" if value.is_empty() => asked.group = None,
            "in" => asked.group = Some(Group::from_key(value).ok_or_else(|| format!("there is no group `{value}`"))?),
            "prefix" => asked.prefix = value,
            _ => return Err(format!("search takes no `{name}`")),
        }
    }
    let found = index.search(
        asked.query,
        &Options {
            group: asked.group,
            key: None,
            limit: asked.limit,
        },
    );
    Ok(if asked.page {
        page(index, &asked, &found)
    } else {
        menu(index, &asked, &found)
    })
}

fn escaped(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

/// `text` as HTML, with the words that match the query marked. Says whether any did.
fn marked(typed: &[String], text: &str, out: &mut String) -> bool {
    let found = marks(typed, text);
    let mut at = 0;
    for &(start, end) in &found {
        escaped(&text[at..start], out);
        out.push_str("<mark>");
        escaped(&text[start..end], out);
        out.push_str("</mark>");
        at = end;
    }
    escaped(&text[at..], out);
    !found.is_empty()
}

/// `text` as a part of an address.
fn in_address(text: &str, out: &mut String) {
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
}

/// The address of the page of results for this query, narrowed to a group or not.
fn results(asked: &Asked, group: Option<Group>, out: &mut String) {
    escaped(asked.prefix, out);
    out.push_str("search/?q=");
    in_address(asked.query, out);
    if let Some(group) = group {
        out.push_str("&amp;in=");
        out.push_str(group.key());
    }
}

/// The address of what was found. Where the words are in the running text of a note, the
/// address asks the browser to go to the first of them and to mark it.
fn address(index: &Index, asked: &Asked, hit: &Hit, out: &mut String) {
    let doc = &index.docs[hit.doc];
    escaped(asked.prefix, out);
    escaped(&doc.address, out);
    let note = matches!(doc.group, Group::Page | Group::Statement | Group::Paper);
    if let Some(word) = hit.in_text.first().filter(|_| note && !hit.named) {
        out.push_str("#:~:text=");
        in_address(word, out);
    }
}

/// The name of what was found, and another of its names if that is the one that was typed.
fn name(index: &Index, typed: &[String], hit: &Hit, out: &mut String) {
    let doc = &index.docs[hit.doc];
    out.push_str("<span class=\"name\">");
    if !marked(typed, &doc.title, out) {
        let mut alias = String::new();
        if let Some(other) = doc.aliases.iter().find(|alias| !marks(typed, alias).is_empty()) {
            marked(typed, other, &mut alias);
        }
        if !alias.is_empty() {
            out.push_str(" <span class=\"aka\">");
            out.push_str(&alias);
            out.push_str("</span>");
        }
    }
    out.push_str("</span>");
}

fn menu(index: &Index, asked: &Asked, found: &Found) -> String {
    let mut out = String::new();
    if found.words.is_empty() {
        return out;
    }
    if found.hits.is_empty() {
        return "<li class=\"empty\">Nothing matches. Try fewer words, or the first letters of a name.</li>".to_string();
    }
    for hit in &found.hits {
        let doc = &index.docs[hit.doc];
        out.push_str("<li><a href=\"");
        address(index, asked, hit, &mut out);
        out.push_str("\">");
        name(index, &found.words, hit, &mut out);
        out.push_str("<span class=\"kind\">");
        escaped(&doc.kind, &mut out);
        out.push_str("</span><span class=\"desc\">");
        marked(&found.words, &doc.summary, &mut out);
        out.push_str("</span></a></li>");
    }
    if found.total > found.hits.len() {
        out.push_str("<li class=\"more\"><a href=\"");
        results(asked, None, &mut out);
        out.push_str(&format!("\">All {} results</a></li>", found.total));
    }
    out
}

fn page(index: &Index, asked: &Asked, found: &Found) -> String {
    let mut out = String::new();
    if found.words.is_empty() {
        return out;
    }
    let all: usize = found.groups.iter().sum();
    out.push_str("<p class=\"search-count\">");
    match all {
        0 => out.push_str("Nothing matches <q>"),
        1 => out.push_str("One result for <q>"),
        _ => out.push_str(&format!("{all} results for <q>")),
    }
    escaped(asked.query, &mut out);
    out.push_str("</q></p>");
    if all == 0 {
        out.push_str(
            "<p class=\"search-hint\">Try fewer words, another spelling, or the first letters of a name. \
             Every page is also listed under <a href=\"",
        );
        escaped(asked.prefix, &mut out);
        out.push_str("all/\">All pages</a>.</p>");
        return out;
    }

    // One group, or all of them.
    out.push_str("<nav class=\"search-groups\" aria-label=\"Narrow the results\">");
    let mut choice = |group: Option<Group>, label: &str, count: usize| {
        out.push_str("<a href=\"");
        results(asked, group, &mut out);
        out.push_str(if group == asked.group { "\" aria-current=\"true\">" } else { "\">" });
        out.push_str(&format!("{label} <span>{count}</span></a>"));
    };
    choice(None, "All", all);
    for (group, &count) in Group::ALL.into_iter().zip(&found.groups) {
        if count > 0 || asked.group == Some(group) {
            choice(Some(group), group.plural(), count);
        }
    }
    out.push_str("</nav>");

    out.push_str("<ol class=\"search-hits\">");
    for hit in &found.hits {
        let doc = &index.docs[hit.doc];
        out.push_str("<li><a href=\"");
        address(index, asked, hit, &mut out);
        out.push_str("\">");
        name(index, &found.words, hit, &mut out);
        out.push_str("</a> <span class=\"kind\">");
        escaped(&doc.kind, &mut out);
        out.push_str("</span>");
        if !doc.summary.is_empty() {
            out.push_str("<p class=\"desc\">");
            marked(&found.words, &doc.summary, &mut out);
            out.push_str("</p>");
        }
        if !hit.in_text.is_empty() {
            out.push_str("<p class=\"where\">In its text: ");
            for (i, word) in hit.in_text.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str("<mark>");
                escaped(word, &mut out);
                out.push_str("</mark>");
            }
            out.push_str("</p>");
        }
        out.push_str("</li>");
    }
    out.push_str("</ol>");
    if found.total > found.hits.len() {
        out.push_str(&format!(
            "<p class=\"search-hint\">These are the first {} of {}. Add a word or choose a type to narrow them down.</p>",
            found.hits.len(),
            found.total
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::Entry;

    fn load() {
        let entries = vec![
            Entry {
                title: "Benign overfitting".to_string(),
                kind: "Phenomenon".to_string(),
                key: "phenomenon".to_string(),
                address: "wiki/benign-overfitting/".to_string(),
                summary: "Fitting noise & still predicting well.".to_string(),
                aliases: vec!["Harmless interpolation".to_string()],
                text: "The catapult is elsewhere.".to_string(),
                ..Entry::default()
            },
            Entry {
                title: "Neural tangent kernel".to_string(),
                kind: "Framework".to_string(),
                key: "framework".to_string(),
                address: "wiki/neural-tangent-kernel/".to_string(),
                summary: "The kernel of a wide network.".to_string(),
                aliases: vec!["NTK".to_string()],
                ..Entry::default()
            },
            Entry {
                title: "Overfitting <in> theory".to_string(),
                kind: "Not written yet".to_string(),
                key: "planned".to_string(),
                group: Some(Group::Planned),
                address: "wanted/#overfitting-in-theory".to_string(),
                ..Entry::default()
            },
        ];
        let text = Index::build(entries).to_text();
        assert_eq!(respond(&format!("load\n{text}")), Ok("3".to_string()));
    }

    #[test]
    fn a_page_that_shows_pages_its_own_way_is_told_their_addresses() {
        load();
        assert_eq!(addresses("ntk", 5), Some(vec!["wiki/neural-tangent-kernel/".to_string()]));
        assert_eq!(addresses("overfitting", 1).map(|found| found.len()), Some(1));
        // Before the index is handed over there is nothing to ask.
        std::thread::spawn(|| assert_eq!(addresses("ntk", 5), None)).join().unwrap();
    }

    #[test]
    fn the_menu_lists_what_was_found_with_the_matching_words_marked() {
        load();
        let menu = respond("find\nq=bening overfiting\nprefix=../../").unwrap();
        assert!(
            menu.starts_with(
                "<li><a href=\"../../wiki/benign-overfitting/\"><span class=\"name\"><mark>Benign</mark> <mark>overfitting</mark></span>\
                 <span class=\"kind\">Phenomenon</span><span class=\"desc\">Fitting noise &amp; still predicting well.</span></a></li>"
            ),
            "{menu}"
        );
        // A name that was typed and is not the title is shown next to it.
        let menu = respond("find\nq=harmless\nprefix=").unwrap();
        assert!(
            menu.contains("<span class=\"name\">Benign overfitting <span class=\"aka\"><mark>Harmless</mark> interpolation</span></span>"),
            "{menu}"
        );
        let menu = respond("find\nq=ntk").unwrap();
        assert!(
            menu.contains("Neural tangent kernel <span class=\"aka\"><mark>NTK</mark></span>"),
            "{menu}"
        );
        // A word of the running text leads to that word in the page.
        let menu = respond("find\nq=catapult").unwrap();
        assert!(menu.contains("href=\"wiki/benign-overfitting/#:~:text=catapult\""), "{menu}");
        // What does not fit is behind a link to all of it.
        let menu = respond("find\nq=overfitting & more\nlimit=1\nprefix=../").unwrap();
        assert!(
            menu.ends_with("<li class=\"more\"><a href=\"../search/?q=overfitting%20%26%20more\">All 2 results</a></li>"),
            "{menu}"
        );
        assert!(respond("find\nq=zzzz").unwrap().starts_with("<li class=\"empty\">"));
        assert_eq!(respond("find\nq= "), Ok(String::new()));
    }

    #[test]
    fn the_page_of_results_counts_them_by_group_and_narrows_them() {
        load();
        let page = respond("find\nq=overfitting\nshape=page\nprefix=../").unwrap();
        assert!(
            page.starts_with("<p class=\"search-count\">2 results for <q>overfitting</q></p>"),
            "{page}"
        );
        assert!(
            page.contains("<a href=\"../search/?q=overfitting\" aria-current=\"true\">All <span>2</span></a>"),
            "{page}"
        );
        assert!(
            page.contains("<a href=\"../search/?q=overfitting&amp;in=planned\">Not written yet <span>1</span></a>"),
            "{page}"
        );
        assert!(page.contains("<mark>Overfitting</mark> &lt;in&gt; theory"), "{page}");
        assert_eq!(page.matches("<li>").count(), 2);

        let page = respond("find\nq=overfitting\nshape=page\nin=planned\nprefix=../").unwrap();
        assert_eq!(page.matches("<li>").count(), 1);
        assert!(page.contains("&amp;in=planned\" aria-current=\"true\">"), "{page}");
        assert!(page.contains("href=\"../wanted/#overfitting-in-theory\""), "{page}");

        let page = respond("find\nq=catapult\nshape=page").unwrap();
        assert!(page.starts_with("<p class=\"search-count\">One result for"), "{page}");
        assert!(page.contains("<p class=\"where\">In its text: <mark>catapult</mark></p>"), "{page}");

        let page = respond("find\nq=<zzzz>\nshape=page\nprefix=../").unwrap();
        assert!(
            page.starts_with("<p class=\"search-count\">Nothing matches <q>&lt;zzzz&gt;</q></p>"),
            "{page}"
        );
        assert!(page.contains("href=\"../all/\""));
    }

    #[test]
    fn a_request_that_cannot_be_answered_is_refused() {
        load();
        assert!(respond("find\nq=a\nshape=round").is_err());
        assert!(respond("find\nq=a\nin=nowhere").is_err());
        assert!(respond("find\nwhat").is_err());
        assert!(respond("dance").is_err());
        assert!(respond("load\nnot an index").is_err());
    }
}
