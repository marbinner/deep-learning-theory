//! What is known, and in which setting. Every result says how it is known: proved, heuristic
//! or empirical. It may also name the model systems and the architectures it is stated for.
//! Put together for one article, that is a table with a row for each setting and a column for
//! each way of knowing. Put together for many articles, it is a table with a row for each
//! article and a column for each setting. A cell that stays empty is a place where the wiki
//! holds no statement: the page "What is known", the section of that name on every article
//! and the command `known` show the same tables.

use std::collections::HashSet;

use dlt_core::analyze::Analysis;
use dlt_core::model::NoteType;
use dlt_core::render::{LinkPart, Resolved};
use dlt_core::vault::{Note, Vault, norm};

/// How a statement is known. The order is that of the columns of a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum How {
    Proved,
    Heuristic,
    Empirical,
    Conjectured,
}

impl How {
    pub const ALL: [How; 4] = [How::Proved, How::Heuristic, How::Empirical, How::Conjectured];

    /// How this statement is known: the `rigor` of a result, and "conjectured" for a
    /// conjecture that is open. A definition or an assumption claims nothing, and a conjecture
    /// that has been settled is known through the result that settled it.
    pub fn of(note: &Note) -> Option<How> {
        match note.kind {
            NoteType::Result => match note.rigor.as_deref() {
                Some("proved") => Some(How::Proved),
                Some("heuristic") => Some(How::Heuristic),
                Some("empirical") => Some(How::Empirical),
                _ => None,
            },
            NoteType::Conjecture if note.status.as_deref() == Some("open") => Some(How::Conjectured),
            _ => None,
        }
    }

    /// The word for it in data and in a class name.
    pub fn key(self) -> &'static str {
        match self {
            How::Proved => "proved",
            How::Heuristic => "heuristic",
            How::Empirical => "empirical",
            How::Conjectured => "conjectured",
        }
    }

    /// The heading of its column.
    pub fn heading(self) -> &'static str {
        match self {
            How::Proved => "Proved",
            How::Heuristic => "Heuristic",
            How::Empirical => "Empirical",
            How::Conjectured => "Conjectured",
        }
    }

    /// Its place among the four, which is the place of its column.
    pub fn column(self) -> usize {
        self as usize
    }
}

/// A setting: a model system or an architecture, by the name of its page. The page may be
/// written or only planned on a hub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub name: String,
    /// The note, if the page has been written.
    pub note: Option<usize>,
    /// A model system or an architecture.
    pub kind: NoteType,
}

impl Setting {
    /// What tells two settings apart.
    fn key(&self) -> String {
        norm(&self.name)
    }
}

/// The settings that a statement names: its `models` and `architectures`, and those of the
/// assumptions it holds under, which are settings that results cite. An assumption that the
/// statement links to counts like one in `assumes`, as everywhere else. In the order in which
/// they are named, each once.
pub fn settings(vault: &Vault, an: &Analysis, i: usize) -> Vec<Setting> {
    let mut found: Vec<Setting> = Vec::new();
    let mut seen = HashSet::from([i]);
    let mut waiting = vec![i];
    while let Some(next) = waiting.pop() {
        let note = &vault.notes[next];
        for (property, kind) in [("models", NoteType::Model), ("architectures", NoteType::Architecture)] {
            for link in note.linked(property) {
                let note = vault.resolve(&link.target);
                let name = match note {
                    Some(n) => vault.notes[n].title.clone(),
                    None => an
                        .wanted
                        .get(&norm(&link.target))
                        .map_or_else(|| link.target.clone(), |wanted| wanted.name.clone()),
                };
                let setting = Setting { name, note, kind };
                if !found.iter().any(|other| other.key() == setting.key()) {
                    found.push(setting);
                }
            }
        }
        // The assumptions that it names in `assumes`, and those that its statement links to.
        for assumption in an.outgoing(next, "assumes") {
            if seen.insert(assumption) {
                waiting.push(assumption);
            }
        }
    }
    found
}

/// A statement of the literature that claims something, with how it is known and where.
#[derive(Clone, Debug)]
pub struct Claim {
    pub note: usize,
    pub how: How,
    pub settings: Vec<Setting>,
}

/// The claim that a note makes, if it makes one. Original work is kept apart from what the
/// literature shows, and is not counted here.
pub fn claim(vault: &Vault, an: &Analysis, i: usize) -> Option<Claim> {
    let note = &vault.notes[i];
    if note.is_original() {
        return None;
    }
    Some(Claim {
        note: i,
        how: How::of(note)?,
        settings: settings(vault, an, i),
    })
}

/// Every claim of the wiki, in the order of the notes.
pub fn claims(vault: &Vault, an: &Analysis) -> Vec<Claim> {
    (0..vault.notes.len()).filter_map(|i| claim(vault, an, i)).collect()
}

/// One row of an article's table: a setting, and the statements made in it by how they are
/// known. The row without a setting holds the statements that name none.
#[derive(Clone, Debug)]
pub struct Row {
    pub setting: Option<Setting>,
    /// The statements, one list for each of [`How::ALL`].
    pub cells: [Vec<usize>; 4],
}

impl Row {
    pub fn cell(&self, how: How) -> &[usize] {
        &self.cells[how.column()]
    }

    fn size(&self) -> usize {
        self.cells.iter().map(Vec::len).sum()
    }
}

/// An article with the claims on its subject: those of the statements that it shows, and of
/// those that name it in `about` or `explains`.
#[derive(Clone, Debug)]
pub struct Topic {
    pub note: usize,
    pub claims: Vec<Claim>,
}

impl Topic {
    /// The table of the article. The setting with the most statements comes first, and the
    /// row of the statements that name no setting comes last.
    pub fn rows(&self) -> Vec<Row> {
        let mut rows: Vec<Row> = Vec::new();
        let mut unplaced = Row {
            setting: None,
            cells: Default::default(),
        };
        for claim in &self.claims {
            if claim.settings.is_empty() {
                unplaced.cells[claim.how.column()].push(claim.note);
            }
            for setting in &claim.settings {
                let at = rows
                    .iter()
                    .position(|row| row.setting.as_ref().is_some_and(|other| other.key() == setting.key()))
                    .unwrap_or_else(|| {
                        rows.push(Row {
                            setting: Some(setting.clone()),
                            cells: Default::default(),
                        });
                        rows.len() - 1
                    });
                rows[at].cells[claim.how.column()].push(claim.note);
            }
        }
        rows.sort_by(|a, b| {
            let name = |row: &Row| row.setting.as_ref().map(Setting::key).unwrap_or_default();
            b.size().cmp(&a.size()).then_with(|| name(a).cmp(&name(b)))
        });
        if unplaced.size() > 0 {
            rows.push(unplaced);
        }
        rows
    }

    /// Whether any statement on the topic is known in this way.
    pub fn has(&self, how: How) -> bool {
        self.claims.iter().any(|claim| claim.how == how)
    }
}

/// Results named as partial answers in the body of an open problem.
pub(crate) fn named_results<'a>(vault: &'a Vault, an: &'a Analysis, page: usize) -> impl Iterator<Item = usize> + 'a {
    an.rendered[page].links.iter().filter_map(|link| match link.to {
        Resolved::Note(to) if link.part == LinkPart::Known && vault.notes[to].kind == NoteType::Result => Some(to),
        _ => None,
    })
}

/// The articles that show a statement or that it names, and the open problems that
/// discuss a result under "What is known". Other mentions can be background reading.
pub fn articles_of(vault: &Vault, an: &Analysis, statement: usize) -> Vec<usize> {
    let mut articles: Vec<usize> = an.embedded_in[statement].clone();
    if vault.notes[statement].kind == NoteType::Result {
        articles.extend(
            an.backlinks[statement].iter().copied().filter(|&page| {
                vault.notes[page].kind == NoteType::OpenProblem && named_results(vault, an, page).any(|to| to == statement)
            }),
        );
    }
    for property in ["about", "explains", "shows", "excludes"] {
        articles.extend(
            vault.notes[statement]
                .linked(property)
                .iter()
                .filter_map(|link| vault.resolve(&link.target)),
        );
    }
    articles.retain(|&article| vault.notes[article].kind.is_knowledge());
    articles.sort_unstable();
    articles.dedup();
    articles
}

/// Every article that has claims on its subject, by title. Within a topic the claims are in
/// the order of their titles.
pub fn topics(vault: &Vault, an: &Analysis) -> Vec<Topic> {
    let mut topics: Vec<Topic> = Vec::new();
    let mut claims = claims(vault, an);
    claims.sort_by_key(|claim| vault.notes[claim.note].title.to_lowercase());
    for claim in claims {
        for article in articles_of(vault, an, claim.note) {
            match topics.iter_mut().find(|topic| topic.note == article) {
                Some(topic) => topic.claims.push(claim.clone()),
                None => topics.push(Topic {
                    note: article,
                    claims: vec![claim.clone()],
                }),
            }
        }
    }
    topics.sort_by_key(|topic| vault.notes[topic.note].title.to_lowercase());
    topics
}

/// The settings that these topics have statements in, the one with the most statements first.
pub fn settings_of(topics: &[&Topic]) -> Vec<Setting> {
    let mut counted: Vec<(Setting, HashSet<usize>)> = Vec::new();
    for topic in topics {
        for claim in &topic.claims {
            for setting in &claim.settings {
                match counted.iter_mut().find(|(other, _)| other.key() == setting.key()) {
                    Some((_, notes)) => {
                        notes.insert(claim.note);
                    }
                    None => counted.push((setting.clone(), HashSet::from([claim.note]))),
                }
            }
        }
    }
    counted.sort_by(|(a, with_a), (b, with_b)| with_b.len().cmp(&with_a.len()).then_with(|| a.key().cmp(&b.key())));
    counted.into_iter().map(|(setting, _)| setting).collect()
}

/// How many statements a topic has in a setting, for each of [`How::ALL`]. Without a setting,
/// those that name none.
pub fn counts(topic: &Topic, setting: Option<&Setting>) -> [usize; 4] {
    let mut counts = [0; 4];
    for claim in &topic.claims {
        let here = match setting {
            Some(setting) => claim.settings.iter().any(|other| other.key() == setting.key()),
            None => claim.settings.is_empty(),
        };
        if here {
            counts[claim.how.column()] += 1;
        }
    }
    counts
}

/// How far the wiki says where its statements hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count {
    /// The results and open conjectures of the literature.
    pub claims: usize,
    /// Those that name a setting.
    pub placed: usize,
}

pub fn count(vault: &Vault, an: &Analysis) -> Count {
    let claims = claims(vault, an);
    Count {
        claims: claims.len(),
        placed: claims.iter().filter(|claim| !claim.settings.is_empty()).count(),
    }
}

/// The places where something is observed or conjectured and nothing is proved or derived: a
/// topic and a setting, with the statements that are there. These are where to look for an
/// open problem, as far as the wiki can tell.
pub fn gaps(topics: &[Topic]) -> Vec<(usize, Setting, Vec<usize>)> {
    let mut gaps = Vec::new();
    for topic in topics {
        for row in topic.rows() {
            let Some(setting) = row.setting.clone() else { continue };
            if row.cell(How::Proved).is_empty() && row.cell(How::Heuristic).is_empty() {
                let mut open: Vec<usize> = row.cell(How::Empirical).to_vec();
                open.extend(row.cell(How::Conjectured));
                gaps.push((topic.note, setting, open));
            }
        }
    }
    gaps
}
