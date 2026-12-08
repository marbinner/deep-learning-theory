//! Shared vocabulary: note types, controlled values, diagnostics.

use std::fmt;

/// The kind of a note. Each kind lives in its own folder of the vault.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum NoteType {
    Home,
    Hub,
    Concept,
    Phenomenon,
    Framework,
    Model,
    Architecture,
    Foundation,
    OpenProblem,
    Path,
    Paper,
    Meta,
}

impl NoteType {
    pub const ALL: [NoteType; 12] = [
        NoteType::Home,
        NoteType::Hub,
        NoteType::Concept,
        NoteType::Phenomenon,
        NoteType::Framework,
        NoteType::Model,
        NoteType::Architecture,
        NoteType::Foundation,
        NoteType::OpenProblem,
        NoteType::Path,
        NoteType::Paper,
        NoteType::Meta,
    ];

    /// Value of the `type` property in front matter.
    pub fn key(self) -> &'static str {
        match self {
            NoteType::Home => "home",
            NoteType::Hub => "hub",
            NoteType::Concept => "concept",
            NoteType::Phenomenon => "phenomenon",
            NoteType::Framework => "framework",
            NoteType::Model => "model",
            NoteType::Architecture => "architecture",
            NoteType::Foundation => "foundation",
            NoteType::OpenProblem => "open-problem",
            NoteType::Path => "path",
            NoteType::Paper => "paper",
            NoteType::Meta => "meta",
        }
    }

    /// Folder inside the vault; empty for the home note, which sits at the root.
    pub fn folder(self) -> &'static str {
        match self {
            NoteType::Home => "",
            NoteType::Hub => "hubs",
            NoteType::Concept => "concepts",
            NoteType::Phenomenon => "phenomena",
            NoteType::Framework => "frameworks",
            NoteType::Model => "models",
            NoteType::Architecture => "architectures",
            NoteType::Foundation => "foundations",
            NoteType::OpenProblem => "open-problems",
            NoteType::Path => "paths",
            NoteType::Paper => "papers",
            NoteType::Meta => "meta",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            NoteType::Home => "Home",
            NoteType::Hub => "Hub",
            NoteType::Concept => "Concept",
            NoteType::Phenomenon => "Phenomenon",
            NoteType::Framework => "Framework",
            NoteType::Model => "Model system",
            NoteType::Architecture => "Architecture",
            NoteType::Foundation => "Foundation",
            NoteType::OpenProblem => "Open problem",
            NoteType::Path => "Learning path",
            NoteType::Paper => "Paper",
            NoteType::Meta => "Project page",
        }
    }

    pub fn plural(self) -> &'static str {
        match self {
            NoteType::Home => "Home",
            NoteType::Hub => "Hubs",
            NoteType::Concept => "Concepts",
            NoteType::Phenomenon => "Phenomena",
            NoteType::Framework => "Frameworks",
            NoteType::Model => "Model systems",
            NoteType::Architecture => "Architectures",
            NoteType::Foundation => "Foundations",
            NoteType::OpenProblem => "Open problems",
            NoteType::Path => "Learning paths",
            NoteType::Paper => "Papers",
            NoteType::Meta => "Project pages",
        }
    }

    pub fn from_key(s: &str) -> Option<NoteType> {
        NoteType::ALL.into_iter().find(|t| t.key() == s)
    }

    pub fn from_folder(s: &str) -> Option<NoteType> {
        NoteType::ALL.into_iter().find(|t| t.folder() == s)
    }

    /// Notes that state theory, as opposed to navigation, bibliography or project pages.
    pub fn is_knowledge(self) -> bool {
        matches!(
            self,
            NoteType::Concept
                | NoteType::Phenomenon
                | NoteType::Framework
                | NoteType::Model
                | NoteType::Architecture
                | NoteType::Foundation
                | NoteType::OpenProblem
        )
    }
}

/// How well the subject of a note is understood by the field.
pub const STATUS_VALUES: [(&str, &str); 4] = [
    ("established", "Well established"),
    ("partial", "Partially understood"),
    ("contested", "Contested"),
    ("open", "Open"),
];

/// How far the note itself has been checked.
pub const REVIEW_VALUES: [(&str, &str); 4] = [
    ("stub", "Stub"),
    ("draft", "Draft, unverified"),
    ("source-checked", "Source-checked"),
    ("expert-reviewed", "Expert-reviewed"),
];

pub fn value_label(values: &[(&'static str, &'static str)], key: &str) -> Option<&'static str> {
    values.iter().find(|(k, _)| *k == key).map(|(_, label)| *label)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: &'static str,
    /// Path as the contributor sees it, relative to the repository root.
    pub path: String,
    pub line: Option<usize>,
    pub message: String,
}

impl Diagnostic {
    pub fn error(code: &'static str, path: &str, line: Option<usize>, message: String) -> Self {
        Diagnostic {
            severity: Severity::Error,
            code,
            path: path.to_string(),
            line,
            message,
        }
    }

    pub fn warning(code: &'static str, path: &str, line: Option<usize>, message: String) -> Self {
        Diagnostic {
            severity: Severity::Warning,
            code,
            path: path.to_string(),
            line,
            message,
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sev = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        match self.line {
            Some(line) => write!(f, "{}:{}: {}[{}]: {}", self.path, line, sev, self.code, self.message),
            None => write!(f, "{}: {}[{}]: {}", self.path, sev, self.code, self.message),
        }
    }
}
