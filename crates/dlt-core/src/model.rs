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

    /// What a note of this type is, in a line.
    pub fn about(self) -> &'static str {
        match self {
            NoteType::Home => "The front page of the wiki",
            NoteType::Hub => "A curated list of articles on one question or facet; it plans pages and says what type they have",
            NoteType::Concept => "Article on an idea or mechanism",
            NoteType::Phenomenon => "Article on an empirical regularity, stated independently of its explanation",
            NoteType::Framework => "Article on a mathematical toolkit",
            NoteType::Model => "Article on a solvable model system",
            NoteType::Architecture => "Article on a family of networks",
            NoteType::Foundation => "Article on background mathematics or basic machine learning",
            NoteType::OpenProblem => "Article on a question the field has not answered",
            NoteType::Definition => "Statement: one definition",
            NoteType::Assumption => "Statement: one condition on a setup, or a named set of conditions",
            NoteType::Result => "Statement: one theorem, heuristic result or empirical finding",
            NoteType::Conjecture => "Statement: one conjecture or hypothesis",
            NoteType::Path => "A guided route through several notes",
            NoteType::Paper => "One publication: its bibliographic data and what it shows",
            NoteType::Notation => "A list of symbols that mean the same thing on every page",
            NoteType::Meta => "A page about the wiki itself",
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

/// A part of the setup that a statement is about. A condition restricts one of them, and the
/// conditions of a theorem and of an observation are compared part by part.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Axis {
    Data,
    Target,
    Architecture,
    Initialization,
    Objective,
    Algorithm,
    Regime,
    Trajectory,
}

impl Axis {
    pub const ALL: [Axis; 8] = [
        Axis::Data,
        Axis::Target,
        Axis::Architecture,
        Axis::Initialization,
        Axis::Objective,
        Axis::Algorithm,
        Axis::Regime,
        Axis::Trajectory,
    ];

    /// The parts of which a setup consists. `trajectory` is not one of them: it holds what a
    /// statement assumes about the run, which no choice of the setup guarantees.
    pub const SETUP: [Axis; 7] = [
        Axis::Data,
        Axis::Target,
        Axis::Architecture,
        Axis::Initialization,
        Axis::Objective,
        Axis::Algorithm,
        Axis::Regime,
    ];

    /// The value as it is written in the `axis` property.
    pub fn key(self) -> &'static str {
        match self {
            Axis::Data => "data",
            Axis::Target => "target",
            Axis::Architecture => "architecture",
            Axis::Initialization => "initialization",
            Axis::Objective => "objective",
            Axis::Algorithm => "algorithm",
            Axis::Regime => "regime",
            Axis::Trajectory => "trajectory",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Axis::Data => "Data",
            Axis::Target => "Target",
            Axis::Architecture => "Architecture",
            Axis::Initialization => "Initialization",
            Axis::Objective => "Objective",
            Axis::Algorithm => "Algorithm",
            Axis::Regime => "Regime",
            Axis::Trajectory => "Trajectory",
        }
    }

    /// What a condition on this axis fixes.
    pub fn fixes(self) -> &'static str {
        match self {
            Axis::Data => "the distribution of the inputs, or the dataset",
            Axis::Target => "how the labels arise: the target function, the noise, the task",
            Axis::Architecture => "the function class: the network, its activation, its widths and depth",
            Axis::Initialization => "the initialization and the parameterization",
            Axis::Objective => "the loss, the explicit regularization, and what is assumed of the loss as a function of the parameters",
            Axis::Algorithm => {
                "how the parameters are found: the estimator, or the optimizer with its learning rate, batch size and stopping time"
            }
            Axis::Regime => "which sizes are large and in what proportion: width, depth, samples, dimension, time",
            Axis::Trajectory => "what is assumed about the run itself and is not guaranteed by the setup",
        }
    }

    pub fn from_key(s: &str) -> Option<Axis> {
        Axis::ALL.into_iter().find(|axis| axis.key() == s)
    }

    /// Whether the axis is a part of the setup, which a result has to account for.
    pub fn is_setup(self) -> bool {
        self != Axis::Trajectory
    }

    /// "data, target, ..." for a message.
    pub fn keys(axes: &[Axis]) -> String {
        axes.iter().map(|axis| axis.key()).collect::<Vec<_>>().join(", ")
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
    /// A definition that it points to has to be a part of a setup: one with an `axis`.
    pub conditions: bool,
    /// A definition that it points to has to define one of these (`kind`); empty means any.
    pub kinds: &'static [&'static str],
    /// What the property says, in a line.
    pub meaning: &'static str,
}

const fn prop(
    key: &'static str,
    label: &'static str,
    inverse: Option<&'static str>,
    on: &'static [NoteType],
    targets: &'static [NoteType],
    meaning: &'static str,
) -> LinkProp {
    LinkProp {
        key,
        label,
        inverse,
        on,
        targets,
        single: false,
        conditions: false,
        kinds: &[],
        meaning,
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

pub const LINK_PROPS: [LinkProp; 18] = [
    prop(
        "home",
        "Part of",
        None,
        &ARTICLES,
        &[NoteType::Hub],
        "The hub or hubs the article belongs to",
    ),
    prop(
        "prerequisites",
        "Prerequisites",
        None,
        &ARTICLES_AND_PATHS,
        &[],
        "Notes a reader should know first",
    ),
    prop(
        "about",
        "About",
        None,
        &STATEMENTS,
        &ARTICLES,
        "The articles the statement belongs with",
    ),
    LinkProp {
        key: "source",
        label: "Source",
        inverse: Some("Statements from this paper"),
        on: &STATEMENTS,
        targets: &[NoteType::Paper],
        single: true,
        conditions: false,
        kinds: &[],
        meaning: "The paper the statement comes from",
    },
    LinkProp {
        key: "assumes",
        label: "Assumes",
        inverse: Some("Assumed by"),
        on: &STATEMENTS,
        targets: &[NoteType::Assumption, NoteType::Definition],
        single: false,
        conditions: true,
        kinds: &[],
        meaning: "The statement holds under this condition: an assumption, or a definition of a part of the setup",
    },
    prop(
        "uses",
        "Uses",
        Some("Used by"),
        &STATEMENTS,
        &[NoteType::Definition, NoteType::Result],
        "The statement is phrased in terms of this definition, or builds on this result",
    ),
    prop(
        "proof-uses",
        "Proof uses",
        Some("Used in the proof of"),
        &[NoteType::Result],
        &[NoteType::Definition, NoteType::Result],
        "The proof of the result rests on this",
    ),
    prop(
        "generalizes",
        "Generalizes",
        Some("Generalized by"),
        &STATEMENTS,
        &STATEMENTS,
        "The other statement is the special case obtained by restricting the setting",
    ),
    LinkProp {
        key: "implies",
        label: "Implies",
        inverse: Some("Implied by"),
        on: &STATEMENTS,
        targets: &[NoteType::Assumption, NoteType::Definition, NoteType::Result, NoteType::Conjecture],
        single: false,
        conditions: true,
        kinds: &[],
        meaning: "The other statement follows from this one; between two conditions, every setup that meets this one meets the other",
    },
    prop(
        "supports",
        "Supports",
        Some("Supported by"),
        &[NoteType::Result, NoteType::Conjecture],
        &[NoteType::Result, NoteType::Conjecture],
        "This result or conjecture is evidence for the other",
    ),
    prop(
        "contradicts",
        "Contradicts",
        Some("Contradicted by"),
        &[NoteType::Result, NoteType::Conjecture],
        &[NoteType::Result, NoteType::Conjecture],
        "The two cannot both hold as stated",
    ),
    prop(
        "explains",
        "Explains",
        Some("Explained by"),
        &ARTICLES_AND_STATEMENTS,
        &[NoteType::Phenomenon],
        "The phenomena it explains",
    ),
    LinkProp {
        key: "shows",
        label: "Shows",
        inverse: Some("Shown by"),
        on: &[NoteType::Result, NoteType::Conjecture],
        targets: &[NoteType::Phenomenon, NoteType::Definition],
        single: false,
        conditions: false,
        kinds: &["property"],
        meaning: "The statement says that this occurs or holds in its setting: a phenomenon, or a property",
    },
    LinkProp {
        key: "excludes",
        label: "Excludes",
        inverse: Some("Excluded by"),
        on: &[NoteType::Result, NoteType::Conjecture],
        targets: &[NoteType::Phenomenon, NoteType::Definition],
        single: false,
        conditions: false,
        kinds: &["property"],
        meaning: "The statement says that this does not occur or hold in its setting: a phenomenon, or a property",
    },
    LinkProp {
        key: "quantity",
        label: "Quantity",
        inverse: Some("Statements about this quantity"),
        on: &[NoteType::Result, NoteType::Conjecture],
        targets: &[NoteType::Definition],
        single: false,
        conditions: false,
        kinds: &["quantity"],
        meaning: "The quantity that the statement determines, bounds or measures",
    },
    prop(
        "frameworks",
        "Frameworks",
        None,
        &ARTICLES_AND_STATEMENTS,
        &[NoteType::Framework],
        "The frameworks it uses",
    ),
    prop(
        "models",
        "Model systems",
        None,
        &ARTICLES_AND_STATEMENTS,
        &[NoteType::Model],
        "The model systems it is studied in; on a statement, the model system it holds in",
    ),
    prop(
        "architectures",
        "Architectures",
        None,
        &ARTICLES_AND_STATEMENTS,
        &[NoteType::Architecture],
        "The architectures it concerns; on a statement, the architecture it holds for",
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

/// What a definition defines.
pub const DEFINITION_KIND_VALUES: [(&str, &str); 4] = [
    ("object", "Object"),
    ("quantity", "Quantity"),
    ("property", "Property"),
    ("procedure", "Procedure"),
];

/// What each kind of definition is, in a line.
pub fn definition_kind_about(kind: &str) -> &'static str {
    match kind {
        "object" => "a thing that statements are about: a model, a task, a kernel, a set",
        "quantity" => "something that is measured or computed and has a value: a risk, a margin, a rank",
        "property" => "something that holds or does not hold: of a network, of a solution, of a curve",
        "procedure" => "a rule that yields parameters or a predictor: an estimator, an algorithm",
        _ => "",
    }
}

/// Where a statement comes from.
pub const PROVENANCE_VALUES: [(&str, &str); 2] = [("published", "Published"), ("original", "Original, not peer reviewed")];

pub fn value_label(values: &[(&'static str, &'static str)], key: &str) -> Option<&'static str> {
    values.iter().find(|(k, _)| *k == key).map(|(_, label)| *label)
}

/// The form of the value of a property that holds no links.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    /// One line of text.
    Text,
    /// A list of lines of text.
    Texts,
    /// A whole number.
    Number,
    /// A date, as "YYYY-MM-DD".
    Date,
    /// One of a list of values.
    Choice(&'static [(&'static str, &'static str)]),
    /// One or more of the parts of a setup, or `trajectory`.
    Axes,
    /// One or more of the parts of a setup.
    SetupAxes,
    /// One of the note types.
    Type,
    /// One of the types of article.
    ArticleType,
    /// The name of a figure, as `dlt figures` lists them.
    Figure,
    /// The name of an experiment, as `dlt experiments` lists them.
    Experiment,
}

/// A front matter property that holds a value and no links. Together with [`LINK_PROPS`] this
/// table is every property a note can have: the check of the properties and `dlt schema` are
/// both driven by the two.
pub struct ValueProp {
    pub key: &'static str,
    /// Note types that may have it; empty means every note.
    pub on: &'static [NoteType],
    /// Note types that must have it, whatever else they say. A property that is required only
    /// in some cases says so in its `meaning`.
    pub required: &'static [NoteType],
    pub form: Form,
    /// What the property says, in a line.
    pub meaning: &'static str,
}

const PICTURED: [NoteType; 12] = [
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
];
const REVIEWED: [NoteType; 13] = [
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
    NoteType::Paper,
    NoteType::Path,
];
const REVIEW_REQUIRED: [NoteType; 12] = [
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
    NoteType::Paper,
];

const fn value(key: &'static str, on: &'static [NoteType], required: &'static [NoteType], form: Form, meaning: &'static str) -> ValueProp {
    ValueProp {
        key,
        on,
        required,
        form,
        meaning,
    }
}

pub const VALUE_PROPS: [ValueProp; 29] = [
    value(
        "type",
        &[],
        &NoteType::ALL,
        Form::Type,
        "What the note is; it decides the folder and the other properties",
    ),
    value(
        "title",
        &[],
        &[NoteType::Paper],
        Form::Text,
        "The display title, if it differs from the file name",
    ),
    value("aliases", &[], &[], Form::Texts, "Other names that lead to the note"),
    value(
        "summary",
        &[],
        &NoteType::ALL,
        Form::Text,
        "One sentence of at most 240 characters that says what this is",
    ),
    value("tags", &[], &[], Form::Texts, "Tags for Obsidian; the tool does not read them"),
    value(
        "image",
        &PICTURED,
        &[],
        Form::Figure,
        "The figure that is the picture of the page, where the page shows none in its text",
    ),
    value(
        "lists",
        &[NoteType::Hub],
        &[],
        Form::ArticleType,
        "The type of the pages that the hub lists",
    ),
    value(
        "symbol",
        &[NoteType::Hub],
        &[],
        Form::Text,
        "A short formula that stands for the hub, as LaTeX",
    ),
    value(
        "status",
        &ARTICLES,
        &[NoteType::Concept, NoteType::Phenomenon, NoteType::OpenProblem],
        Form::Choice(&STATUS_VALUES),
        "How well the field understands the subject",
    ),
    value(
        "status",
        &[NoteType::Conjecture],
        &[NoteType::Conjecture],
        Form::Choice(&CONJECTURE_STATUS_VALUES),
        "Whether the conjecture has been settled",
    ),
    value(
        "review",
        &REVIEWED,
        &REVIEW_REQUIRED,
        Form::Choice(&REVIEW_VALUES),
        "How far the note has been checked",
    ),
    value(
        "checked-by",
        &REVIEWED,
        &[],
        Form::Text,
        "Who checked the note; required when `review` says that somebody did, and nobody who wrote it",
    ),
    value(
        "provenance",
        &STATEMENTS,
        &[NoteType::Result, NoteType::Conjecture],
        Form::Choice(&PROVENANCE_VALUES),
        "Where the statement comes from",
    ),
    value(
        "locator",
        &STATEMENTS,
        &[],
        Form::Text,
        "Where in the source: a theorem number or a section",
    ),
    value(
        "author",
        &STATEMENTS,
        &[],
        Form::Text,
        "Who contributed an original statement; required for one",
    ),
    value(
        "date",
        &STATEMENTS,
        &[],
        Form::Date,
        "When an original statement was contributed; required for one",
    ),
    value(
        "rigor",
        &[NoteType::Result],
        &[NoteType::Result],
        Form::Choice(&RIGOR_VALUES),
        "How the result is known",
    ),
    value(
        "kind",
        &[NoteType::Result],
        &[],
        Form::Choice(&RESULT_KIND_VALUES),
        "What a proved result is called",
    ),
    value(
        "kind",
        &[NoteType::Definition],
        &[],
        Form::Choice(&DEFINITION_KIND_VALUES),
        "What the definition defines",
    ),
    value(
        "axis",
        &[NoteType::Assumption, NoteType::Definition],
        &[],
        Form::Axes,
        "The part of the setup that the condition restricts; an assumption has one, unless it only lists other conditions",
    ),
    value(
        "independent-of",
        &[NoteType::Result, NoteType::Conjecture],
        &[],
        Form::SetupAxes,
        "The parts of the setup on which the statement does not depend: it holds whatever is chosen there",
    ),
    value(
        "unreported",
        &[NoteType::Result],
        &[],
        Form::SetupAxes,
        "The parts of the setup that the source of an empirical result does not report",
    ),
    value(
        "experiment",
        &[NoteType::Result, NoteType::Conjecture],
        &[],
        Form::Experiment,
        "The experiment behind the statement; required for an original empirical result",
    ),
    value(
        "authors",
        &[NoteType::Paper],
        &[NoteType::Paper],
        Form::Texts,
        "Every author, in the paper's order and with full names",
    ),
    value(
        "year",
        &[NoteType::Paper],
        &[NoteType::Paper],
        Form::Number,
        "The year of publication",
    ),
    value("venue", &[NoteType::Paper], &[], Form::Text, "Where the paper appeared"),
    value(
        "arxiv",
        &[NoteType::Paper],
        &[],
        Form::Text,
        "The arXiv identifier; a paper has this, a `doi` or a `url`",
    ),
    value("doi", &[NoteType::Paper], &[], Form::Text, "The DOI"),
    value("url", &[NoteType::Paper], &[], Form::Text, "A web address of the paper"),
];

/// The properties that a note of this type may have, values and links alike.
pub fn allowed_keys(kind: NoteType) -> Vec<&'static str> {
    let mut keys: Vec<&'static str> = VALUE_PROPS
        .iter()
        .filter(|prop| prop.on.is_empty() || prop.on.contains(&kind))
        .map(|prop| prop.key)
        .collect();
    keys.extend(LINK_PROPS.iter().filter(|prop| prop.on.contains(&kind)).map(|prop| prop.key));
    keys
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
