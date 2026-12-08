//! The history of the vault, read from git: which notes each commit added, changed, renamed
//! or removed. The site shows it as the page "Recent changes", as the date under every page,
//! as a feed, and as the dates of the sitemap.
//!
//! A build without git, or outside a repository, has an empty history and says so.

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use dlt_core::config::Config;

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
    /// The notes it touched, by path from the root of the repository, in the order of git.
    pub files: Vec<(String, Change)>,
}

#[derive(Clone, Debug, Default)]
pub struct History {
    /// The commits that touched a note, newest first.
    pub commits: Vec<Commit>,
    /// For each note that exists: the newest commit that touched it.
    last: HashMap<String, usize>,
    /// False when the repository holds only its newest commits, as a shallow clone does.
    pub complete: bool,
}

/// Separates the commits, and the fields of one commit, in what git is asked to print.
const RECORD: char = '\u{1e}';
const FIELD: char = '\u{1f}';

impl History {
    /// The history of the vault of this configuration. Empty when git cannot say.
    pub fn read(cfg: &Config) -> History {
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
        let format = format!("--format={RECORD}%H{FIELD}%ct{FIELD}%an{FIELD}%s");
        let Some(log) = git(&["log", "--name-status", "-M", &format, "--", &cfg.vault]) else {
            return History::default();
        };
        let mut history = History::parse(&log);
        history.complete = git(&["rev-parse", "--is-shallow-repository"]).is_some_and(|answer| answer.trim() == "false");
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
                    files,
                });
            }
        }
        // Newest first, whatever the order of the log: a merge can bring in older commits.
        commits.sort_by_key(|commit| std::cmp::Reverse(commit.time));
        let mut last = HashMap::new();
        for (n, commit) in commits.iter().enumerate() {
            for (path, change) in &commit.files {
                if *change != Change::Removed {
                    last.entry(path.clone()).or_insert(n);
                }
            }
        }
        History {
            commits,
            last,
            complete: true,
        }
    }

    /// The newest commit that touched the note at this path.
    pub fn last_change(&self, path: &str) -> Option<&Commit> {
        self.last.get(path).map(|&n| &self.commits[n])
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
        assert_eq!(history.last_change("wiki/concepts/Old.md").unwrap().subject, "Start");
        assert!(
            history.last_change("wiki/concepts/Gone.md").is_none(),
            "a removed note has no last change"
        );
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
