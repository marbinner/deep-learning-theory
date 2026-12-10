//! `dlt verify`: ask the DOI registry what each cited paper is, and compare the answers with
//! the paper notes; and read each paper that a statement quotes, as arXiv renders it or, for an
//! article published on a research site, as its page shows it, and look for the quote in it.
//! This is the only part of the tool that uses the network. It sends the identifiers and
//! addresses of papers and nothing else, through the `curl` program.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Result, bail};

use dlt_core::bib::arxiv_key;
use dlt_core::cite::{Record, compare, parse_arxiv, parse_csl};
use dlt_core::model::{Diagnostic, NoteType};
use dlt_core::quote;
use dlt_core::vault::{Note, Vault};

/// How the tool names itself to the services it asks.
const AGENT: &str = "dlt-citation-check";
/// The format in which the DOI registry describes a paper.
const CSL: &str = "application/vnd.citationstyles.csl+json";
/// arXiv registers every preprint under a DOI of this form.
const ARXIV_DOI: &str = "10.48550/arXiv.";
/// A short rest between requests to one service.
const PAUSE: Duration = Duration::from_millis(200);
/// arXiv asks for at most one request every three seconds, and turns away callers that it
/// finds too busy. The second attempt waits longer.
const ARXIV_PAUSES: [Duration; 2] = [Duration::from_secs(3), Duration::from_secs(15)];
/// How long the text of a paper is kept before it is read again.
const KEPT_FOR: Duration = Duration::from_secs(7 * 24 * 3600);

/// What came back from one request.
pub(crate) enum Answer {
    Found(String),
    /// The service answered that it has no such record.
    Missing,
    /// No answer, or one that says nothing about the paper.
    Unreachable(String),
}

/// What is known about one identifier after asking.
enum Outcome {
    Record(Record),
    /// The identifier is wrong; the text says why, and is reported as an error.
    NotFound(String),
    /// The services did not answer; the text says why, and is reported as a warning.
    Unverified(String),
}

pub(crate) fn fetch(url: &str, accept: Option<&str>) -> Result<Answer> {
    let mut command = Command::new("curl");
    command.args(["--silent", "--show-error", "--location", "--max-time", "40"]);
    // A paper note comes from a pull request: follow it to the web and nowhere else.
    command.args(["--proto", "=http,https", "--proto-redir", "=http,https"]);
    command.args(["--user-agent", AGENT, "--write-out", "\n%{http_code}"]);
    if let Some(accept) = accept {
        command.args(["--header", &format!("Accept: {accept}")]);
    }
    let output = match command.arg(url).output() {
        Ok(output) => output,
        Err(e) => bail!("this command needs the `curl` program: {e}"),
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let (body, status) = text.rsplit_once('\n').unwrap_or(("", &text));
    Ok(match status.trim().parse::<u16>() {
        Ok(200..=299) if output.status.success() => Answer::Found(body.to_string()),
        Ok(404 | 410) => Answer::Missing,
        Ok(status) if status > 0 => Answer::Unreachable(format!("the answer was HTTP {status}")),
        _ => Answer::Unreachable(String::from_utf8_lossy(&output.stderr).trim().to_string()),
    })
}

/// A DOI as part of an address.
fn encode(doi: &str) -> String {
    let mut out = String::with_capacity(doi.len());
    for byte in doi.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' | b'(' | b')' | b':' | b';' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// The record of a DOI. `what` is the identifier as the note gives it, "doi:..." or "arXiv:...".
fn registry(doi: &str, what: &str) -> Result<Outcome> {
    Ok(match fetch(&format!("https://doi.org/{}", encode(doi)), Some(CSL))? {
        Answer::Found(json) => match parse_csl(what, &json) {
            Ok(record) => Outcome::Record(record),
            Err(why) => Outcome::Unverified(format!("{what} could not be checked: {why}")),
        },
        Answer::Missing => Outcome::NotFound(format!("{what} does not exist; open the paper and copy its identifier")),
        Answer::Unreachable(why) => Outcome::Unverified(format!("{what} could not be checked: {why}")),
    })
}

/// The record of a preprint. The DOI registry is asked first, because it answers quickly and
/// from anywhere. If it has no record, arXiv itself is asked before the identifier is called
/// wrong, because the DOI of a new preprint takes a while to appear.
fn preprint(id: &str) -> Result<Outcome> {
    let what = format!("arXiv:{id}");
    let mut outcome = registry(&format!("{ARXIV_DOI}{id}"), &what)?;
    match &mut outcome {
        Outcome::Record(record) => record.preprint = true,
        Outcome::NotFound(_) => {
            let url = format!("https://export.arxiv.org/api/query?id_list={id}&max_results=1");
            let mut answer = Answer::Unreachable(String::new());
            for pause in ARXIV_PAUSES {
                sleep(pause);
                answer = fetch(&url, None)?;
                if matches!(answer, Answer::Found(_)) {
                    break;
                }
            }
            outcome = match answer {
                Answer::Found(feed) if feed.contains("<feed") => match parse_arxiv(&feed).remove(id) {
                    Some(record) => Outcome::Record(record),
                    None => Outcome::NotFound(format!("{what} does not exist; open the paper and copy its identifier")),
                },
                Answer::Found(_) | Answer::Missing => Outcome::NotFound(format!(
                    "{what} has no record in the DOI registry, and arXiv gave no usable answer; check the identifier"
                )),
                Answer::Unreachable(why) => Outcome::NotFound(format!(
                    "{what} has no record in the DOI registry, and arXiv could not be asked ({why}); check the identifier, or run the check again later if the preprint is new"
                )),
            };
        }
        Outcome::Unverified(_) => {}
    }
    Ok(outcome)
}

/// The paper notes and the statements named in `only`, or all of them.
fn chosen(vault: &Vault, only: &[String]) -> Result<(Vec<usize>, Vec<usize>)> {
    let (mut papers, mut statements) = (Vec::new(), Vec::new());
    if only.is_empty() {
        papers.extend((0..vault.notes.len()).filter(|&i| vault.notes[i].kind == NoteType::Paper));
        statements.extend((0..vault.notes.len()).filter(|&i| vault.notes[i].kind.is_statement()));
    }
    for name in only {
        match vault.resolve(name) {
            Some(i) if vault.notes[i].kind == NoteType::Paper => papers.push(i),
            Some(i) if vault.notes[i].kind.is_statement() => statements.push(i),
            _ => bail!("there is no paper note and no statement named \"{name}\""),
        }
    }
    Ok((papers, statements))
}

/// Where the text of a paper is kept once it has been read, so that it is fetched once.
fn kept(root: &Path, id: &str) -> PathBuf {
    let name: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    root.join(".dlt").join("sources").join(format!("{name}.txt"))
}

/// The text of the paper with this arXiv identifier, from the page that arXiv renders of it
/// or, for a paper from before arXiv did so, from the page of its sister project.
fn text_of(root: &Path, id: &str) -> Result<std::result::Result<String, String>> {
    let file = kept(root, id);
    // A paper gets new versions, so what was read of it is believed for a week.
    let recent = fs::metadata(&file)
        .and_then(|data| data.modified())
        .is_ok_and(|written| written.elapsed().is_ok_and(|age| age < KEPT_FOR));
    if recent && let Ok(text) = fs::read_to_string(&file) {
        return Ok(Ok(text));
    }
    let mut why = String::new();
    for address in [
        format!("https://arxiv.org/html/{id}"),
        format!("https://ar5iv.labs.arxiv.org/html/{id}"),
    ] {
        sleep(ARXIV_PAUSES[0]);
        match fetch(&address, None)? {
            // A page that is not the paper says so in a few words and has none of its markup.
            Answer::Found(page) if page.contains("ltx_") => {
                let text = quote::text_of_page(&page);
                if quote::words(&text).len() >= 300 {
                    if let Some(folder) = file.parent() {
                        // Kept if it can be; the check does not depend on it.
                        let _ = fs::create_dir_all(folder).and_then(|()| fs::write(&file, &text));
                    }
                    return Ok(Ok(text));
                }
                why = format!("{address} has too little text to be the paper");
            }
            Answer::Found(_) | Answer::Missing => why = format!("there is no rendering of it at {address}"),
            Answer::Unreachable(reason) => why = format!("{address} could not be read: {reason}"),
        }
    }
    Ok(Err(why))
}

/// The sites whose research articles are sources in their own right, published there and not
/// on arXiv: their pages carry the whole text of the article.
const ARTICLE_SITES: [&str; 5] = [
    "transformer-circuits.pub",
    "anthropic.com",
    "goodfire.ai",
    "goodfire.com",
    "distill.pub",
];

/// Whether a web address is an article on one of [`ARTICLE_SITES`].
pub(crate) fn on_article_site(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")) else {
        return false;
    };
    let full = rest.split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
    let host = full.strip_prefix("www.").unwrap_or(&full);
    // An article has a path: the front page of the site is not one.
    ARTICLE_SITES.contains(&host) && !rest[full.len()..].trim_matches('/').is_empty()
}

/// The text of an article on a research site, from its page.
fn text_of_article(root: &Path, name: &str, url: &str) -> Result<std::result::Result<String, String>> {
    let file = kept(root, name);
    let recent = fs::metadata(&file)
        .and_then(|data| data.modified())
        .is_ok_and(|written| written.elapsed().is_ok_and(|age| age < KEPT_FOR));
    if recent && let Ok(text) = fs::read_to_string(&file) {
        return Ok(Ok(text));
    }
    Ok(match fetch(url, None)? {
        Answer::Found(page) => {
            let text = quote::text_of_page(&page);
            if quote::words(&text).len() >= 300 {
                if let Some(folder) = file.parent() {
                    let _ = fs::create_dir_all(folder).and_then(|()| fs::write(&file, &text));
                }
                Ok(text)
            } else {
                Err(format!("{url} has too little text to be the article"))
            }
        }
        Answer::Missing => Err(format!("there is no page at {url}")),
        Answer::Unreachable(reason) => Err(format!("{url} could not be read: {reason}")),
    })
}

/// The text of a paper, from arXiv or from the research site that published it.
fn text_of_paper(root: &Path, paper: &Note) -> Result<std::result::Result<String, String>> {
    if let Some(id) = paper.arxiv.as_deref().map(arxiv_key) {
        return Ok(text_of(root, &id)?.map_err(|why| format!("the text of arXiv:{id} could not be read ({why})")));
    }
    match paper.url.as_deref() {
        Some(url) if on_article_site(url) => {
            Ok(text_of_article(root, &paper.name, url)?.map_err(|why| format!("the text of {} could not be read ({why})", paper.name)))
        }
        _ => Ok(Err(format!(
            "{} has no arXiv identifier and no address on a research site whose articles the tool reads ({})",
            paper.name,
            ARTICLE_SITES.join(", ")
        ))),
    }
}

/// The paper that a statement names as its source.
fn source_of<'a>(vault: &'a Vault, statement: &Note) -> Option<&'a Note> {
    let link = statement.linked("source").first()?;
    vault.resolve(&link.target).map(|i| &vault.notes[i])
}

/// The text of a cited paper as the check of the quotes reads it: `dlt source <key>`.
pub fn source(root: &Path, vault: &Vault, name: &str) -> Result<String> {
    let Some(paper) = vault
        .resolve(name)
        .map(|i| &vault.notes[i])
        .filter(|note| note.kind == NoteType::Paper)
    else {
        bail!("there is no paper note named \"{name}\"");
    };
    match text_of_paper(root, paper)? {
        Ok(text) => Ok(text),
        Err(why) => bail!("{why}. Open the paper where its note says it is"),
    }
}

/// Look for the quote of each chosen statement in the text of the paper it names as its
/// source. `only` names statements, or papers for the statements that quote them.
pub fn quotes(root: &Path, vault: &Vault, only: &[String]) -> Result<Vec<Diagnostic>> {
    let (papers, statements) = chosen(vault, only)?;
    let mut by_paper: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, note) in vault.notes.iter().enumerate().filter(|(_, note)| note.kind.is_statement()) {
        let Some(paper) = source_of(vault, note) else { continue };
        let asked = statements.contains(&i) || (!only.is_empty() && papers.iter().any(|&p| vault.notes[p].name == paper.name));
        if asked && !quote::blocks(&note.body).is_empty() {
            by_paper.entry(paper.name.clone()).or_default().push(i);
        }
    }
    let mut diags = Vec::new();
    let (mut compared, mut read) = (0, 0);
    for (name, quoting) in &by_paper {
        let paper = &vault.notes[vault.resolve(name).expect("the source was resolved above")];
        let text = text_of_paper(root, paper)?;
        read += usize::from(text.is_ok());
        for &i in quoting {
            let note = &vault.notes[i];
            for (line, words) in quote::blocks(&note.body) {
                let line = Some(note.body_line + line);
                match &text {
                    Err(why) => diags.push(Diagnostic::warning(
                        "quote-unverified",
                        &note.display_path,
                        line,
                        format!("{why}, so the quote was not compared with it: compare it by hand"),
                    )),
                    Ok(text) => {
                        compared += 1;
                        if let Err(miss) = quote::locate(&words, text) {
                            let part = if quote::parts(&words).len() > 1 {
                                format!("part {} of the quote", miss.part)
                            } else {
                                "the quote".to_string()
                            };
                            diags.push(Diagnostic::error(
                                "quote-not-found",
                                &note.display_path,
                                line,
                                format!(
                                    "{part} is not in the text of {name} as its page shows it: {} of its {} words differ from the nearest passage, which begins \"{}\". Copy the passage from what `dlt source {name}` prints, and write `[...]` for words you leave out",
                                    miss.differ, miss.of, miss.nearest
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }
    eprintln!("looked for {compared} quotes in the text of {read} papers");
    Ok(diags)
}

/// Check the paper notes named in `only`, or all of them, and report what does not agree.
pub fn run(vault: &Vault, only: &[String]) -> Result<Vec<Diagnostic>> {
    let (papers, _) = chosen(vault, only)?;
    let mut diags = Vec::new();
    let mut records: BTreeMap<usize, Vec<Record>> = BTreeMap::new();
    let mut file = |i: usize, outcome: Outcome| {
        let path = &vault.notes[i].display_path;
        match outcome {
            Outcome::Record(record) => records.entry(i).or_default().push(record),
            Outcome::NotFound(message) => diags.push(Diagnostic::error("citation-not-found", path, None, message)),
            Outcome::Unverified(message) => diags.push(Diagnostic::warning("citation-unverified", path, None, message)),
        }
    };

    for &i in &papers {
        let note = &vault.notes[i];
        if let Some(id) = note.arxiv.as_deref().map(arxiv_key) {
            file(i, preprint(&id)?);
            sleep(PAUSE);
        }
        if let Some(doi) = note.doi.as_deref() {
            file(i, registry(doi, &format!("doi:{doi}"))?);
            sleep(PAUSE);
        }
        // A paper with neither: its address must at least answer.
        if let (None, None, Some(url)) = (&note.arxiv, &note.doi, &note.url) {
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                file(i, Outcome::NotFound(format!("`url` must be a web address, found \"{url}\"")));
                continue;
            }
            match fetch(url, None)? {
                Answer::Found(_) => {}
                Answer::Missing => file(i, Outcome::NotFound(format!("nothing is found at {url}"))),
                Answer::Unreachable(why) => file(i, Outcome::Unverified(format!("{url} could not be checked: {why}"))),
            }
        }
    }

    for &i in &papers {
        let note = &vault.notes[i];
        for problem in compare(note, records.get(&i).map(Vec::as_slice).unwrap_or_default()) {
            diags.push(Diagnostic::error("citation-mismatch", &note.display_path, None, problem));
        }
    }
    diags.sort_by(|a, b| (&a.path, a.severity).cmp(&(&b.path, b.severity)));
    let checked = records.values().map(Vec::len).sum::<usize>();
    eprintln!("compared {} paper notes with {checked} records", papers.len());
    Ok(diags)
}

#[cfg(test)]
mod tests {
    use super::on_article_site;

    #[test]
    fn an_article_on_a_research_site_is_read_and_another_address_is_not() {
        assert!(on_article_site("https://transformer-circuits.pub/2022/toy_model/index.html"));
        assert!(on_article_site(
            "https://www.anthropic.com/research/tracing-thoughts-language-model"
        ));
        assert!(on_article_site(
            "https://www.goodfire.com/research/can-saes-capture-neural-geometry"
        ));
        assert!(on_article_site("https://distill.pub/2020/circuits/zoom-in/"));
        // The front page of a site is not an article, and a site that only resembles one is not it.
        assert!(!on_article_site("https://transformer-circuits.pub/"));
        assert!(!on_article_site("https://www.anthropic.com/"));
        assert!(!on_article_site("https://anthropic.com.example.org/research/x"));
        assert!(!on_article_site("https://notanthropic.com/research/x"));
        assert!(!on_article_site("https://openreview.net/forum?id=x"));
        assert!(!on_article_site("ftp://distill.pub/x"));
    }
}
