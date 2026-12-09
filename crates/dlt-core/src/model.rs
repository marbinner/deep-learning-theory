//! Shared vocabulary: note types, controlled values, the typed link properties, diagnostics.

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
    Definition,
    Assumption,
    Result,
    Conjecture,
    Path,
    Paper,
    Notation,
    Meta,
}

/// Articles that explain theory in prose.
pub const ARTICLES: [NoteType; 7] = [
    NoteType::Concept,
    NoteType::Phenomenon,
    NoteType::Framework,
    NoteType::Model,
    NoteType::Architecture,
    NoteType::Foundation,
    NoteType::OpenProblem,
];

/// The types of article as they are written in a note: "concept, phenomenon, ...".
pub fn article_keys() -> String {
    ARTICLES.iter().map(|kind| kind.key()).collect::<Vec<_>>().join(", ")
}

/// Notes that hold exactly one formal statement.
pub const STATEMENTS: [NoteType; 4] = [NoteType::Definition, NoteType::Assumption, NoteType::Result, NoteType::Conjecture];

impl NoteType {
    pub const ALL: [NoteType; 17] = [
        NoteType::Home,
        NoteType::Hub,
        NoteType::Concept,
        NoteType::Phenomenon,
        NoteType::Framework,
        NoteType::Model,
        NoteType::Architecture,
        NoteType::Foundation,
        NoteType::OpenProblem,
        NoteType::Definition,
        NoteType::Assumption,
        NoteType::Result,
        NoteType::Conjecture,
        NoteType::Path,
        NoteType::Paper,
        NoteType::Notation,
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
            NoteType::Definition => "definition",
            NoteType::Assumption => "assumption",
            NoteType::Result => "result",
            NoteType::Conjecture => "conjecture",
            NoteType::Path => "path",
            NoteType::Paper => "paper",
            NoteType::Notation => "notation",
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
            NoteType::Definition => "definitions",
            NoteType::Assumption => "assumptions",
            NoteType::Result => "results",
            NoteType::Conjecture => "conjectures",
            NoteType::Path => "paths",
            NoteType::Paper => "papers",
            NoteType::Notation => "notation",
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
            NoteType::Definition => "Definition",
            NoteType::Assumption => "Assumption",
            NoteType::Result => "Result",
            NoteType::Conjecture => "Conjecture",
            NoteType::Path => "Learning path",
            NoteType::Paper => "Paper",
            NoteType::Notation => "Notation",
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
            NoteType::Definition => "Definitions",
            NoteType::Assumption => "Assumptions",
            NoteType::Result => "Results",
            NoteType::Conjecture => "Conjectures",
            NoteType::Path => "Learning paths",
            NoteType::Paper => "Papers",
            NoteType::Notation => "Notation",
            NoteType::Meta => "Project pages",
        }
    }

    pub fn from_key(s: &str) -> Option<NoteType> {
        NoteType::ALL.into_iter().find(|t| t.key() == s)
    }

    /// The type as it reads in a sentence: "a phenomenon", "an open problem".
    pub fn with_article(self) -> String {
        let name = self.label().to_lowercase();
        let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
        format!("{article} {name}")
    }

    pub fn from_folder(s: &str) -> Option<NoteType> {
        NoteType::ALL.into_iter().find(|t| t.folder() == s)
    }

    /// Articles: notes that explain theory in prose, as opposed to statements, navigation,
    /// bibliography or project pages.
    pub fn is_knowledge(self) -> bool {
        ARTICLES.contains(&self)
    }

    /// Notes that hold exactly one definition, assumption, result or conjecture.
    pub fn is_statement(self) -> bool {
        STATEMENTS.contains(&self)
    }
}

/// A front matter property whose values are wikilinks to other notes. The table below is the
/// single definition of the typed graph: the schema check, the cross-note checks, the infobox
/// and `graph.json` are all driven by it.
pub struct LinkProp {
    pub key: &'static str,
    /// Heading shown on the note that declares the property.
    pub label: &'static str,
    /// Heading shown on the note it points to, if the reverse direction is worth showing.
    pub inverse: Option<&'static str>,
    /// Note types that may declare it.
    pub on: &'static [NoteType],
    /// Note types it may point to; empty means any.
    pub targets: &'static [NoteType],
    /// At most one value.
    pub single: bool,
}

const fn prop(
    key: &'static str,
    label: &'static str,
    inverse: Option<&'static str>,
    on: &'static [NoteType],
    targets: &'static [NoteType],
) -> LinkProp {
    LinkProp {
        key,
        label,
        inverse,
        on,
        targets,
        single: false,
    }
}

const ARTICLES_AND_STATEMENTS: [NoteType; 11] = [
    NoteType::Concept,
    NoteType::Phenomenon,
    NoteType::Framework,
    NoteType::Model,
    NoteType::Architecture,
    NoteType::Foundation,
    NoteType::OpenProblem,
    NoteType::Definition,
    NoteType::Assumption,
    NoteType::Result,
    NoteType::Conjecture,
];
const ARTICLES_AND_PATHS: [NoteType; 8] = [
    NoteType::Concept,
    NoteType::Phenomenon,
    NoteType::Framework,
    NoteType::Model,
    NoteType::Architecture,
    NoteType::Foundation,
    NoteType::OpenProblem,
    NoteType::Path,
];

pub const LINK_PROPS: [LinkProp; 15] = [
    prop("home", "Part of", None, &ARTICLES, &[NoteType::Hub]),
    prop("prerequisites", "Prerequisites", None, &ARTICLES_AND_PATHS, &[]),
    prop("about", "About", None, &STATEMENTS, &ARTICLES),
    LinkProp {
        key: "source",
        label: "Source",
        inverse: Some("Statements from this paper"),
        on: &STATEMENTS,
        targets: &[NoteType::Paper],
        single: true,
    },
    prop("assumes", "Assumes", Some("Assumed by"), &STATEMENTS, &[NoteType::Assumption]),
    prop(
        "uses",
        "Uses",
        Some("Used by"),
        &STATEMENTS,
        &[NoteType::Definition, NoteType::Result],
    ),
    prop(
        "proof-uses",
        "Proof uses",
        Some("Used in the proof of"),
        &[NoteType::Result],
        &[NoteType::Definition, NoteType::Result],
    ),
    prop("generalizes", "Generalizes", Some("Generalized by"), &STATEMENTS, &STATEMENTS),
    prop(
        "implies",
        "Implies",
        Some("Implied by"),
        &STATEMENTS,
        &[NoteType::Assumption, NoteType::Result, NoteType::Conjecture],
    ),
    prop(
        "supports",
        "Supports",
        Some("Supported by"),
        &[NoteType::Result, NoteType::Conjecture],
        &[NoteType::Result, NoteType::Conjecture],
    ),
    prop(
        "contradicts",
        "Contradicts",
        Some("Contradicted by"),
        &[NoteType::Result, NoteType::Conjecture],
        &[NoteType::Result, NoteType::Conjecture],
    ),
    prop(
        "explains",
        "Explains",
        Some("Explained by"),
        &ARTICLES_AND_STATEMENTS,
        &[NoteType::Phenomenon],
    ),
    prop("frameworks", "Frameworks", None, &ARTICLES_AND_STATEMENTS, &[NoteType::Framework]),
    prop("models", "Model systems", None, &ARTICLES_AND_STATEMENTS, &[NoteType::Model]),
    prop(
        "architectures",
        "Architectures",
        None,
        &ARTICLES_AND_STATEMENTS,
        &[NoteType::Architecture],
    ),
];

/// Position of a link property in [`LINK_PROPS`].
pub fn link_prop(key: &str) -> usize {
    LINK_PROPS
        .iter()
        .position(|p| p.key == key)
        .unwrap_or_else(|| panic!("`{key}` is not a link property"))
}

/// Properties whose links say that one statement rests on another. Together they must not
/// form a cycle.
pub const DEPENDENCY_PROPS: [&str; 3] = ["assumes", "uses", "proof-uses"];

/// How well the subject of a note is understood by the field.
pub const STATUS_VALUES: [(&str, &str); 4] = [
    ("established", "Well established"),
    ("partial", "Partially understood"),
    ("contested", "Contested"),
    ("open", "Open"),
];

/// Whether a conjecture has been settled.
pub const CONJECTURE_STATUS_VALUES: [(&str, &str); 3] = [("open", "Open"), ("proved", "Proved"), ("refuted", "Refuted")];

/// The name of a person or a model alone, in lower case: without an address in angle brackets,
/// a remark in round ones, or what follows a comma, such as how a model was run. Two names
/// are the same contributor if this is the same for both.
pub fn contributor(name: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for c in name.chars() {
        match c {
            '<' | '(' => depth += 1,
            '>' | ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => break,
            c if depth == 0 => out.extend(c.to_lowercase()),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// How far the note itself has been checked.
pub const REVIEW_VALUES: [(&str, &str); 5] = [
    ("stub", "Stub"),
    ("draft", "Draft, unverified"),
    ("source-checked", "Source-checked"),
    ("independently-checked", "Independently checked"),
    ("expert-reviewed", "Expert-reviewed"),
];

/// How a result is known.
pub const RIGOR_VALUES: [(&str, &str); 3] = [
    ("proved", "Proved"),
    ("heuristic", "Heuristic derivation"),
    ("empirical", "Empirical"),
];

/// What a proved result is called.
pub const RESULT_KIND_VALUES: [(&str, &str); 4] = [
    ("theorem", "Theorem"),
    ("proposition", "Proposition"),
    ("lemma", "Lemma"),
    ("corollary", "Corollary"),
];

/// Where a statement comes from.
pub const PROVENANCE_VALUES: [(&str, &str); 2] = [("published", "Published"), ("original", "Original, not peer reviewed")];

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
