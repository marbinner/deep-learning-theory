//! `dlt change`: what a change does to the wiki, compared with the branch it is meant for, and
//! whether it keeps the rules that only such a comparison can check. A new page is a draft. A
//! page that is renamed keeps its old name. And the description of the pull request says which
//! sources were opened, who wrote the text and why a warning remains.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

use dlt_core::analyze::Analysis;
use dlt_core::config::Config;
use dlt_core::model::{Diagnostic, NoteType, Severity};
use dlt_core::vault::Vault;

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
}

/// A change: the files that differ from the branch the change is meant for.
#[derive(Clone, Debug, Default)]
pub struct Change {
    /// What the files were compared with, in words.
    pub against: String,
    pub files: Vec<File>,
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
            },
            Some('D') => File {
                path: path.to_string(),
                status: Status::Removed,
                before: None,
            },
            Some('R') => {
                // A rename is listed as the old path and then the new one.
                let Some(to) = parts.next() else { break };
                File {
                    path: to.to_string(),
                    status: Status::Renamed(path.to_string()),
                    before: before(path),
                }
            }
            _ => File {
                path: path.to_string(),
                status: Status::Modified,
                before: before(path),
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
        });
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Change {
        against: format!("{base} ({})", &start[..start.len().min(8)]),
        files,
    })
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
                // A paper that the page did not name before is cited for the first time.
                cited.extend(cites_of(i).into_iter().filter(|&paper| !before.contains(&vault.notes[paper].name)));
                let was = property(before, "review");
                if rank(note.review.as_deref()) > rank(was.as_deref()).max(1) {
                    summary.push(format!(
                        "checked: {} is now {} (was {}), checked by {}",
                        note.name,
                        note.review.as_deref().unwrap_or_default(),
                        was.as_deref().unwrap_or("unset"),
                        note.checked_by.as_deref().unwrap_or("nobody named")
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
    let summary = head;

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

    // The warnings of the linter on the pages of this change, which the description explains.
    let touched: BTreeSet<&str> = added
        .iter()
        .chain(&changed)
        .map(|&i| vault.notes[i].display_path.as_str())
        .collect();
    let warnings: Vec<&Diagnostic> = an
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warning && touched.contains(d.path.as_str()))
        .collect();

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
                                "the change cites {line}, and \"## {SOURCES}\" does not list it. List every paper you cite, by its citation key or identifier, and only if you opened and read it"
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
                    "`dlt check` gives {} on the pages of this change ({}), and the description has nothing under \"## {WARNINGS}\": fix each warning, or say there why it does not apply",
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

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use dlt_core::analyze::analyze;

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
            let cfg = Config {
                title: "Test".to_string(),
                tagline: String::new(),
                base_url: String::new(),
                repo_url: String::new(),
                branch: "main".to_string(),
                vault: "wiki".to_string(),
                nav: Vec::new(),
                root: self.dir.clone(),
                file: "site.yaml".to_string(),
            };
            let vault = Vault::load(&self.dir.join("wiki"), "wiki").unwrap();
            let an = analyze(&cfg, &vault);
            let change = Change {
                against: "main".to_string(),
                files,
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
