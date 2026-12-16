//! The history of the vault, read from git: which notes each commit added, changed, renamed
//! or removed. The site shows it as the page "Recent changes", as the date under every page,
//! as a feed, and as the dates of the sitemap.
//!
//! A build without git, or outside a repository, has an empty history and says so.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Command;

use dlt_core::config::Config;
use dlt_core::model::contributor;

/// What a commit did to one file of the vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Added,
    Edited,
    Removed,
    /// Moved here from the path given.
    Renamed(String),
}

#[derive(Clone, Debug)]
pub struct Commit {
    pub id: String,
    /// When it entered the history, in seconds since 1970 (UTC).
    pub time: i64,
    pub author: String,
    pub subject: String,
    /// Whom its message names as authors besides the one who made it: its `Co-authored-by`
    /// lines, without their addresses.
    pub with: Vec<String>,
    /// The notes it touched, by path from the root of the repository, in the order of git.
    pub files: Vec<(String, Change)>,
}

impl Commit {
    /// Who wrote what the commit changes. A commit made for a language model is made under the
    /// account of whoever runs the model and names the model as its co-author: so the writers
    /// are the co-authors, and where there are none, the author.
    pub fn writers(&self) -> Vec<&str> {
        if self.with.is_empty() {
            vec![self.author.as_str()]
        } else {
            self.with.iter().map(String::as_str).collect()
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct History {
    /// The commits that touched a note, newest first.
    pub commits: Vec<Commit>,
    /// For each note that exists: the newest commit that touched it.
    last: HashMap<String, usize>,
    /// For each note: the oldest commit that touched it under its present path.
    first: HashMap<String, usize>,
    /// False when the repository holds only its newest commits, as a shallow clone does.
    pub complete: bool,
    /// The commit that the vault was read at, with its time: what is checked out, or the
    /// commit that was asked for. It names the version of the whole wiki.
    pub head: Option<(String, i64)>,
    /// The commits in which somebody put their name on a note as its checker, each with the
    /// path of the note. Such a commit checks the note and does not write it.
    checks: HashSet<(String, String)>,
}

/// Separates the commits, and the fields of one commit, in what git is asked to print.
const RECORD: char = '\u{1e}';
const FIELD: char = '\u{1f}';
/// What git is asked to print of a commit, after [`RECORD`]: its name, its time, its author, its
/// subject, and the co-authors that its message names, with commas between them.
pub const FORMAT: &str = "%H\u{1f}%ct\u{1f}%an\u{1f}%s\u{1f}%(trailers:key=Co-authored-by,valueonly,separator=%x2C)";

/// The most processes of git that search the history at once.
const MOST_SEARCHES: usize = 8;

/// The history that ends at `tip`, cut into at most `parts` stretches that together hold every
/// commit once: each stretch as the arguments that name it to `git log`. `line` is the line of
/// first parents from the tip back, the newest first. Each of them has the ones after it among
/// its ancestors, so "what the one reaches and the other does not" cuts the history cleanly,
/// with the commits of a merged branch in the stretch of the commit that merged it.
fn stretches(line: &[&str], tip: &str, parts: usize) -> Vec<Vec<String>> {
    if line.is_empty() {
        return vec![vec![tip.to_string()]];
    }
    let mut cuts: Vec<&str> = (1..parts.max(1)).map(|part| line[part * line.len() / parts]).collect();
    cuts.dedup();
    cuts.retain(|cut| line.first() != Some(cut));
    let mut found = Vec::new();
    let mut newer = tip.to_string();
    for cut in cuts {
        found.push(vec![newer, format!("^{cut}")]);
        newer = cut.to_string();
    }
    found.push(vec![newer]);
    found
}

impl History {
    /// The history of the vault of this configuration. Empty when git cannot say.
    pub fn read(cfg: &Config) -> History {
        History::read_at(cfg, None)
    }

    /// The history of the vault up to a commit, or up to what is checked out.
    pub fn read_at(cfg: &Config, commit: Option<&str>) -> History {
        let root = if cfg.root.as_os_str().is_empty() {
            Path::new(".")
        } else {
            cfg.root.as_path()
        };
        let git = |arguments: &[&str]| -> Option<String> {
            let output = Command::new("git")
                .args(["-c", "core.quotepath=false"])
                .args(arguments)
                .current_dir(root)
                .output()
                .ok()?;
            output
                .status
                .success()
                .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
        };
        let format = format!("--format={RECORD}{FORMAT}");
        let mut arguments = vec!["log", "--name-status", "-M", format.as_str()];
        arguments.extend(commit);
        arguments.extend(["--", cfg.vault.as_str()]);
        // The commits that changed who checked a note, with those lines of their patches. For
        // these git compares every version of every note with the one before, which takes
        // longer than all else that is read of the history. So the history is cut into
        // stretches, and git searches each in a process of its own while the log is read.
        let tip = commit.unwrap_or("HEAD");
        let parts = std::thread::available_parallelism().map_or(1, usize::from).min(MOST_SEARCHES);
        let line = git(&["rev-list", "--first-parent", tip]).unwrap_or_default();
        let stretches = stretches(&line.lines().collect::<Vec<_>>(), tip, parts);
        let (log, patches) = std::thread::scope(|scope| {
            let searches: Vec<_> = stretches
                .iter()
                .map(|stretch| {
                    let git = &git;
                    let vault = cfg.vault.as_str();
                    scope.spawn(move || {
                        let mut arguments = vec!["log", "-G^checked-by:", "-p", "-U0", "--format=\u{1e}%H"];
                        arguments.extend(stretch.iter().map(String::as_str));
                        arguments.extend(["--", vault]);
                        git(&arguments)
                    })
                })
                .collect();
            let log = git(&arguments);
            let patches: Vec<Option<String>> = searches.into_iter().map(|search| search.join().ok().flatten()).collect();
            (log, patches)
        });
        let Some(log) = log else {
            return History::default();
        };
        let mut history = History::parse(&log);
        for patches in patches.iter().flatten() {
            history.read_checks(patches);
        }
        history.complete = git(&["rev-parse", "--is-shallow-repository"]).is_some_and(|answer| answer.trim() == "false");
        history.head = git(&["log", "-1", "--format=%H\u{1f}%ct", commit.unwrap_or("HEAD")]).and_then(|line| {
            let (id, time) = line.trim().split_once(FIELD)?;
            Some((id.to_string(), time.parse().ok()?))
        });
        history
    }

    /// Reads what `git log --name-status` prints with the format of [`History::read`].
    pub fn parse(log: &str) -> History {
        let mut commits = Vec::new();
        for record in log.split(RECORD).filter(|record| !record.trim().is_empty()) {
            let (head, rest) = record.split_once('\n').unwrap_or((record, ""));
            let mut fields = head.split(FIELD);
            let (Some(id), Some(time), Some(author), Some(subject)) = (fields.next(), fields.next(), fields.next(), fields.next()) else {
                continue;
            };
            let with = fields
                .next()
                .unwrap_or_default()
                .split(',')
                .map(|name| name.split('<').next().unwrap_or_default().trim().to_string())
                .filter(|name| !name.is_empty())
                .collect();
            let mut files = Vec::new();
            for line in rest.lines() {
                let mut parts = line.split('\t');
                let (Some(status), Some(first)) = (parts.next(), parts.next()) else {
                    continue;
                };
                let (path, change) = match (status.chars().next(), parts.next()) {
                    (Some('R'), Some(to)) => (to, Change::Renamed(first.to_string())),
                    (Some('A' | 'C'), to) => (to.unwrap_or(first), Change::Added),
                    (Some('D'), _) => (first, Change::Removed),
                    _ => (first, Change::Edited),
                };
                // A template is a file of the vault and not a page of the wiki.
                if path.ends_with(".md") && !path.contains("/meta/templates/") {
                    files.push((path.to_string(), change));
                }
            }
            if !files.is_empty() {
                commits.push(Commit {
                    id: id.to_string(),
                    time: time.trim().parse().unwrap_or(0),
                    author: author.to_string(),
                    subject: subject.to_string(),
                    with,
                    files,
                });
            }
        }
        // Newest first, whatever the order of the log: a merge can bring in older commits.
        commits.sort_by_key(|commit| std::cmp::Reverse(commit.time));
        let mut last = HashMap::new();
        let mut first = HashMap::new();
        for (n, commit) in commits.iter().enumerate() {
            for (path, change) in &commit.files {
                if *change != Change::Removed {
                    last.entry(path.clone()).or_insert(n);
                    first.insert(path.clone(), n);
                }
            }
        }
        History {
            commits,
            last,
            first,
            complete: true,
            head: None,
            checks: HashSet::new(),
        }
    }

    /// Reads which commits put a checker's name on which note, from what `git log -p` prints
    /// after the name of each commit.
    pub fn read_checks(&mut self, patches: &str) {
        for record in patches.split(RECORD).filter(|record| !record.trim().is_empty()) {
            let mut lines = record.lines();
            let id = lines.next().unwrap_or_default().trim();
            let mut path = "";
            for line in lines {
                if let Some(to) = line.strip_prefix("+++ b/") {
                    path = to.trim_end();
                } else if line.starts_with("+checked-by:") && !path.is_empty() {
                    self.checks.insert((id.to_string(), path.to_string()));
                }
            }
        }
    }

    /// The newest commit that touched the note at this path.
    pub fn last_change(&self, path: &str) -> Option<&Commit> {
        self.last.get(path).map(|&n| &self.commits[n])
    }

    /// The newest of the commits that last touched the notes at these paths: the version of a
    /// page that shows them all. Nothing if the history does not know one of the notes, as in
    /// a checkout with a note that no commit holds yet.
    pub fn newest_change<'a>(&self, paths: impl IntoIterator<Item = &'a str>) -> Option<&Commit> {
        // The commits are in the order of the log, the newest first.
        let last: Option<Vec<usize>> = paths.into_iter().map(|path| self.last.get(path).copied()).collect();
        last?.into_iter().min().map(|n| &self.commits[n])
    }

    /// The oldest commit that touched the note at this path, under that path: when the page was
    /// published, as search engines are told it.
    pub fn first_change(&self, path: &str) -> Option<&Commit> {
        self.first.get(path).map(|&n| &self.commits[n])
    }

    /// Who has written the note at this path, the first writer first: the writers of every
    /// commit that touched it, under whatever name the note had then. Each is named once. A
    /// commit that put a checker's name on the note is a check of it, and what it corrected
    /// on the way does not make the checker a writer.
    pub fn writers(&self, path: &str) -> Vec<String> {
        let mut names = vec![path.to_string()];
        let mut found: Vec<Vec<&str>> = Vec::new();
        for commit in &self.commits {
            let mut touched = false;
            for (file, change) in &commit.files {
                if names.contains(file) {
                    touched = true;
                    if let Change::Renamed(from) = change {
                        names.push(from.clone());
                    }
                }
            }
            let check = names.iter().any(|name| self.checks.contains(&(commit.id.clone(), name.clone())));
            if touched && !check {
                found.push(commit.writers());
            }
        }
        let mut writers: Vec<String> = Vec::new();
        for name in found.into_iter().rev().flatten() {
            if !writers.iter().any(|known| contributor(known) == contributor(name)) {
                writers.push(name.to_string());
            }
        }
        writers
    }

    pub fn is_empty(&self) -> bool {
        self.commits.is_empty()
    }
}

/// A moment as a date and a time of day, in UTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub year: i64,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

impl Moment {
    /// The moment that is `time` seconds after the start of 1970.
    pub fn of(time: i64) -> Moment {
        let days = time.div_euclid(86_400);
        let rest = time.rem_euclid(86_400) as u32;
        // The date of a day number, by the algorithm of Howard Hinnant ("civil from days").
        let shifted = days + 719_468;
        let era = shifted.div_euclid(146_097);
        let day_of_era = shifted.rem_euclid(146_097);
        let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_from_march = (5 * day_of_year + 2) / 153;
        let day = (day_of_year - (153 * month_from_march + 2) / 5 + 1) as u32;
        let month = (if month_from_march < 10 {
            month_from_march + 3
        } else {
            month_from_march - 9
        }) as u32;
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Moment {
            year,
            month,
            day,
            hour: rest / 3_600,
            minute: rest % 3_600 / 60,
            second: rest % 60,
        }
    }

    /// "8 December 2026".
    pub fn date(&self) -> String {
        format!("{} {} {}", self.day, MONTHS[self.month as usize - 1], self.year)
    }

    /// "15:21".
    pub fn clock(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// "2026-12-08", as a sitemap and a `time` element want it.
    pub fn iso_date(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// "2026-12-08T15:21:04Z".
    pub fn iso(&self) -> String {
        format!("{}T{:02}:{:02}:{:02}Z", self.iso_date(), self.hour, self.minute, self.second)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_history_is_cut_into_stretches_that_hold_every_commit_once() {
        let line = ["f", "e", "d", "c", "b", "a"];
        // Three stretches: what f reaches and d does not, what d reaches and b does not, and
        // what b reaches.
        assert_eq!(
            super::stretches(&line, "HEAD", 3),
            vec![
                vec!["HEAD".to_string(), "^d".to_string()],
                vec!["d".to_string(), "^b".to_string()],
                vec!["b".to_string()]
            ]
        );
        // One stretch is the whole history, and so is the history of a checkout without one.
        assert_eq!(super::stretches(&line, "HEAD", 1), vec![vec!["HEAD".to_string()]]);
        assert_eq!(super::stretches(&[], "HEAD", 4), vec![vec!["HEAD".to_string()]]);
        // More stretches than commits: no stretch is empty, and none begins where it ends.
        let short = super::stretches(&["b", "a"], "HEAD", 8);
        assert_eq!(short, vec![vec!["HEAD".to_string(), "^a".to_string()], vec!["a".to_string()]]);
    }

    #[test]
    fn a_log_is_read_into_commits_and_the_last_change_of_each_note() {
        let log = "\u{1e}bbb\u{1f}200\u{1f}Ada\u{1f}Rename a page\n\nR096\twiki/concepts/Old.md\twiki/concepts/New.md\nM\twiki/Home.md\nA\twiki/assets/picture.svg\nM\twiki/meta/templates/concept.md\n\
                   \u{1e}aaa\u{1f}100\u{1f}Bo\u{1f}Start\n\nA\twiki/concepts/Old.md\nA\twiki/Home.md\nD\twiki/concepts/Gone.md\n\
                   \u{1e}ccc\u{1f}150\u{1f}Bo\u{1f}Only a picture\n\nM\twiki/assets/picture.svg\n";
        let history = History::parse(log);
        assert_eq!(history.commits.len(), 2, "a commit that touched no note is left out");
        assert_eq!(history.commits[0].id, "bbb", "newest first");
        assert_eq!(
            history.commits[0].files,
            vec![
                (
                    "wiki/concepts/New.md".to_string(),
                    Change::Renamed("wiki/concepts/Old.md".to_string())
                ),
                ("wiki/Home.md".to_string(), Change::Edited),
            ]
        );
        assert_eq!(history.last_change("wiki/Home.md").unwrap().author, "Ada");
        // A page that shows two notes is as new as the newer of the two, and a page that shows a
        // note that the history does not know has no version in it.
        assert_eq!(history.newest_change(["wiki/Home.md", "wiki/concepts/New.md"]).unwrap().id, "bbb");
        assert!(history.newest_change(["wiki/Home.md", "wiki/concepts/Unwritten.md"]).is_none());
        assert!(history.newest_change([]).is_none());
        assert_eq!(history.last_change("wiki/concepts/Old.md").unwrap().subject, "Start");
        assert!(
            history.last_change("wiki/concepts/Gone.md").is_none(),
            "a removed note has no last change"
        );
    }

    #[test]
    fn the_writers_of_a_note_are_those_whom_its_commits_name() {
        // Newest first: an edit by a person, a rename made for a model, the page as a model
        // wrote it under the account of whoever ran it, and a commit to another page.
        let log = "\u{1e}ddd\u{1f}400\u{1f}Ada\u{1f}Mend a sentence\u{1f}\n\nM\twiki/concepts/New.md\n\
                   \u{1e}ccc\u{1f}300\u{1f}Bo\u{1f}Rename\u{1f}Model One 1.0 <one@example.org>\n\nR100\twiki/concepts/Old.md\twiki/concepts/New.md\n\
                   \u{1e}bbb\u{1f}200\u{1f}Bo\u{1f}Other\u{1f}Model Two 2.0 <two@example.org>,Cy <cy@example.org>\n\nA\twiki/concepts/Other.md\n\
                   \u{1e}aaa\u{1f}100\u{1f}Bo\u{1f}Write\u{1f}model one 1.0 (a run) <one@example.org>\n\nA\twiki/concepts/Old.md\n";
        let history = History::parse(log);
        assert_eq!(history.commits[1].with, ["Model One 1.0"]);
        assert_eq!(history.commits[1].writers(), ["Model One 1.0"]);
        assert_eq!(history.commits[0].writers(), ["Ada"]);
        assert_eq!(history.writers("wiki/concepts/New.md"), ["model one 1.0 (a run)", "Ada"]);
        assert_eq!(history.writers("wiki/concepts/Other.md"), ["Model Two 2.0", "Cy"]);
        assert!(history.writers("wiki/concepts/Unknown.md").is_empty());

        // Ada's commit put her name on the page as its checker: she checked it and did not
        // write it. A commit that takes a checker's name off is an edit like any other.
        let mut history = History::parse(log);
        history.read_checks(
            "\u{1e}ddd\n\ndiff --git a/wiki/concepts/New.md b/wiki/concepts/New.md\n--- a/wiki/concepts/New.md\n+++ b/wiki/concepts/New.md\n@@ -4 +4,2 @@\n-review: draft\n+review: source-checked\n+checked-by: Ada\n\
             \u{1e}bbb\n\ndiff --git a/wiki/concepts/Other.md b/wiki/concepts/Other.md\n--- a/wiki/concepts/Other.md\n+++ b/wiki/concepts/Other.md\n@@ -5 +4,0 @@\n-checked-by: Dee\n",
        );
        assert_eq!(history.writers("wiki/concepts/New.md"), ["model one 1.0 (a run)"]);
        assert_eq!(history.writers("wiki/concepts/Other.md"), ["Model Two 2.0", "Cy"]);
    }

    #[test]
    fn a_moment_is_the_date_and_the_time_of_a_number_of_seconds() {
        assert_eq!(Moment::of(0).iso(), "1970-01-01T00:00:00Z");
        assert_eq!(Moment::of(951_782_400).iso_date(), "2000-02-29");
        assert_eq!(Moment::of(1_796_743_264).iso(), "2026-12-08T15:21:04Z");
        assert_eq!(Moment::of(1_796_743_264).date(), "8 December 2026");
        assert_eq!(Moment::of(1_796_743_264).clock(), "15:21");
        assert_eq!(Moment::of(-1).iso(), "1969-12-31T23:59:59Z");
    }
}
