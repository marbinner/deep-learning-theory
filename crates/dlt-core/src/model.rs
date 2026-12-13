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

    /// The types that a hub can plan a page as: an article, or a learning path.
    pub fn is_plannable(self) -> bool {
        self.is_knowledge() || self == NoteType::Path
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

pub const LINK_PROPS: [LinkProp; 20] = [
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
    prop(
        "variant-of",
        "Variant of",
        Some("Variants"),
        &[NoteType::Definition],
        &[NoteType::Definition],
        "For an entry of the catalogue: an entry of the same family that this one changes, as RMSNorm changes layer normalization and AdamW changes Adam",
    ),
    prop(
        "built-from",
        "Built from",
        Some("Used in"),
        &[NoteType::Definition],
        &[NoteType::Definition],
        "For an entry of the catalogue: entries of any family that this one is made of, where no property of its family names them",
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
    /// One of the families of the catalogue, by its key in [`FAMILIES`].
    Family,
    /// Yes or no: `true` or `false`, or the words `yes` and `no`.
    YesNo,
    /// One or more of a list of values: one value, or a list.
    Choices(&'static [(&'static str, &'static str)]),
    /// A whole number, 0 or more.
    Count,
    /// A number, 0 or more: whole, with a decimal point, or in e-notation such as 6.71e11.
    Amount,
    /// A month as "YYYY-MM", or a day as "YYYY-MM-DD".
    Month,
    /// A web address.
    Address,
    /// A formula in LaTeX, without dollar signs.
    Formula,
    /// A link to an entry of the catalogue of one of these families: a definition with that
    /// `family`, written or planned. With `many`, a list of such links.
    Entries { families: &'static [&'static str], many: bool },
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

pub const VALUE_PROPS: [ValueProp; 30] = [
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
    value(
        "family",
        &[NoteType::Definition],
        &[],
        Form::Family,
        "The family of the catalogue that the definition is an entry of; it allows the properties of the family",
    ),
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

// ---- The catalogue ------------------------------------------------------------------------
// The catalogue holds the design choices of deep learning, the trained models built from them,
// and the datasets and benchmarks they are measured on. An entry is a definition with a
// `family`, and the family decides which further properties it has. A family, or a property of
// one, is an entry of the table below: the check of the notes, `dlt schema`, the infobox and
// the tables of the site are all driven by it.

/// A family of the catalogue: what its entries are, and the properties each of them has.
#[derive(Debug)]
pub struct Family {
    /// The value of `family` in the front matter, and the word in brackets with which a hub
    /// plans an entry of the family.
    pub key: &'static str,
    /// What the catalogue calls the family: "Activation functions".
    pub label: &'static str,
    /// What one of its entries is called: "Activation function".
    pub one: &'static str,
    /// What the family holds, in a line.
    pub about: &'static str,
    /// The `kind` that `dlt new` gives an entry. An entry may have another.
    pub kind: &'static str,
    /// The `axis` that `dlt new` gives an entry, if any. An entry may have another.
    pub axis: &'static [Axis],
    /// Whether an entry has to have an `axis`. An evaluation is no part of a setup, and a
    /// trained model need not be one.
    pub needs_axis: bool,
    /// Its properties, in groups. A family with one group shows no headings for it.
    pub groups: &'static [PropGroup],
}

/// Properties of a family that are shown together, under a heading.
#[derive(Debug)]
pub struct PropGroup {
    pub label: &'static str,
    pub props: &'static [FamilyProp],
}

/// A property of the entries of one family. An entry may leave any of them out: what it leaves
/// out is not known, or not disclosed.
#[derive(Debug)]
pub struct FamilyProp {
    pub key: &'static str,
    /// Its name in the infobox and in the table of the family.
    pub label: &'static str,
    pub form: Form,
    /// What it says, in a line.
    pub meaning: &'static str,
}

impl Family {
    /// Every property of the family, in the order of its groups.
    pub fn props(&self) -> impl Iterator<Item = &'static FamilyProp> + use<> {
        let groups: &'static [PropGroup] = self.groups;
        groups.iter().flat_map(|group| group.props.iter())
    }

    /// The position of a property among [`Family::props`].
    pub fn position(&self, key: &str) -> Option<usize> {
        self.props().position(|prop| prop.key == key)
    }

    /// The keys of its properties, as a message names them: "formula, smooth, ...".
    pub fn keys(&self) -> String {
        self.props().map(|prop| prop.key).collect::<Vec<_>>().join(", ")
    }

    /// Whether the table of the family is divided into groups.
    pub fn is_grouped(&self) -> bool {
        self.groups.len() > 1
    }
}

/// The family with this key.
pub fn family(key: &str) -> Option<&'static Family> {
    FAMILIES.iter().find(|family| family.key == key)
}

/// The keys of the families, as a message names them: "activation, normalization, ...".
pub fn family_keys() -> String {
    FAMILIES.iter().map(|family| family.key).collect::<Vec<_>>().join(", ")
}

const fn fp(key: &'static str, label: &'static str, form: Form, meaning: &'static str) -> FamilyProp {
    FamilyProp { key, label, form, meaning }
}

const YES_NO: Form = Form::YesNo;
const ACTION_SPACES: [(&str, &str); 2] = [("discrete", "Discrete"), ("continuous", "Continuous")];

pub const FAMILIES: [Family; 16] = [
    Family {
        key: "activation",
        label: "Activation functions",
        one: "Activation function",
        about: "The nonlinearity applied to each unit, or to a pair of projections in a gated unit.",
        kind: "object",
        axis: &[Axis::Architecture],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "formula",
                    "Formula",
                    Form::Formula,
                    "The function, as LaTeX in the notation of the wiki",
                ),
                fp("smooth", "Smooth", YES_NO, "Infinitely differentiable everywhere"),
                fp("monotone", "Monotone", YES_NO, "Non-decreasing on the whole line"),
                fp("bounded", "Bounded", YES_NO, "Its values lie in a bounded interval"),
                fp(
                    "positively-homogeneous",
                    "Positively homogeneous",
                    YES_NO,
                    "Scaling the input by a positive number scales the output by the same number",
                ),
                fp("polynomial", "Polynomial", YES_NO, "A polynomial of its input"),
                fp(
                    "gated",
                    "Gated",
                    YES_NO,
                    "A product of two projections of the input, as in the GLU variants",
                ),
            ],
        }],
    },
    Family {
        key: "normalization",
        label: "Normalization layers",
        one: "Normalization layer",
        about: "Layers that rescale activations, or weights, by statistics computed from them.",
        kind: "object",
        axis: &[Axis::Architecture],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "normalizes-over",
                    "Normalizes over",
                    Form::Choice(&[
                        ("batch", "The batch"),
                        ("features", "The features"),
                        ("group", "Groups of channels"),
                        ("channel", "Each channel"),
                        ("instance", "Each instance"),
                        ("weights", "The weights"),
                    ]),
                    "What the statistics are computed over",
                ),
                fp("centres", "Centres", YES_NO, "Subtracts the mean"),
                fp("learned-scale", "Learned scale", YES_NO, "Multiplies by a learned gain"),
                fp("learned-shift", "Learned shift", YES_NO, "Adds a learned bias"),
                fp(
                    "batch-statistics",
                    "Batch statistics",
                    YES_NO,
                    "Uses statistics of the batch, and so computes differently in training and in inference",
                ),
            ],
        }],
    },
    Family {
        key: "optimizer",
        label: "Optimizers",
        one: "Optimizer",
        about: "Rules that turn gradients into updates of the parameters.",
        kind: "procedure",
        axis: &[Axis::Algorithm],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "order",
                    "Order",
                    Form::Choice(&[("first", "First order"), ("second", "Second order")]),
                    "The derivatives of the loss that it uses",
                ),
                fp("adaptive", "Adaptive", YES_NO, "Each coordinate has a step size of its own"),
                fp(
                    "momentum",
                    "Momentum",
                    Form::Choice(&[
                        ("none", "None"),
                        ("heavy-ball", "Heavy ball"),
                        ("nesterov", "Nesterov"),
                        ("moving-average", "Moving average"),
                    ]),
                    "How past gradients enter the update",
                ),
                fp(
                    "decoupled-weight-decay",
                    "Decoupled weight decay",
                    YES_NO,
                    "Weight decay is applied apart from the gradient step",
                ),
                fp(
                    "state-per-parameter",
                    "State per parameter",
                    Form::Count,
                    "How many tensors of the size of a parameter it keeps",
                ),
                fp(
                    "update-geometry",
                    "Update geometry",
                    Form::Choice(&[
                        ("euclidean", "Euclidean"),
                        ("sign", "Sign"),
                        ("orthogonalized", "Orthogonalized"),
                        ("preconditioned", "Preconditioned"),
                    ]),
                    "The geometry in which the step is taken",
                ),
            ],
        }],
    },
    Family {
        key: "schedule",
        label: "Learning-rate schedules",
        one: "Learning-rate schedule",
        about: "How the learning rate changes over training.",
        kind: "procedure",
        axis: &[Axis::Algorithm],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp("warmup", "Warmup", YES_NO, "The learning rate rises at the start"),
                fp(
                    "decay",
                    "Decay",
                    Form::Choice(&[
                        ("constant", "Constant"),
                        ("step", "Step"),
                        ("linear", "Linear"),
                        ("cosine", "Cosine"),
                        ("inverse-square-root", "Inverse square root"),
                        ("exponential", "Exponential"),
                        ("stable-then-decay", "Stable, then decay"),
                    ]),
                    "How it falls after the warmup",
                ),
            ],
        }],
    },
    Family {
        key: "initialization",
        label: "Initializations",
        one: "Initialization",
        about: "How the parameters are drawn before training.",
        kind: "object",
        axis: &[Axis::Initialization],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "distribution",
                    "Distribution",
                    Form::Choice(&[
                        ("gaussian", "Gaussian"),
                        ("uniform", "Uniform"),
                        ("orthogonal", "Orthogonal"),
                        ("identity", "Identity"),
                        ("zero", "Zero"),
                        ("other", "Other"),
                    ]),
                    "The distribution of the weights",
                ),
                fp(
                    "variance-scaling",
                    "Variance scaling",
                    Form::Choice(&[
                        ("fan-in", "Fan-in"),
                        ("fan-out", "Fan-out"),
                        ("average", "Average of fan-in and fan-out"),
                        ("none", "None"),
                        ("other", "Other"),
                    ]),
                    "The width by which the variance is divided",
                ),
                fp("depth-scaled", "Depth-scaled", YES_NO, "The scale also depends on the depth"),
            ],
        }],
    },
    Family {
        key: "positional-encoding",
        label: "Positional encodings",
        one: "Positional encoding",
        about: "How a sequence model is told where each token stands.",
        kind: "object",
        axis: &[Axis::Architecture],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "scheme",
                    "Scheme",
                    Form::Choice(&[
                        ("absolute", "Absolute"),
                        ("relative", "Relative"),
                        ("rotary", "Rotary"),
                        ("bias", "Bias on the logits"),
                        ("none", "None"),
                    ]),
                    "What the encoding records",
                ),
                fp("learned", "Learned", YES_NO, "Its parameters are trained"),
                fp(
                    "applied-to",
                    "Applied to",
                    Form::Choice(&[
                        ("input", "The input"),
                        ("queries-and-keys", "Queries and keys"),
                        ("attention-logits", "The attention logits"),
                    ]),
                    "Where it enters the network",
                ),
            ],
        }],
    },
    Family {
        key: "token-mixer",
        label: "Token mixers",
        one: "Token mixer",
        about: "Attention and its alternatives: the layers that move information between positions of a sequence.",
        kind: "object",
        axis: &[Axis::Architecture],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "mechanism",
                    "Mechanism",
                    Form::Choice(&[
                        ("softmax-attention", "Softmax attention"),
                        ("linear-attention", "Linear attention"),
                        ("state-space", "State space"),
                        ("recurrent", "Recurrent"),
                        ("convolution", "Convolution"),
                        ("hybrid", "Hybrid"),
                    ]),
                    "How positions are mixed",
                ),
                fp(
                    "cost-in-length",
                    "Cost in length",
                    Form::Choice(&[
                        ("quadratic", "Quadratic"),
                        ("linear", "Linear"),
                        ("log-linear", "Log-linear"),
                        ("other", "Other"),
                    ]),
                    "How the computation grows with the length of the sequence",
                ),
                fp(
                    "state",
                    "State",
                    Form::Choice(&[("growing", "Grows with the sequence"), ("fixed", "Fixed size")]),
                    "What it keeps of the past when it generates",
                ),
                fp(
                    "key-value-sharing",
                    "Key-value sharing",
                    Form::Choice(&[
                        ("none", "None"),
                        ("grouped", "Grouped"),
                        ("multi-query", "Multi-query"),
                        ("latent", "Latent"),
                    ]),
                    "How heads share keys and values",
                ),
            ],
        }],
    },
    Family {
        key: "connection",
        label: "Connections",
        one: "Connection",
        about: "Residual and skip connections: how the output of a layer is combined with its input.",
        kind: "object",
        axis: &[Axis::Architecture],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "topology",
                    "Topology",
                    Form::Choice(&[
                        ("residual", "Residual"),
                        ("gated", "Gated"),
                        ("dense", "Dense"),
                        ("hyper-connection", "Hyper-connection"),
                        ("attention-over-layers", "Attention over layers"),
                        ("other", "Other"),
                    ]),
                    "How the layers are connected",
                ),
                fp("streams", "Streams", Form::Count, "How many residual streams are carried"),
                fp(
                    "mixing",
                    "Mixing",
                    Form::Choice(&[("fixed", "Fixed"), ("learned", "Learned"), ("input-dependent", "Input-dependent")]),
                    "How the streams and the layer outputs are combined",
                ),
                fp("constraint", "Constraint", Form::Text, "What the mixing is held to, if anything"),
            ],
        }],
    },
    Family {
        key: "routing",
        label: "Expert routing",
        one: "Routing rule",
        about: "How a mixture-of-experts layer sends each token to its experts.",
        kind: "object",
        axis: &[Axis::Architecture],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "routing",
                    "Routing",
                    Form::Choice(&[
                        ("token-choice", "Tokens choose experts"),
                        ("expert-choice", "Experts choose tokens"),
                        ("hash", "Hash"),
                        ("soft", "Soft"),
                    ]),
                    "Who chooses",
                ),
                fp("top-k", "Top-k", Form::Count, "How many experts each token is sent to"),
                fp(
                    "load-balancing",
                    "Load balancing",
                    Form::Choice(&[
                        ("auxiliary-loss", "Auxiliary loss"),
                        ("bias-adjustment", "Bias adjustment"),
                        ("none", "None"),
                        ("other", "Other"),
                    ]),
                    "How the load of the experts is kept even",
                ),
                fp("shared-experts", "Shared experts", YES_NO, "Some experts see every token"),
            ],
        }],
    },
    Family {
        key: "regularizer",
        label: "Regularizers",
        one: "Regularizer",
        about: "Penalties and perturbations that are added to training to keep the solution simple.",
        kind: "procedure",
        axis: &[Axis::Objective],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp("penalizes", "Penalizes", Form::Text, "What it penalizes or perturbs"),
                fp("stochastic", "Stochastic", YES_NO, "It draws random numbers"),
            ],
        }],
    },
    Family {
        key: "loss",
        label: "Losses",
        one: "Loss",
        about: "The functions that training minimizes.",
        kind: "object",
        axis: &[Axis::Objective],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "task",
                    "Task",
                    Form::Choice(&[
                        ("classification", "Classification"),
                        ("regression", "Regression"),
                        ("contrastive", "Contrastive"),
                        ("likelihood", "Likelihood"),
                        ("preference", "Preference"),
                        ("reinforcement", "Reinforcement"),
                    ]),
                    "What it trains for",
                ),
                fp(
                    "proper-scoring-rule",
                    "Proper scoring rule",
                    YES_NO,
                    "Its expectation is smallest at the true distribution",
                ),
            ],
        }],
    },
    Family {
        key: "rl-algorithm",
        label: "Reinforcement learning algorithms",
        one: "Reinforcement learning algorithm",
        about: "Algorithms of reinforcement learning, of deep reinforcement learning and of the training of language models from rewards or preferences.",
        kind: "procedure",
        axis: &[Axis::Algorithm],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "approach",
                    "Approach",
                    Form::Choice(&[
                        ("value-based", "Value-based"),
                        ("policy-gradient", "Policy gradient"),
                        ("actor-critic", "Actor-critic"),
                        ("model-based", "Model-based"),
                        ("preference-optimization", "Preference optimization"),
                    ]),
                    "What it learns and how",
                ),
                fp("on-policy", "On-policy", YES_NO, "It learns from data of the current policy"),
                fp("value-function", "Value function", YES_NO, "It learns a value function"),
                fp("world-model", "World model", YES_NO, "It learns a model of the environment"),
                fp(
                    "trust-region",
                    "Trust region",
                    Form::Choice(&[
                        ("none", "None"),
                        ("kl-penalty", "KL penalty"),
                        ("clipping", "Clipping"),
                        ("constraint", "Constraint"),
                    ]),
                    "How a step is kept close to the previous policy",
                ),
                fp(
                    "baseline",
                    "Baseline",
                    Form::Choice(&[
                        ("none", "None"),
                        ("critic", "Critic"),
                        ("group-mean", "Mean of a group"),
                        ("leave-one-out", "Leave one out"),
                        ("batch-mean", "Mean of the batch"),
                    ]),
                    "What is subtracted from the return to reduce the variance",
                ),
                fp(
                    "action-space",
                    "Action space",
                    Form::Choices(&ACTION_SPACES),
                    "The actions it handles",
                ),
            ],
        }],
    },
    Family {
        key: "environment",
        label: "Environments",
        one: "Environment",
        about: "The environments in which reinforcement learning is trained and measured.",
        kind: "object",
        axis: &[Axis::Data],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "action-space",
                    "Action space",
                    Form::Choices(&ACTION_SPACES),
                    "The actions an agent takes",
                ),
                fp(
                    "observation",
                    "Observation",
                    Form::Choice(&[("pixels", "Pixels"), ("state", "State"), ("text", "Text"), ("mixed", "Mixed")]),
                    "What an agent sees",
                ),
                fp("multi-agent", "Multi-agent", YES_NO, "Several agents act in it"),
                fp(
                    "reward",
                    "Reward",
                    Form::Choice(&[("dense", "Dense"), ("sparse", "Sparse")]),
                    "How often a reward is given",
                ),
            ],
        }],
    },
    Family {
        key: "dataset",
        label: "Datasets",
        one: "Dataset",
        about: "The data on which networks are trained, and on which findings are observed.",
        kind: "object",
        axis: &[Axis::Data],
        needs_axis: true,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp(
                    "modality",
                    "Modality",
                    Form::Choices(&[
                        ("image", "Image"),
                        ("text", "Text"),
                        ("audio", "Audio"),
                        ("video", "Video"),
                        ("tabular", "Tabular"),
                        ("graph", "Graph"),
                        ("code", "Code"),
                        ("synthetic", "Synthetic"),
                        ("multimodal", "Multimodal"),
                    ]),
                    "What the examples are",
                ),
                fp("task", "Task", Form::Text, "What is predicted from an example"),
                fp("examples", "Examples", Form::Amount, "How many examples it holds"),
                fp("classes", "Classes", Form::Count, "How many classes, for a classification task"),
                fp("input-size", "Input size", Form::Text, "The size of one input, such as 32 × 32 × 3"),
                fp("synthetic", "Synthetic", YES_NO, "Generated by a program and not collected"),
            ],
        }],
    },
    Family {
        key: "benchmark",
        label: "Benchmarks",
        one: "Benchmark",
        about: "Evaluations: the tests on which trained models are scored.",
        kind: "object",
        axis: &[],
        needs_axis: false,
        groups: &[PropGroup {
            label: "Properties",
            props: &[
                fp("measures", "Measures", Form::Text, "What a high score is meant to show"),
                fp(
                    "domain",
                    "Domain",
                    Form::Choices(&[
                        ("knowledge", "Knowledge"),
                        ("reasoning", "Reasoning"),
                        ("mathematics", "Mathematics"),
                        ("code", "Code"),
                        ("language", "Language"),
                        ("long-context", "Long context"),
                        ("agentic", "Agentic"),
                        ("safety", "Safety"),
                        ("vision", "Vision"),
                        ("multilingual", "Multilingual"),
                        ("other", "Other"),
                    ]),
                    "What it is about",
                ),
                fp("metric", "Metric", Form::Text, "How an answer is scored"),
                fp("items", "Items", Form::Count, "How many questions or tasks it has"),
            ],
        }],
    },
    Family {
        key: "trained-model",
        label: "Trained models",
        one: "Trained model",
        about: "Released models, open and closed, with what their developers disclose of their architecture and their training. A property that a developer has not disclosed is left out.",
        kind: "object",
        axis: &[Axis::Architecture],
        needs_axis: false,
        groups: &[
            PropGroup {
                label: "Release",
                props: &[
                    fp("developer", "Developer", Form::Text, "Who trained and released it"),
                    fp("released", "Released", Form::Month, "When it was released"),
                    fp("open-weights", "Open weights", YES_NO, "Its weights can be downloaded"),
                    fp("license", "License", Form::Text, "The licence of the weights"),
                    fp(
                        "modalities",
                        "Modalities",
                        Form::Choices(&[
                            ("text", "Text"),
                            ("image", "Image"),
                            ("audio", "Audio"),
                            ("video", "Video"),
                            ("code", "Code"),
                        ]),
                        "What it takes as input",
                    ),
                    fp(
                        "config",
                        "Configuration",
                        Form::Address,
                        "The address of the published configuration file, where the architectural numbers of an open-weight model are read",
                    ),
                ],
            },
            PropGroup {
                label: "Size",
                props: &[
                    fp("parameters", "Parameters", Form::Amount, "How many parameters it has in all"),
                    fp(
                        "active-parameters",
                        "Active parameters",
                        Form::Amount,
                        "How many parameters act on one token",
                    ),
                    fp("layers", "Layers", Form::Count, "How many blocks it has"),
                    fp("width", "Width", Form::Count, "The hidden size: the width of the residual stream"),
                    fp(
                        "ffn-width",
                        "Feed-forward width",
                        Form::Count,
                        "The width of the hidden layer of a feed-forward block, or of one expert",
                    ),
                    fp("head-dimension", "Head dimension", Form::Count, "The width of one attention head"),
                    fp(
                        "attention-heads",
                        "Attention heads",
                        Form::Count,
                        "How many query heads a layer has",
                    ),
                    fp(
                        "key-value-heads",
                        "Key-value heads",
                        Form::Count,
                        "How many key and value heads a layer has",
                    ),
                    fp("vocabulary", "Vocabulary", Form::Count, "How many tokens the tokenizer has"),
                    fp(
                        "context-length",
                        "Context length",
                        Form::Count,
                        "The longest sequence it is made for, in tokens",
                    ),
                    fp(
                        "tied-embeddings",
                        "Tied embeddings",
                        YES_NO,
                        "The input embedding and the output layer share their weights",
                    ),
                ],
            },
            PropGroup {
                label: "Attention",
                props: &[
                    fp(
                        "token-mixer",
                        "Token mixer",
                        Form::Entries {
                            families: &["token-mixer"],
                            many: true,
                        },
                        "The token mixers of its layers",
                    ),
                    fp(
                        "layer-pattern",
                        "Layer pattern",
                        Form::Text,
                        "How the token mixers alternate over the layers, such as 3 linear : 1 full",
                    ),
                    fp(
                        "positional-encoding",
                        "Positional encoding",
                        Form::Entries {
                            families: &["positional-encoding"],
                            many: true,
                        },
                        "How positions are encoded",
                    ),
                    fp(
                        "qk-norm",
                        "Query-key normalization",
                        YES_NO,
                        "Queries and keys are normalized before their product",
                    ),
                ],
            },
            PropGroup {
                label: "Feed-forward",
                props: &[
                    fp(
                        "activation",
                        "Activation",
                        Form::Entries {
                            families: &["activation"],
                            many: false,
                        },
                        "The activation of the feed-forward blocks",
                    ),
                    fp(
                        "experts",
                        "Experts",
                        Form::Count,
                        "How many routed experts a mixture-of-experts layer has",
                    ),
                    fp(
                        "active-experts",
                        "Active experts",
                        Form::Count,
                        "How many routed experts act on one token",
                    ),
                    fp(
                        "shared-experts",
                        "Shared experts",
                        Form::Count,
                        "How many experts act on every token",
                    ),
                    fp(
                        "routing",
                        "Routing",
                        Form::Entries {
                            families: &["routing"],
                            many: false,
                        },
                        "How tokens are sent to experts",
                    ),
                    fp(
                        "dense-layers",
                        "Dense layers",
                        Form::Count,
                        "How many of the first layers have a dense feed-forward block in place of experts",
                    ),
                ],
            },
            PropGroup {
                label: "Residual stream",
                props: &[
                    fp(
                        "normalization",
                        "Normalization",
                        Form::Entries {
                            families: &["normalization"],
                            many: true,
                        },
                        "The normalization layers",
                    ),
                    fp(
                        "norm-placement",
                        "Normalization placement",
                        Form::Choices(&[
                            ("pre", "Before the block"),
                            ("post", "After the block"),
                            ("sandwich", "Before and after"),
                        ]),
                        "Where the normalization stands relative to each block",
                    ),
                    fp(
                        "connection",
                        "Connection",
                        Form::Entries {
                            families: &["connection"],
                            many: false,
                        },
                        "How the blocks are connected",
                    ),
                ],
            },
            PropGroup {
                label: "Pretraining",
                props: &[
                    fp(
                        "training-tokens",
                        "Training tokens",
                        Form::Amount,
                        "How many tokens it was pretrained on",
                    ),
                    fp(
                        "optimizer",
                        "Optimizer",
                        Form::Entries {
                            families: &["optimizer"],
                            many: false,
                        },
                        "The optimizer of pretraining",
                    ),
                    fp(
                        "schedule",
                        "Schedule",
                        Form::Entries {
                            families: &["schedule"],
                            many: false,
                        },
                        "The learning-rate schedule of pretraining",
                    ),
                    fp(
                        "batch-size",
                        "Batch size",
                        Form::Text,
                        "The batch size, with its unit, such as 15.36 M tokens",
                    ),
                    fp(
                        "precision",
                        "Precision",
                        Form::Choices(&[("fp32", "FP32"), ("bf16", "BF16"), ("fp16", "FP16"), ("fp8", "FP8"), ("fp4", "FP4")]),
                        "The number formats of training",
                    ),
                    fp(
                        "multi-token-prediction",
                        "Multi-token prediction",
                        YES_NO,
                        "It is trained to predict more than the next token",
                    ),
                    fp(
                        "data",
                        "Data",
                        Form::Text,
                        "What the pretraining data is, as far as it is disclosed",
                    ),
                ],
            },
            PropGroup {
                label: "Post-training",
                props: &[
                    fp(
                        "post-training",
                        "Post-training",
                        Form::Entries {
                            families: &["rl-algorithm", "loss"],
                            many: true,
                        },
                        "The methods of post-training: supervised fine-tuning, RLHF with PPO, DPO, GRPO",
                    ),
                    fp(
                        "reasoning-mode",
                        "Reasoning mode",
                        Form::Choice(&[("none", "None"), ("always", "Always"), ("switchable", "Switchable")]),
                        "Whether it reasons at length before it answers",
                    ),
                    fp(
                        "distilled-from",
                        "Distilled from",
                        Form::Entries {
                            families: &["trained-model"],
                            many: false,
                        },
                        "The model whose outputs it was trained on",
                    ),
                ],
            },
        ],
    },
];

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
