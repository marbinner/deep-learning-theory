//! `dlt verify`: ask the DOI registry what each cited paper is, and compare the answers with
//! the paper notes. This is the only part of the tool that uses the network. It sends the
//! identifiers of papers and nothing else, through the `curl` program.

use std::collections::BTreeMap;
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Result, bail};

use dlt_core::bib::arxiv_key;
use dlt_core::cite::{Record, compare, parse_arxiv, parse_csl};
use dlt_core::model::{Diagnostic, NoteType};
use dlt_core::vault::Vault;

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

/// What came back from one request.
enum Answer {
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

fn fetch(url: &str, accept: Option<&str>) -> Result<Answer> {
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
        Err(e) => bail!("`dlt verify` needs the `curl` program: {e}"),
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

/// Check the paper notes named in `only`, or all of them, and report what does not agree.
pub fn run(vault: &Vault, only: &[String]) -> Result<Vec<Diagnostic>> {
    let mut papers: Vec<usize> = Vec::new();
    if only.is_empty() {
        papers.extend((0..vault.notes.len()).filter(|&i| vault.notes[i].kind == NoteType::Paper));
    } else {
        for name in only {
            match vault.resolve(name).filter(|&i| vault.notes[i].kind == NoteType::Paper) {
                Some(i) => papers.push(i),
                None => bail!("there is no paper note named \"{name}\""),
            }
        }
    }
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
