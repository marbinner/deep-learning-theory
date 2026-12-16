//! `dlt change`: what a change does to the wiki, compared with the branch it is meant for, and
//! whether it keeps the rules that only such a comparison can check. A new page is a draft. A
//! page that is renamed keeps its old name. And the description of the pull request says which
//! sources were opened, who wrote the text and why a warning remains.
//!
//! A change may be a new page or one corrected word. Whoever edits a page answers for what the
//! edit does: of the linter's warnings on the page, the description explains those that were
//! not there before.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

use dlt_core::analyze::{Analysis, analyze};
use dlt_core::config::Config;
use dlt_core::model::{Axis, Diagnostic, NoteType, Severity, contributor};
use dlt_core::quote;
use dlt_core::vault::{Vault, parse_wikilink};
use dlt_site::history::History;

/// Where a diagnostic about the description points.
const DESCRIPTION: &str = "pull request description";
/// The sections that a description has, as the template of the pull request lays them out.
const CHANGES: &str = "What this changes";
const SOURCES: &str = "Sources opened and read";
const WRITER: &str = "Written by";
const WARNINGS: &str = "Warnings that remain";

/// What happened to a file.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Added,
    Modified,
    Removed,
    /// Moved or renamed, from this path.
    Renamed(String),
}

#[derive(Clone, Debug)]
pub struct File {
    /// Path from the root of the repository.
    pub path: String,
    pub status: Status,
    /// What the file held before, for a note that was there before.
    pub before: Option<String>,
    /// Who had written the note before the change, as far as the history says.
    pub writers: Vec<String>,
}

/// A change: the files that differ from the branch the change is meant for.
#[derive(Clone, Debug, Default)]
pub struct Change {
    /// What the files were compared with, in words.
    pub against: String,
    pub files: Vec<File>,
    /// What the linter found on the wiki as it was before the change, where that could be
    /// worked out. Without it, every warning on a page of the change counts as the change's.
    pub earlier: Option<Vec<Diagnostic>>,
}

/// What `examine` found.
pub struct Report {
    /// What the change does, for a reader.
    pub summary: Vec<String>,
    /// The papers that the change cites and that the wiki did not cite there before, each as
    /// the line by which the description lists it.
    pub sources: Vec<String>,
    pub diagnostics: Vec<Diagnostic>,
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(["-c", "core.quotepath=false"])
        .args(args)
        // The folder of the configuration, which is the current one when its path has no folder.
        .current_dir(if root.as_os_str().is_empty() { Path::new(".") } else { root })
        .output()
        .context("cannot run git")?;
    if !output.status.success() {
        bail!("git {} failed: {}", args.join(" "), String::from_utf8_lossy(&output.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Reads the change from git: everything that differs from the point where the work left
/// `base`, whether it is committed or not.
pub fn read(cfg: &Config, base: Option<&str>) -> Result<Change> {
    let root = &cfg.root;
    let base = match base {
        Some(base) => base.to_string(),
        None => {
            // The branch as the remote has it, or the local one if there is no such record.
            let remote = format!("origin/{}", cfg.branch);
            if git(root, &["rev-parse", "--verify", "--quiet", &remote]).is_ok() {
                remote
            } else {
                cfg.branch.clone()
            }
        }
    };
    let start = git(root, &["merge-base", &base, "HEAD"]).with_context(|| {
        format!(
            "cannot compare with `{base}`; fetch it first, for example with `git fetch origin {}`",
            cfg.branch
        )
    })?;
    let start = start.trim();
    let is_note = |path: &str| path.starts_with(&format!("{}/", cfg.vault)) && path.ends_with(".md");
    let before = |path: &str| {
        if is_note(path) {
            git(root, &["show", &format!("{start}:{path}")]).ok()
        } else {
            None
        }
    };

    // Who wrote each note up to where the change starts: the change itself writes nothing yet.
    let history = History::read_at(cfg, Some(start));
    let writers = |path: &str| {
        if is_note(path) { history.writers(path) } else { Vec::new() }
    };

    let mut files = Vec::new();
    let listing = git(root, &["diff", "--name-status", "-M", "-z", start])?;
    let mut parts = listing.split('\0').filter(|part| !part.is_empty());
    while let Some(status) = parts.next() {
        let Some(path) = parts.next() else { break };
        let file = match status.chars().next() {
            Some('A') => File {
                path: path.to_string(),
                status: Status::Added,
                before: None,
                writers: Vec::new(),
            },
            Some('D') => File {
                path: path.to_string(),
                status: Status::Removed,
                before: before(path),
                writers: writers(path),
            },
            Some('R') => {
                // A rename is listed as the old path and then the new one.
                let Some(to) = parts.next() else { break };
                File {
                    path: to.to_string(),
                    status: Status::Renamed(path.to_string()),
                    before: before(path),
                    writers: writers(path),
                }
            }
            _ => File {
                path: path.to_string(),
                status: Status::Modified,
                before: before(path),
                writers: writers(path),
            },
        };
        files.push(file);
    }
    // Files that git does not follow yet are new.
    for path in git(root, &["ls-files", "--others", "--exclude-standard", "-z"])?
        .split('\0')
        .filter(|path| !path.is_empty())
    {
        files.push(File {
            path: path.to_string(),
            status: Status::Added,
            before: None,
            writers: Vec::new(),
        });
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let earlier = earlier(cfg, &files).ok();
    Ok(Change {
        against: format!("{base} ({})", &start[..start.len().min(8)]),
        files,
        earlier,
    })
}

/// What the linter found on the wiki as it was before the change. The wiki of today is copied
/// to a folder of its own, every note of the change is put back to what it was, and the copy is
/// checked. Nothing in the repository is written.
fn earlier(cfg: &Config, files: &[File]) -> Result<Vec<Diagnostic>> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.subsec_nanos());
    let dir = std::env::temp_dir().join(format!("dlt-before-{}-{stamp}", std::process::id()));
    let found = (|| {
        copy(&cfg.vault_dir(), &dir.join(&cfg.vault))?;
        let in_vault = |path: &str| path.starts_with(&format!("{}/", cfg.vault));
        let restore = |path: &str, before: &Option<String>| -> Result<()> {
            if !in_vault(path) || !path.ends_with(".md") {
                return Ok(());
            }
            let Some(text) = before else {
                bail!("what {path} held before is not known");
            };
            let to = dir.join(path);
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent)?;
            }
            Ok(fs::write(to, text)?)
        };
        for file in files.iter().filter(|file| in_vault(&file.path)) {
            match &file.status {
                Status::Added => {
                    let _ = fs::remove_file(dir.join(&file.path));
                }
                Status::Modified | Status::Removed => restore(&file.path, &file.before)?,
                Status::Renamed(from) => {
                    let _ = fs::remove_file(dir.join(&file.path));
                    restore(from, &file.before)?;
                }
            }
        }
        let vault = Vault::load(&dir.join(&cfg.vault), &cfg.vault)?;
        Ok(analyze(cfg, &vault).diagnostics)
    })();
    let _ = fs::remove_dir_all(&dir);
    found
}

/// Copies a folder with the files and folders in it. A link is not followed and not copied.
fn copy(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// How far a page has been checked, as a number that grows with it.
fn rank(review: Option<&str>) -> u8 {
    match review {
        Some("source-checked" | "independently-checked") => 2,
        Some("expert-reviewed") => 3,
        Some("draft") => 1,
        _ => 0,
    }
}

/// The value of a property in the properties of a note, read without the rest of the tool:
/// this is used on the text a note had before.
fn property(text: &str, key: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    lines.take_while(|line| line.trim() != "---").find_map(|line| {
        line.strip_prefix(key)?
            .strip_prefix(':')
            .map(|value| value.trim().trim_matches(['"', '\'']).to_string())
    })
}

/// A text without its comments.
fn uncommented(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        rest = rest[start..].find("-->").map_or("", |end| &rest[start + end + 3..]);
    }
    out + rest
}

/// What stands under a heading of the description, or `None` if there is no such heading.
fn section(description: &str, heading: &str) -> Option<String> {
    let mut found: Option<String> = None;
    for line in description.lines() {
        match line.trim().strip_prefix('#') {
            Some(title) => {
                if found.is_some() {
                    break;
                }
                if title.trim_start_matches('#').trim().eq_ignore_ascii_case(heading) {
                    found = Some(String::new());
                }
            }
            None => {
                if let Some(text) = &mut found {
                    text.push_str(line);
                    text.push('\n');
                }
            }
        }
    }
    found.map(|text| text.trim().to_string())
}

/// Whether a section says that there is nothing to say.
fn says_none(text: &str) -> bool {
    matches!(
        text.trim().trim_end_matches('.').to_lowercase().as_str(),
        "" | "none" | "n/a" | "na" | "-" | "nothing"
    )
}

/// Examines a change. `description` is the text of the pull request, if there is one yet.
pub fn examine(cfg: &Config, vault: &Vault, an: &Analysis, change: &Change, description: Option<&str>) -> Report {
    let mut diagnostics = Vec::new();
    let mut summary = Vec::new();
    let note_at = |path: &str| vault.notes.iter().position(|note| note.display_path == path);
    let in_vault = |path: &str| path.starts_with(&format!("{}/", cfg.vault));
    let is_rule = |path: &str| {
        path.starts_with(".github/")
            || path.starts_with(&format!("{}/meta/", cfg.vault))
            || matches!(path, "AGENTS.md" | "CLAUDE.md" | "LICENSE" | "LICENSE-CONTENT")
            || path == cfg.file
    };

    let mut added = Vec::new();
    let mut changed = Vec::new();
    let mut removed = Vec::new();
    let mut rules = Vec::new();
    let mut other = 0;
    // The papers that the pages of the change cite and did not cite before. What counts is what
    // a page names itself, in its text or as its source: the sources of a statement that it
    // only shows are the statement's.
    let mut cited: BTreeSet<usize> = BTreeSet::new();
    // The new statements that keep no words of their source: warnings of the change, like those
    // of the linter, to mend or to explain.
    let mut unquoted: Vec<Diagnostic> = Vec::new();
    // The words of every condition, read once if the change adds a condition.
    let mut likeness: Option<dlt_site::alike::Likeness> = None;
    let cites_of = |i: usize| {
        let note = &vault.notes[i];
        let is_paper = |to: &usize| vault.notes[*to].kind == NoteType::Paper;
        let mut papers: Vec<usize> = an.links[i].iter().copied().filter(is_paper).collect();
        papers.extend(
            note.linked("source")
                .iter()
                .filter_map(|link| vault.resolve(&link.target))
                .filter(is_paper),
        );
        if note.kind == NoteType::Paper {
            papers.push(i);
        }
        papers
    };

    // A page that is folded into another one hands on what it cited: the change removes it, its
    // name is now another name of the page that takes its place, and a claim that moves there
    // with its citation is not cited for the first time. By the page that takes its place.
    let mut handed_on: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for file in change.files.iter().filter(|file| file.status == Status::Removed) {
        let path = Path::new(&file.path);
        let name = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
        if let (true, Some(heir), Some(before)) = (in_vault(&file.path), vault.resolve(name), file.before.as_deref()) {
            handed_on.entry(heir).or_default().extend(papers_linked(vault, before));
        }
    }

    for file in &change.files {
        let path = file.path.as_str();
        if is_rule(path) || matches!(&file.status, Status::Renamed(from) if is_rule(from)) {
            rules.push(path);
            continue;
        }
        let Some(i) = note_at(path).filter(|_| in_vault(path)) else {
            match (&file.status, in_vault(path) && path.ends_with(".md")) {
                // A note that is gone. Its name may live on as another name of a note.
                (Status::Removed, true) => {
                    let name = Path::new(path).file_stem().and_then(|stem| stem.to_str()).unwrap_or(path);
                    removed.push(path);
                    if vault.resolve(name).is_none() {
                        diagnostics.push(Diagnostic::warning(
                            "page-removed",
                            path,
                            None,
                            format!(
                                "the page \"{name}\" is removed and its name leads nowhere now; say why in the pull request, or keep the name in the `aliases` of the page that takes its place"
                            ),
                        ));
                    }
                }
                _ => other += 1,
            }
            continue;
        };
        let note = &vault.notes[i];
        match &file.status {
            Status::Added => {
                added.push(i);
                cited.extend(cites_of(i));
                // A statement from a paper that the tool can read keeps the paper's words.
                let source = note.linked("source").first().and_then(|link| vault.resolve(&link.target));
                let readable = source.is_some_and(|paper| vault.notes[paper].arxiv.is_some());
                if note.kind.is_statement() && readable && quote::blocks(&note.body).is_empty() {
                    let key = &vault.notes[source.expect("it is readable")].name;
                    unquoted.push(Diagnostic::warning(
                        "no-quote",
                        path,
                        Some(1),
                        format!(
                            "a statement from a paper keeps the words in which the paper states it: add a `quote` block after the statement, with the passage copied from what `dlt source {key}` prints. If the paper states it in no one passage, as in a figure or a table, say so in the pull request"
                        ),
                    ));
                }
                // A condition is written once, and is placed in the order of the conditions.
                if !note.axes.is_empty() {
                    let likeness = likeness.get_or_insert_with(|| dlt_site::alike::Likeness::new(vault, an));
                    let like: Vec<String> = likeness
                        .nearest(vault, &note.title, &note.summary, &note.axes, 3)
                        .into_iter()
                        .filter(|&(other, alike)| alike >= dlt_site::alike::POINTED_OUT && !likeness.ordered(i, other))
                        .filter(|&(other, _)| !(note.family.is_some() && vault.notes[other].family.is_some()))
                        .map(|(other, _)| format!("[[{}]]", vault.notes[other].name))
                        .collect();
                    if !like.is_empty() {
                        unquoted.push(Diagnostic::warning(
                            "condition-alike",
                            path,
                            Some(1),
                            format!(
                                "this condition reads like {} on the same part of the setup, and no order is recorded between them. Read the other note. If every setup that meets one meets the other, name the weaker one in `implies` of the stronger. If the two are one condition, delete this note and name the other in its place, with this name in its `aliases` if it is worth finding. If they only sound alike, say how they differ under \"Warnings that remain\"",
                                like.join(" and ")
                            ),
                        ));
                    }
                }
                // A result says where it holds, so that the tables of what is known can place it.
                if dlt_site::known::claim(vault, an, i).is_some_and(|claim| claim.settings.is_empty()) {
                    unquoted.push(Diagnostic::warning(
                        "no-setting",
                        path,
                        Some(1),
                        "a result or conjecture says where it holds: name the model system in `models` or the architecture in `architectures`, by the name of a page that is written or that the hubs \"Model systems\" and \"Architectures\" plan. An assumption that names one counts for the statements that hold under it. The tables of what is known (`dlt known`) put the statement in the row of its setting. If it holds for no one model system or architecture, say so under \"Warnings that remain\"".to_string(),
                    ));
                }
                // It also says how it stands to each part of the setup, so that it can be put
                // beside every other statement part by part.
                if dlt_site::conditions::has_setting(note) {
                    let unrecorded = dlt_core::setting::setting(vault, &an.relations, i).unrecorded();
                    if !unrecorded.is_empty() {
                        let observed = note.rigor.as_deref() == Some("empirical");
                        unquoted.push(Diagnostic::warning(
                            "unrecorded-setting",
                            path,
                            Some(1),
                            format!(
                                "a result or a conjecture says how it stands to every part of the setup, and this one says nothing about: {}. For each part, name the condition that it holds under in `assumes` (`dlt conditions <part>` lists the conditions that exist, and `dlt new assumption \"<Name>\" --axis <part>` writes one from the source). List a part under `independent-of` only if the statement holds whatever is chosen there{}. Where the source does not let you tell, leave the part out and say so under \"Warnings that remain\": a part that is left out is a gap, and a part that is filled in wrongly is a false claim",
                                Axis::keys(&unrecorded),
                                if observed {
                                    "; an observation shows no such thing, and lists under `unreported` the parts that its source does not report"
                                } else {
                                    ""
                                }
                            ),
                        ));
                    }
                }
                // Whoever writes a page cannot be the one who checks it.
                if rank(note.review.as_deref()) > 1 {
                    diagnostics.push(Diagnostic::error(
                        "new-page-not-draft",
                        path,
                        Some(1),
                        format!(
                            "a new page is `review: draft`, and this one says `{}`: a page is checked by somebody else than its author, in a pull request of its own",
                            note.review.as_deref().unwrap_or_default()
                        ),
                    ));
                }
            }
            Status::Removed => {}
            Status::Modified | Status::Renamed(_) => {
                changed.push(i);
                let before = file.before.as_deref().unwrap_or_default();
                // A paper that the page did not name before is cited for the first time. A link
                // may name a paper by its title or an alias as well as by its citation key.
                let linked_before = papers_linked(vault, before);
                let handed_on = handed_on.get(&i);
                cited.extend(cites_of(i).into_iter().filter(|paper| {
                    !before.contains(&vault.notes[*paper].name)
                        && !linked_before.contains(paper)
                        && !handed_on.is_some_and(|papers| papers.contains(paper))
                }));
                let was = property(before, "review");
                if rank(note.review.as_deref()) > rank(was.as_deref()).max(1) {
                    summary.push(format!(
                        "checked: {} is now {} (was {}), checked by {}",
                        note.name,
                        note.review.as_deref().unwrap_or_default(),
                        was.as_deref().unwrap_or("unset"),
                        note.checked_by.as_deref().unwrap_or("nobody named")
                    ));
                    // Whoever checks a note opened what it was compared with, and says so.
                    cited.extend(cites_of(i));
                    // A note is checked by somebody other than those who wrote it.
                    if let Some(checker) = note.checked_by.as_deref()
                        && file.writers.iter().any(|writer| contributor(writer) == contributor(checker))
                    {
                        diagnostics.push(Diagnostic::error(
                            "checked-by-writer",
                            path,
                            Some(1),
                            format!(
                                "`checked-by` names {checker}, and the history of the repository names the same as a writer of this note (it was written by {}). A note is checked by somebody other than its writers: another person, or another model. Leave `review` and `checked-by` as they were",
                                file.writers.join(", ")
                            ),
                        ));
                    }
                }
                // An edit to a page that somebody checked, by somebody else: what the check
                // covered may not be what the page says now.
                let checker = property(before, "checked-by");
                if rank(was.as_deref()) > 1
                    && rank(note.review.as_deref()) > 1
                    && checker.as_deref().map(str::trim) == note.checked_by.as_deref().map(str::trim)
                {
                    diagnostics.push(Diagnostic::warning(
                        "checked-page-changed",
                        path,
                        Some(1),
                        format!(
                            "this page is `{}`, checked by {}, and the change edits it. If the edit changes what the page claims, that check no longer covers it: set `review: draft` and take out `checked-by`. If it does not (a spelling, a link, the layout), leave both and say so in the pull request",
                            note.review.as_deref().unwrap_or_default(),
                            note.checked_by.as_deref().unwrap_or("nobody named")
                        ),
                    ));
                }
                if let Status::Renamed(from) = &file.status {
                    let old = Path::new(from).file_stem().and_then(|stem| stem.to_str()).unwrap_or(from);
                    if vault.resolve(old) != Some(i) {
                        diagnostics.push(Diagnostic::error(
                            "renamed-without-alias",
                            path,
                            Some(1),
                            format!(
                                "the page was called \"{old}\"; keep that name in `aliases`, so that links and web addresses to it still arrive"
                            ),
                        ));
                    }
                }
            }
        }
    }

    let names = |notes: &[usize]| {
        notes
            .iter()
            .map(|&i| format!("{} ({})", vault.notes[i].name, vault.notes[i].kind.key()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut head = vec![format!("compared with {}", change.against)];
    if !added.is_empty() {
        head.push(format!("new pages: {}", names(&added)));
    }
    if !changed.is_empty() {
        head.push(format!("changed pages: {}", names(&changed)));
    }
    if !removed.is_empty() {
        head.push(format!("removed pages: {}", removed.join(", ")));
    }
    if other > 0 {
        head.push(format!("other files: {other}"));
    }
    if !rules.is_empty() {
        head.push(format!("rules and checks: {}", rules.join(", ")));
        diagnostics.push(Diagnostic::warning(
            "rules-changed",
            rules[0],
            None,
            format!(
                "this change alters the rules of the wiki or the checks on it ({}). A maintainer decides such a change, and it goes in a pull request of its own, apart from new pages",
                rules.join(", ")
            ),
        ));
    }
    if added.is_empty() && changed.is_empty() && removed.is_empty() && other == 0 && rules.is_empty() {
        head.push("nothing differs".to_string());
    }
    head.append(&mut summary);
    let mut summary = head;

    // How the description lists a paper: by its key, with the identifier that was opened.
    let identifiers = |paper: usize| {
        let note = &vault.notes[paper];
        let mut ids = vec![note.name.clone()];
        ids.extend(note.arxiv.clone());
        ids.extend(note.doi.clone());
        ids
    };
    let sources: Vec<String> = cited
        .iter()
        .map(|&paper| {
            let note = &vault.notes[paper];
            let id = match (&note.arxiv, &note.doi, &note.url) {
                (Some(arxiv), _, _) => format!("arXiv:{arxiv}"),
                (None, Some(doi), _) => format!("doi:{doi}"),
                (None, None, Some(url)) => url.clone(),
                (None, None, None) => "no identifier".to_string(),
            };
            format!("{}: {} ({id})", note.name, note.title)
        })
        .collect();

    // The warnings of the linter on the pages of this change, which the description explains:
    // those that the change adds. A warning that the page had before, with the same words, is
    // not the business of somebody who corrects a word in it.
    let touched: BTreeSet<&str> = added
        .iter()
        .chain(&changed)
        .map(|&i| vault.notes[i].display_path.as_str())
        .collect();
    let mut known: BTreeMap<(&str, &str, &str), usize> = BTreeMap::new();
    for d in change.earlier.iter().flatten().filter(|d| d.severity == Severity::Warning) {
        *known.entry((d.code, d.path.as_str(), d.message.as_str())).or_default() += 1;
    }
    let warnings: Vec<&Diagnostic> = an
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warning && touched.contains(d.path.as_str()))
        .filter(|d| match known.get_mut(&(d.code, d.path.as_str(), d.message.as_str())) {
            Some(left) if *left > 0 => {
                *left -= 1;
                false
            }
            _ => true,
        })
        .chain(&unquoted)
        .collect();
    diagnostics.extend(unquoted.iter().cloned());
    if !warnings.is_empty() {
        let mut places: Vec<String> = warnings.iter().map(|d| format!("{} ({})", d.code, d.path)).collect();
        places.dedup();
        summary.push(format!(
            "warnings that this change adds, to fix or to explain under \"{WARNINGS}\": {}",
            places.join(", ")
        ));
    }

    if let Some(description) = description {
        let description = uncommented(description);
        let mut missing = |heading: &str, what: &str| {
            diagnostics.push(Diagnostic::error(
                "description-incomplete",
                DESCRIPTION,
                None,
                format!(
                    "the description has nothing under \"## {heading}\": {what}. The sections are those of .github/pull_request_template.md"
                ),
            ));
        };
        if section(&description, CHANGES).is_none_or(|text| text.is_empty()) {
            missing(CHANGES, "say what the change does, in a sentence or two");
        }
        if section(&description, WRITER).is_none_or(|text| says_none(&text)) {
            missing(WRITER, "name the person, or the model and its version, that wrote the text");
        }
        match section(&description, SOURCES) {
            None => missing(SOURCES, "list every paper that the change cites, or write \"none\""),
            Some(text) if text.is_empty() => missing(SOURCES, "list every paper that the change cites, or write \"none\""),
            Some(text) => {
                let text = text.to_lowercase();
                for (&paper, line) in cited.iter().zip(&sources) {
                    if !identifiers(paper).iter().any(|id| text.contains(&id.to_lowercase())) {
                        diagnostics.push(Diagnostic::error(
                            "source-not-listed",
                            DESCRIPTION,
                            None,
                            format!(
                                "the change cites {line} for the first time, or marks as checked a note that comes from it, and \"## {SOURCES}\" does not list it. List every such paper, by its citation key or identifier, and only if you opened and read it"
                            ),
                        ));
                    }
                }
            }
        }
        if !warnings.is_empty() && section(&description, WARNINGS).is_none_or(|text| says_none(&text)) {
            let codes: BTreeSet<&str> = warnings.iter().map(|d| d.code).collect();
            diagnostics.push(Diagnostic::error(
                "warnings-not-explained",
                DESCRIPTION,
                None,
                format!(
                    "this change adds {} of `dlt check` ({}), and the description has nothing under \"## {WARNINGS}\": fix each warning, or say there why it does not apply",
                    if warnings.len() == 1 { "a warning".to_string() } else { format!("{} warnings", warnings.len()) },
                    codes.into_iter().collect::<Vec<_>>().join(", ")
                ),
            ));
        }
    }

    Report {
        summary,
        sources,
        diagnostics,
    }
}

/// The papers that a text links to, each link resolved as the vault resolves it: by the paper's
/// citation key, its title or one of its other names.
fn papers_linked(vault: &Vault, text: &str) -> BTreeSet<usize> {
    let mut found = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else { break };
        if let Some(target) = parse_wikilink(&format!("[[{}]]", &after[..end]))
            && let Some(i) = vault.resolve(&target)
            && vault.notes[i].kind == NoteType::Paper
        {
            found.insert(i);
        }
        rest = &after[end + 2..];
    }
    found
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    struct Fixture {
        dir: PathBuf,
    }

    impl Fixture {
        /// A vault with a hub, an article that cites a paper, and the paper.
        fn new(name: &str) -> Fixture {
            let dir = std::env::temp_dir().join(format!("dlt-change-test-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let fixture = Fixture { dir };
            fixture.write("Home.md", "---\ntype: home\nsummary: Home.\n---\nSee [[Topic]].\n");
            fixture.write(
                "hubs/Topic.md",
                "---\ntype: hub\nsummary: A hub.\n---\n- [[Article]] — an article.\n",
            );
            fixture.write(
                "papers/smith2020result.md",
                "---\ntype: paper\ntitle: \"A result\"\nauthors: [Ann Smith]\nyear: 2020\narxiv: \"2001.00001\"\nsummary: A paper.\nreview: draft\n---\nText.\n",
            );
            fixture.article("draft", "");
            fixture
        }

        fn write(&self, rel: &str, content: &str) {
            let path = self.dir.join("wiki").join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }

        fn article(&self, review: &str, more: &str) {
            self.write(
                "concepts/Article.md",
                &format!(
                    "---\ntype: concept\nsummary: An article.\nhome: \"[[Topic]]\"\nstatus: partial\nreview: {review}\n{more}---\nShown by [[smith2020result]].\n"
                ),
            );
        }

        fn examine(&self, files: Vec<File>, description: Option<&str>) -> Report {
            self.examine_after(files, None, description)
        }

        fn config(&self) -> Config {
            Config {
                title: "Test".to_string(),
                tagline: String::new(),
                home_title: None,
                base_url: String::new(),
                repo_url: String::new(),
                branch: "main".to_string(),
                vault: "wiki".to_string(),
                nav: Vec::new(),
                doi: None,
                root: self.dir.clone(),
                file: "site.yaml".to_string(),
            }
        }

        /// Examines a change with what the linter found before it, if that is given.
        fn examine_after(&self, files: Vec<File>, earlier: Option<Vec<Diagnostic>>, description: Option<&str>) -> Report {
            let cfg = self.config();
            let vault = Vault::load(&self.dir.join("wiki"), "wiki").unwrap();
            let an = analyze(&cfg, &vault);
            let change = Change {
                against: "main".to_string(),
                files,
                earlier,
            };
            examine(&cfg, &vault, &an, &change, description)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn file(path: &str, status: Status, before: Option<&str>) -> File {
        File {
            path: path.to_string(),
            status,
            before: before.map(str::to_string),
            writers: Vec::new(),
        }
    }

    fn codes(report: &Report) -> Vec<&'static str> {
        report.diagnostics.iter().map(|d| d.code).collect()
    }

    const GOOD: &str = "## What this changes\n\nAdds the article.\n\n## Sources opened and read\n\n- smith2020result, arXiv:2001.00001\n\n## Written by\n\nA model 1.0\n\n## Warnings that remain\n\n`no-picture`: there is no figure for this yet.\n";

    #[test]
    fn a_new_page_is_a_draft_and_lists_its_sources() {
        let fixture = Fixture::new("new");
        let added = || {
            vec![
                file("wiki/concepts/Article.md", Status::Added, None),
                file("wiki/papers/smith2020result.md", Status::Added, None),
            ]
        };
        // Without a description, the report says what the description has to list.
        let report = fixture.examine(added(), None);
        assert!(codes(&report).is_empty(), "{:?}", report.diagnostics);
        assert_eq!(report.sources, ["smith2020result: A result (arXiv:2001.00001)"]);
        assert_eq!(report.summary[1], "new pages: Article (concept), smith2020result (paper)");
        assert!(codes(&fixture.examine(added(), Some(GOOD))).is_empty());
        // The identifier of the paper is enough, in any case of letters.
        let by_id = GOOD.replace("smith2020result, arXiv:2001.00001", "ARXIV:2001.00001");
        assert!(codes(&fixture.examine(added(), Some(&by_id))).is_empty());
        // A source that the description does not list.
        let unlisted = GOOD.replace("- smith2020result, arXiv:2001.00001", "none");
        assert_eq!(codes(&fixture.examine(added(), Some(&unlisted))), ["source-not-listed"]);
        // A section that is missing, or holds only the comment of the template.
        let unsigned = GOOD.replace("A model 1.0", "<!-- A person's name, or the model. -->");
        assert_eq!(codes(&fixture.examine(added(), Some(&unsigned))), ["description-incomplete"]);
        assert_eq!(
            codes(&fixture.examine(added(), Some("Adds a page."))),
            [
                "description-incomplete",
                "description-incomplete",
                "description-incomplete",
                "warnings-not-explained"
            ]
        );
        // The article has no picture, which the linter warns about: the description says why.
        let unexplained = GOOD.replace("`no-picture`: there is no figure for this yet.", "None.");
        assert_eq!(codes(&fixture.examine(added(), Some(&unexplained))), ["warnings-not-explained"]);
        // A new page cannot say that it has been checked.
        fixture.article("source-checked", "checked-by: A model 1.0\n");
        assert_eq!(codes(&fixture.examine(added(), Some(GOOD))), ["new-page-not-draft"]);
    }

    #[test]
    fn a_new_condition_that_reads_like_another_is_pointed_out() {
        let condition = |name: &str, summary: &str, more: &str| {
            (
                format!("assumptions/{name}.md"),
                format!("---\ntype: assumption\naxis: data\nsummary: {summary}\n{more}review: draft\n---\n{summary}\n"),
            )
        };
        let fixture = Fixture::new("condition-alike");
        for (name, summary) in [
            (
                "Inputs uniform on the unit sphere",
                "The inputs are drawn uniformly from the unit sphere.",
            ),
            (
                "Isotropic Gaussian covariates",
                "The inputs are independent standard normal vectors.",
            ),
            ("Bounded inputs", "Every input has norm at most a constant."),
            (
                "Images of handwritten digits",
                "The examples are grey images of digits written by hand.",
            ),
            (
                "Sequences of tokens of a fixed length",
                "Every example is a sequence of as many tokens as every other.",
            ),
            ("Two classes with equal frequency", "Half of the examples belong to each class."),
        ] {
            let (path, text) = condition(name, summary, "");
            fixture.write(&path, &text);
        }
        let new = "Inputs uniform on the unit sphere in d dimensions";
        let summary = "The inputs are drawn uniformly from the unit sphere of the input space.";
        let added = || vec![file(&format!("wiki/assumptions/{new}.md"), Status::Added, None)];
        // The wiki has a condition with these words on the same part, and no order is recorded.
        let (path, text) = condition(new, summary, "");
        fixture.write(&path, &text);
        let report = fixture.examine(added(), None);
        assert_eq!(codes(&report), ["condition-alike"]);
        assert!(
            report.diagnostics[0].message.contains("[[Inputs uniform on the unit sphere]]"),
            "{:?}",
            report.diagnostics
        );
        // It is a warning of the change: the description explains it, or the note says which
        // of the two is the weaker.
        let unexplained = GOOD
            .replace("- smith2020result, arXiv:2001.00001", "none")
            .replace("`no-picture`: there is no figure for this yet.", "None.");
        assert_eq!(
            codes(&fixture.examine(added(), Some(&unexplained))),
            ["condition-alike", "warnings-not-explained"]
        );
        let explained = unexplained.replace("None.", "`condition-alike`: the other fixes the dimension.");
        assert_eq!(codes(&fixture.examine(added(), Some(&explained))), ["condition-alike"]);
        let (path, text) = condition(new, summary, "implies: [\"[[Inputs uniform on the unit sphere]]\"]\n");
        fixture.write(&path, &text);
        assert!(codes(&fixture.examine(added(), None)).is_empty());
        // A condition that reads like no other is not pointed out.
        let (path, text) = condition("Labels in a finite set", "Every label is one of finitely many values.", "");
        fixture.write(&path, &text);
        let other = vec![file("wiki/assumptions/Labels in a finite set.md", Status::Added, None)];
        assert!(codes(&fixture.examine(other, None)).is_empty());
    }

    #[test]
    fn a_new_result_says_where_it_holds() {
        const RESULT: &str = "---\ntype: result\nsummary: A result.\nrigor: proved\nprovenance: published\nsource: \"[[jones2021other]]\"\nlocator: \"Theorem 1\"\nreview: draft\n---\nThe bound holds.\n";
        let added = || vec![file("wiki/results/A bound.md", Status::Added, None)];
        // The paper is not on arXiv, so no quote is asked for. The result names no setting.
        let fixture = Fixture::new("setting-none");
        fixture.write(
            "papers/jones2021other.md",
            "---\ntype: paper\ntitle: \"Another result\"\nauthors: [Jo Jones]\nyear: 2021\nurl: \"https://example.org/paper\"\nsummary: A paper.\nreview: draft\n---\nText.\n",
        );
        fixture.write(
            "hubs/Models.md",
            "---\ntype: hub\nsummary: Model systems.\nlists: model\n---\n- [[A model]] — a model.\n",
        );
        fixture.write("results/A bound.md", RESULT);
        let report = fixture.examine(added(), None);
        assert_eq!(codes(&report), ["no-setting", "unrecorded-setting"], "{:?}", report.diagnostics);
        // The first is mended by naming a model system that a hub plans, in the result itself,
        fixture.write(
            "results/A bound.md",
            &RESULT.replace("review:", "models: [\"[[A model]]\"]\nreview:"),
        );
        let report = fixture.examine(added(), None);
        assert_eq!(codes(&report), ["unrecorded-setting"], "{:?}", report.diagnostics);
        // or in an assumption that it holds under.
        fixture.write(
            "assumptions/A setting.md",
            "---\ntype: assumption\naxis: data\nsummary: A setting.\nmodels: [\"[[A model]]\"]\nreview: draft\n---\nThe data is as the model says.\n",
        );
        fixture.write(
            "results/A bound.md",
            &RESULT.replace("review:", "assumes: [\"[[A setting]]\"]\nreview:"),
        );
        let report = fixture.examine(added(), None);
        assert_eq!(codes(&report), ["unrecorded-setting"], "{:?}", report.diagnostics);
        // The result also says how it stands to each part of the setup. The warning names the
        // parts that it leaves out, and the part that the assumption restricts is not one.
        let unrecorded = report.diagnostics.iter().find(|d| d.code == "unrecorded-setting").unwrap();
        assert!(
            unrecorded
                .message
                .contains("says nothing about: target, architecture, initialization, objective, algorithm, regime."),
            "{}",
            unrecorded.message
        );
        assert!(!unrecorded.message.contains("`unreported`"), "{}", unrecorded.message);
        // It is mended by a condition on each part, or by saying that the result does not
        // depend on the part.
        fixture.write(
            "results/A bound.md",
            &RESULT.replace(
                "review:",
                "assumes: [\"[[A setting]]\"]\nindependent-of: [target, architecture, initialization, objective, algorithm, regime]\nreview:",
            ),
        );
        let report = fixture.examine(added(), None);
        assert!(codes(&report).is_empty(), "{:?}", report.diagnostics);
        // An observation is run at the sizes it is run at, and says which parts its source
        // does not report.
        let observed = RESULT.replace("rigor: proved", "rigor: empirical");
        fixture.write(
            "results/A bound.md",
            &observed.replace("review:", "assumes: [\"[[A setting]]\"]\nreview:"),
        );
        let report = fixture.examine(added(), None);
        let unrecorded = report.diagnostics.iter().find(|d| d.code == "unrecorded-setting").unwrap();
        assert!(
            unrecorded
                .message
                .contains("says nothing about: target, architecture, initialization, objective, algorithm."),
            "{}",
            unrecorded.message
        );
        assert!(unrecorded.message.contains("`unreported`"), "{}", unrecorded.message);
        fixture.write(
            "results/A bound.md",
            &observed.replace(
                "review:",
                "assumes: [\"[[A setting]]\"]\nunreported: [target, architecture, initialization, objective, algorithm]\nreview:",
            ),
        );
        let report = fixture.examine(added(), None);
        assert!(codes(&report).is_empty(), "{:?}", report.diagnostics);
        // A definition claims nothing, and is asked for no setting.
        fixture.write(
            "definitions/A term.md",
            &RESULT
                .replace("type: result", "type: definition")
                .replace("rigor: proved\nprovenance: published\n", ""),
        );
        let report = fixture.examine(vec![file("wiki/definitions/A term.md", Status::Added, None)], None);
        assert!(codes(&report).is_empty(), "{:?}", report.diagnostics);
    }

    #[test]
    fn a_new_statement_keeps_the_words_of_its_source() {
        // A definition, which is asked for the words of its source and for nothing else.
        const STATEMENT: &str = "---\ntype: definition\nkind: quantity\nsummary: A term.\nsource: \"[[smith2020result]]\"\nlocator: \"Definition 1\"\nreview: draft\n---\nA sample is good if the bound holds for it.\n";
        let added = || vec![file("wiki/definitions/A term.md", Status::Added, None)];
        // The paper is on arXiv, where the tool can read it, and the statement quotes nothing.
        let fixture = Fixture::new("quote-none");
        fixture.write("definitions/A term.md", STATEMENT);
        let report = fixture.examine(added(), None);
        assert_eq!(codes(&report), ["no-quote"]);
        assert!(report.diagnostics[0].message.contains("`dlt source smith2020result`"));
        // Like a warning of the linter, it is mended or explained in the description.
        let silent = GOOD.replace("`no-picture`: there is no figure for this yet.", "None.");
        assert_eq!(
            codes(&fixture.examine(added(), Some(&silent))),
            ["no-quote", "warnings-not-explained"]
        );
        let explained = GOOD.replace(
            "`no-picture`: there is no figure for this yet.",
            "`no-quote`: the paper states it in Table 2.",
        );
        assert_eq!(codes(&fixture.examine(added(), Some(&explained))), ["no-quote"]);
        // With the words of the paper under it, nothing is asked.
        let fixture = Fixture::new("quote-kept");
        fixture.write(
            "definitions/A term.md",
            &format!(
                "{STATEMENT}\n```quote\nDefinition 1. We say that a sample is good if the bound holds for it with high probability.\n```\n"
            ),
        );
        assert!(codes(&fixture.examine(added(), None)).is_empty());
        // A statement that was there before is not asked for them by a change to it.
        let fixture = Fixture::new("quote-earlier");
        fixture.write("definitions/A term.md", STATEMENT);
        let changed = vec![file("wiki/definitions/A term.md", Status::Modified, Some(STATEMENT))];
        assert!(!codes(&fixture.examine(changed, None)).contains(&"no-quote"));
    }

    #[test]
    fn a_changed_page_is_compared_with_what_it_was() {
        let fixture = Fixture::new("changed");
        let before = "---\ntype: concept\nsummary: An article.\nreview: draft\n---\nText without a citation.\n";
        // The page cites a paper that it did not cite before.
        let report = fixture.examine(vec![file("wiki/concepts/Article.md", Status::Modified, Some(before))], None);
        assert_eq!(report.sources.len(), 1);
        // A page that already named the paper cites nothing new.
        let cited = "---\ntype: concept\nreview: draft\n---\nSee [[smith2020result]].\n";
        let report = fixture.examine(vec![file("wiki/concepts/Article.md", Status::Modified, Some(cited))], None);
        assert!(report.sources.is_empty());
        // Nor does a page that linked to the paper by its title.
        let by_title = "---\ntype: concept\nreview: draft\n---\nSee [[A result|the result]].\n";
        let report = fixture.examine(vec![file("wiki/concepts/Article.md", Status::Modified, Some(by_title))], None);
        assert!(report.sources.is_empty(), "{:?}", report.sources);
        // A page that takes the place of one that the change removes cites nothing new with what
        // that page cited: the name of the page that is gone is now a name of this one.
        fixture.article("draft", "aliases: [Old article]\n");
        let folded = "---\ntype: concept\nreview: draft\n---\nShown by [[smith2020result]].\n";
        let gone = || file("wiki/concepts/Old article.md", Status::Removed, Some(folded));
        let report = fixture.examine(vec![file("wiki/concepts/Article.md", Status::Modified, Some(before)), gone()], None);
        assert!(report.sources.is_empty(), "{:?}", report.sources);
        // Without that name, the page that is gone hands nothing on.
        fixture.article("draft", "");
        let report = fixture.examine(vec![file("wiki/concepts/Article.md", Status::Modified, Some(before)), gone()], None);
        assert_eq!(report.sources.len(), 1);
        // A page that somebody checked is reported with who checked it.
        fixture.article("source-checked", "checked-by: Another model 2.0\n");
        let report = fixture.examine(vec![file("wiki/concepts/Article.md", Status::Modified, Some(cited))], None);
        assert!(codes(&report).is_empty(), "{:?}", report.diagnostics);
        assert_eq!(
            report.summary[2],
            "checked: Article is now source-checked (was draft), checked by Another model 2.0"
        );
        // A page that was renamed keeps its old name.
        fixture.article("draft", "");
        let renamed = || {
            vec![file(
                "wiki/concepts/Article.md",
                Status::Renamed("wiki/concepts/Old name.md".to_string()),
                Some(cited),
            )]
        };
        assert_eq!(codes(&fixture.examine(renamed(), None)), ["renamed-without-alias"]);
        fixture.article("draft", "aliases: [Old name]\n");
        assert!(codes(&fixture.examine(renamed(), None)).is_empty());
        // A page that is removed, and a change to the rules, are pointed out.
        let report = fixture.examine(
            vec![
                file("wiki/concepts/Gone.md", Status::Removed, None),
                file("AGENTS.md", Status::Modified, None),
                file("wiki/meta/Style guide.md", Status::Modified, None),
                file("crates/dlt/src/main.rs", Status::Modified, None),
            ],
            None,
        );
        assert_eq!(codes(&report), ["page-removed", "rules-changed"]);
        assert_eq!(
            report.summary[1..],
            [
                "removed pages: wiki/concepts/Gone.md",
                "other files: 1",
                "rules and checks: AGENTS.md, wiki/meta/Style guide.md"
            ]
        );
    }

    /// A description of a small edit: nothing new is cited and no warning is explained.
    const SMALL: &str = "## What this changes\n\nCorrects a word.\n\n## Sources opened and read\n\nNone.\n\n## Written by\n\nA reader.\n\n## Warnings that remain\n\nNone.\n";

    #[test]
    fn a_small_edit_answers_for_what_it_adds() {
        let fixture = Fixture::new("small");
        let before = "---\ntype: concept\nsummary: An article.\nhome: \"[[Topic]]\"\nstatus: partial\nreview: draft\n---\nShwon by [[smith2020result]].\n";
        let edit = || vec![file("wiki/concepts/Article.md", Status::Modified, Some(before))];
        // The wiki before the edit is the wiki of today with the page as it was.
        let earlier = earlier(&fixture.config(), &edit()).unwrap();
        let had: Vec<&str> = earlier
            .iter()
            .filter(|d| d.path == "wiki/concepts/Article.md")
            .map(|d| d.code)
            .collect();
        assert_eq!(had, ["no-picture"]);
        // The page had its warning before: a corrected word explains nothing.
        let report = fixture.examine_after(edit(), Some(earlier.clone()), Some(SMALL));
        assert!(codes(&report).is_empty(), "{:?}", report.diagnostics);
        assert_eq!(report.summary[1..], ["changed pages: Article (concept)"]);
        // Without the findings of before, every warning on the page counts as the edit's.
        assert_eq!(codes(&fixture.examine(edit(), Some(SMALL))), ["warnings-not-explained"]);
        // A warning that the edit adds is the edit's to explain.
        let without: Vec<Diagnostic> = earlier.into_iter().filter(|d| d.code != "no-picture").collect();
        let report = fixture.examine_after(edit(), Some(without), Some(SMALL));
        assert_eq!(codes(&report), ["warnings-not-explained"]);
        assert!(
            report.summary[2].starts_with("warnings that this change adds"),
            "{:?}",
            report.summary
        );
    }

    #[test]
    fn a_note_is_checked_by_somebody_who_did_not_write_it() {
        let fixture = Fixture::new("checker");
        fixture.article("source-checked", "checked-by: Model Two 2.0\n");
        let before = "---\ntype: concept\nreview: draft\n---\nShown by [[smith2020result]].\n";
        let checked = |writers: &[&str]| {
            let mut file = file("wiki/concepts/Article.md", Status::Modified, Some(before));
            file.writers = writers.iter().map(|name| name.to_string()).collect();
            vec![file]
        };
        // Written by one model and checked by another. The description names what the note was
        // compared with, although the note cited that paper before.
        let report = fixture.examine(checked(&["Model One 1.0"]), None);
        assert!(codes(&report).is_empty(), "{:?}", report.diagnostics);
        assert_eq!(report.sources, ["smith2020result: A result (arXiv:2001.00001)"]);
        let unlisted = GOOD.replace("- smith2020result, arXiv:2001.00001", "none");
        assert_eq!(
            codes(&fixture.examine(checked(&["Model One 1.0"]), Some(&unlisted))),
            ["source-not-listed"]
        );
        // Checked by the model that wrote it, whatever the history adds to its name.
        let report = fixture.examine(checked(&["Model One 1.0", "model two 2.0 (a run) <two@example.org>"]), None);
        assert_eq!(codes(&report), ["checked-by-writer"]);
        assert!(report.diagnostics[0].message.contains("Model One 1.0, model two 2.0"));
        // A history that names nobody cannot object.
        assert!(codes(&fixture.examine(checked(&[]), None)).is_empty());
    }

    #[test]
    fn an_edit_to_a_checked_page_is_pointed_out() {
        let fixture = Fixture::new("checked");
        fixture.article("source-checked", "checked-by: Another model 2.0\n");
        let before = "---\ntype: concept\nreview: source-checked\nchecked-by: \"Another model 2.0\"\n---\nSee [[smith2020result]].\n";
        let edit = |before: &str| vec![file("wiki/concepts/Article.md", Status::Modified, Some(before))];
        assert_eq!(codes(&fixture.examine(edit(before), None)), ["checked-page-changed"]);
        // Whoever checks the page again puts their own name on it, and answers for it.
        let by_another = before.replace("Another model 2.0", "A third model 1.0");
        assert!(codes(&fixture.examine(edit(&by_another), None)).is_empty());
        // An edit that sets the page back to a draft says that the check is gone.
        fixture.article("draft", "");
        assert!(codes(&fixture.examine(edit(before), None)).is_empty());
    }

    #[test]
    fn the_description_is_read_by_its_sections() {
        let text = "Intro.\n\n## What this changes\n<!-- One topic. -->\nA page.\n\n## Written by\n\n### Sub\nx\n";
        let text = uncommented(text);
        assert_eq!(section(&text, "what this changes").as_deref(), Some("A page."));
        assert_eq!(section(&text, "Written by").as_deref(), Some(""));
        assert_eq!(section(&text, "Sources opened and read"), None);
        assert!(says_none("None.") && says_none(" n/a ") && !says_none("none of the above apply"));
        assert_eq!(
            property("---\ntype: concept\nreview: \"draft\"\n---\nreview: x\n", "review").as_deref(),
            Some("draft")
        );
        assert_eq!(property("no properties", "review"), None);
    }
}
