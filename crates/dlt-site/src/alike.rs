//! Conditions that read alike. A condition is written once, and a condition names in
//! `implies` each weaker one on the same part of the setup: that is what lets two statements
//! be put side by side part by part. Nobody reads a list of thousands of conditions before
//! writing one more, so this module finds the few to look at: the conditions on the same part
//! of the setup whose names and summaries use the same words. It is asked when a condition is
//! created (the command `new`), when a change adds one (`change`), and for the list of the
//! pairs that read alike and have no order between them (`conditions --alike`).
//!
//! Two texts are compared by their words. A word counts by how rare it is among the
//! conditions, a word of the name twice, and the likeness of two texts is the cosine of
//! their lists of weights: 0 with no word in common, 1 with the same words. It knows nothing
//! of meaning. "More samples than parameters" and "more parameters than samples" are as
//! alike as two texts can be, and two names for one thing that share no word are not alike
//! at all. It says what to read, and the reader decides.

use std::collections::{BTreeMap, BTreeSet};

use dlt_core::analyze::Analysis;
use dlt_core::model::{Axis, link_prop};
use dlt_core::vault::Vault;
use dlt_search::text::{is_small, stem, words};

/// From this likeness on, a condition that a change adds is pointed out with the one it reads
/// like.
pub const POINTED_OUT: f32 = 0.7;
/// From this likeness on, a pair is listed.
pub const LISTED: f32 = 0.5;
/// From this likeness on, a condition is shown to somebody who writes a new one. Below it the
/// two share a word or two and little else.
pub const WORTH_READING: f32 = 0.25;

/// Whether a word says something about a condition. The small words of the search say
/// nothing, with five exceptions that tell two conditions apart: "no weight decay", "not
/// isotropic", "one hidden layer", "two layers", "more samples than parameters".
fn counts(word: &str) -> bool {
    !is_small(word) || matches!(word, "no" | "not" | "one" | "two" | "more")
}

/// A text as the stems of its words, each with how often it stands there.
fn counted(text: &str, times: f32, into: &mut BTreeMap<String, f32>) {
    for word in words(text) {
        if counts(&word.text) {
            *into.entry(stem(&word.text)).or_insert(0.0) += times;
        }
    }
}

/// The weights of a text, by the number of the word and in that order, with length one.
type Weights = Vec<(u32, f32)>;

fn cosine(a: &Weights, b: &Weights) -> f32 {
    let (mut i, mut j, mut sum) = (0, 0, 0.0);
    while i < a.len() && j < b.len() {
        match a[i].0.cmp(&b[j].0) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                sum += a[i].1 * b[j].1;
                i += 1;
                j += 1;
            }
        }
    }
    sum
}

/// A condition as it is compared.
struct Read {
    note: usize,
    /// The words of its name alone.
    named: Weights,
    /// The words of its name and its summary.
    whole: Weights,
}

/// The words of every condition, weighed, and the order that the wiki records between the
/// conditions.
pub struct Likeness {
    conditions: Vec<Read>,
    /// Each stem with its number and how rare it is among the conditions.
    stems: BTreeMap<String, (u32, f32)>,
    /// How rare a word is that no condition has.
    unseen: f32,
    /// From a condition, the conditions it names in `implies` or `assumes`.
    weaker: BTreeMap<usize, Vec<usize>>,
}

/// Two conditions on one part of the setup that read alike. The first is the one whose name
/// comes first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair {
    pub first: usize,
    pub second: usize,
    /// The first part of the setup that both restrict.
    pub axis: Axis,
    pub likeness: f32,
}

impl Likeness {
    pub fn new(vault: &Vault, an: &Analysis) -> Likeness {
        let notes: Vec<usize> = (0..vault.notes.len()).filter(|&i| !vault.notes[i].axes.is_empty()).collect();
        let texts: Vec<(BTreeMap<String, f32>, BTreeMap<String, f32>)> = notes
            .iter()
            .map(|&i| {
                let note = &vault.notes[i];
                let (mut named, mut whole) = (BTreeMap::new(), BTreeMap::new());
                counted(&note.title, 1.0, &mut named);
                counted(&note.title, 2.0, &mut whole);
                counted(&note.summary, 1.0, &mut whole);
                (named, whole)
            })
            .collect();
        let mut among: BTreeMap<&str, usize> = BTreeMap::new();
        for (_, whole) in &texts {
            for word in whole.keys() {
                *among.entry(word).or_default() += 1;
            }
        }
        let all = notes.len().max(1) as f32;
        let stems: BTreeMap<String, (u32, f32)> = among
            .iter()
            .enumerate()
            .map(|(number, (word, &having))| (word.to_string(), (number as u32, (all / having as f32).ln())))
            .collect();
        let unseen = all.ln().max(1.0);
        let mut likeness = Likeness {
            conditions: Vec::new(),
            stems,
            unseen,
            weaker: BTreeMap::new(),
        };
        likeness.conditions = notes
            .iter()
            .zip(&texts)
            .map(|(&note, (named, whole))| Read {
                note,
                named: likeness.weights(named),
                whole: likeness.weights(whole),
            })
            .collect();
        let (implies, assumes) = (link_prop("implies"), link_prop("assumes"));
        for r in an.relations.iter().filter(|r| r.prop == implies || r.prop == assumes) {
            if !vault.notes[r.from].axes.is_empty() {
                likeness.weaker.entry(r.from).or_default().push(r.to);
            }
        }
        likeness
    }

    /// The weights of a text whose words were counted. A word that no condition has is as
    /// rare as a word can be: it has no number, and it makes the text less like any other.
    fn weights(&self, counts: &BTreeMap<String, f32>) -> Weights {
        let mut weights: Weights = Vec::new();
        let mut square = 0.0;
        for (word, &times) in counts {
            let (number, rare) = match self.stems.get(word) {
                Some(&(number, rare)) => (Some(number), rare),
                None => (None, self.unseen),
            };
            let weight = (1.0 + times.ln()) * rare;
            square += weight * weight;
            if let Some(number) = number {
                weights.push((number, weight));
            }
        }
        let length = square.sqrt();
        if length > 0.0 {
            for (_, weight) in &mut weights {
                *weight /= length;
            }
        }
        weights.sort_by_key(|&(number, _)| number);
        weights
    }

    /// Whether the wiki records an order between two conditions: one names the other in
    /// `implies` or `assumes`, itself or through others.
    pub fn ordered(&self, a: usize, b: usize) -> bool {
        let reaches = |from: usize, to: usize| {
            let mut seen = BTreeSet::from([from]);
            let mut queue = vec![from];
            while let Some(at) = queue.pop() {
                for &next in self.weaker.get(&at).into_iter().flatten() {
                    if next == to {
                        return true;
                    }
                    if seen.insert(next) {
                        queue.push(next);
                    }
                }
            }
            false
        };
        reaches(a, b) || reaches(b, a)
    }

    /// The conditions that read most like a text, the most alike first, each with how alike
    /// it is. `axes` are the parts of the setup that the text is a condition on: only the
    /// conditions on one of them are looked at, or all of them if it names none. A text with
    /// no summary yet, the name of a condition that is about to be written, is compared with
    /// the names as well, so that a long summary does not hide a condition of that name.
    pub fn nearest(&self, vault: &Vault, name: &str, summary: &str, axes: &[Axis], limit: usize) -> Vec<(usize, f32)> {
        let mut counts = BTreeMap::new();
        counted(name, if summary.is_empty() { 1.0 } else { 2.0 }, &mut counts);
        counted(summary, 1.0, &mut counts);
        let asked = self.weights(&counts);
        let mut found: Vec<(usize, f32)> = self
            .conditions
            .iter()
            .filter(|read| vault.notes[read.note].title != name)
            .filter(|read| axes.is_empty() || vault.notes[read.note].axes.iter().any(|axis| axes.contains(axis)))
            .map(|read| {
                let whole = cosine(&asked, &read.whole);
                let likeness = if summary.is_empty() {
                    whole.max(cosine(&asked, &read.named))
                } else {
                    whole
                };
                (read.note, likeness)
            })
            .filter(|&(_, likeness)| likeness > 0.0)
            .collect();
        found.sort_by(|a, b| b.1.total_cmp(&a.1).then(vault.notes[a.0].title.cmp(&vault.notes[b.0].title)));
        found.truncate(limit);
        found
    }

    /// The pairs of conditions that read alike, at least as alike as `least`, and between
    /// which the wiki records no order: the most alike first. Both restrict one of `axes`,
    /// or any one part if `axes` is empty. Two entries of the catalogue are no pair: the
    /// members of a family of models or datasets read alike and are different things.
    pub fn pairs(&self, vault: &Vault, axes: &[Axis], least: f32) -> Vec<Pair> {
        // Each word with the conditions that have it, so that only conditions with a word in
        // common are compared.
        let mut having: BTreeMap<u32, Vec<(usize, f32)>> = BTreeMap::new();
        for (k, read) in self.conditions.iter().enumerate() {
            for &(number, weight) in &read.whole {
                having.entry(number).or_default().push((k, weight));
            }
        }
        let mut pairs = Vec::new();
        // The likeness of one condition to each of the later ones, and which of them it has
        // a word in common with.
        let mut sums = vec![0.0f32; self.conditions.len()];
        let mut met: Vec<usize> = Vec::new();
        for (k, read) in self.conditions.iter().enumerate() {
            for &(number, weight) in &read.whole {
                for &(other, theirs) in &having[&number] {
                    if other > k {
                        if sums[other] == 0.0 {
                            met.push(other);
                        }
                        sums[other] += weight * theirs;
                    }
                }
            }
            met.sort_unstable();
            let first = &vault.notes[read.note];
            for other in met.drain(..) {
                let likeness = std::mem::take(&mut sums[other]);
                let second = &vault.notes[self.conditions[other].note];
                let shared = first
                    .axes
                    .iter()
                    .copied()
                    .find(|axis| second.axes.contains(axis) && (axes.is_empty() || axes.contains(axis)));
                let Some(axis) = shared else { continue };
                if likeness < least || (first.family.is_some() && second.family.is_some()) {
                    continue;
                }
                if !self.ordered(read.note, self.conditions[other].note) {
                    // The one whose name comes first is the first of the pair, on every machine.
                    let (mut a, mut b) = (read.note, self.conditions[other].note);
                    if vault.notes[b].title < vault.notes[a].title {
                        std::mem::swap(&mut a, &mut b);
                    }
                    pairs.push(Pair {
                        first: a,
                        second: b,
                        axis,
                        likeness,
                    });
                }
            }
        }
        pairs.sort_by(|a, b| {
            b.likeness
                .total_cmp(&a.likeness)
                .then(vault.notes[a.first].title.cmp(&vault.notes[b.first].title))
                .then(vault.notes[a.second].title.cmp(&vault.notes[b.second].title))
        });
        pairs
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use dlt_core::analyze::analyze;
    use dlt_core::config::Config;

    use super::*;

    /// A vault of conditions in a temporary folder, removed when the test ends.
    struct Wiki {
        dir: PathBuf,
    }

    impl Wiki {
        fn new(name: &str) -> Wiki {
            let dir = std::env::temp_dir().join(format!("dlt-alike-test-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let wiki = Wiki { dir };
            wiki.write("Home.md", "---\ntype: home\nsummary: Home.\n---\nText.\n");
            wiki.condition(
                "Inputs uniform on the unit sphere",
                "data",
                "The inputs are drawn uniformly from the unit sphere.",
                "",
            );
            wiki.condition(
                "Inputs uniform on the unit sphere in d dimensions",
                "data",
                "The inputs are drawn uniformly from the unit sphere of the input space.",
                "",
            );
            wiki.condition(
                "Isotropic Gaussian covariates",
                "data",
                "The inputs are independent standard normal vectors.",
                "",
            );
            wiki.condition("Bounded labels", "target", "The labels are bounded by a constant.", "");
            wiki.condition(
                "Weight decay",
                "objective",
                "The objective adds a penalty on the squared norm of the weights.",
                "",
            );
            wiki.condition("No weight decay", "objective", "The objective adds no penalty on the weights.", "");
            // The same words as the first, on another part of the setup.
            wiki.condition(
                "Targets uniform on the unit sphere",
                "target",
                "The targets are drawn uniformly from the unit sphere.",
                "",
            );
            wiki
        }

        fn write(&self, rel: &str, content: &str) {
            let path = self.dir.join("wiki").join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }

        fn condition(&self, name: &str, axis: &str, summary: &str, more: &str) {
            self.write(
                &format!("assumptions/{name}.md"),
                &format!("---\ntype: assumption\naxis: {axis}\nsummary: {summary}\n{more}review: draft\n---\n{summary}\n"),
            );
        }

        fn read(&self) -> (Vault, Analysis) {
            let cfg = Config {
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
            };
            let vault = Vault::load(&self.dir.join("wiki"), "wiki").unwrap();
            let an = analyze(&cfg, &vault);
            (vault, an)
        }
    }

    impl Drop for Wiki {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn names(vault: &Vault, pairs: &[Pair]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|pair| (vault.notes[pair.first].title.clone(), vault.notes[pair.second].title.clone()))
            .collect()
    }

    const SPHERE: (&str, &str) = (
        "Inputs uniform on the unit sphere",
        "Inputs uniform on the unit sphere in d dimensions",
    );

    #[test]
    fn conditions_on_one_part_that_read_alike_are_a_pair() {
        let wiki = Wiki::new("pairs");
        let (vault, an) = wiki.read();
        let likeness = Likeness::new(&vault, &an);
        let pairs = likeness.pairs(&vault, &[], LISTED);
        // The two conditions on the sphere come first, and they are alike enough to be
        // pointed out when one of them is added.
        assert_eq!(names(&vault, &pairs)[0], (SPHERE.0.to_string(), SPHERE.1.to_string()));
        assert!(pairs[0].likeness >= POINTED_OUT && pairs[0].likeness < 1.0, "{pairs:?}");
        assert_eq!(pairs[0].axis, Axis::Data);
        // The same words on another part of the setup are another condition.
        assert!(
            names(&vault, &pairs)
                .iter()
                .all(|(a, b)| !a.starts_with("Targets") && !b.starts_with("Targets"))
        );
        // "No" tells two conditions apart: they share words and are not the same text.
        let decay = likeness.nearest(&vault, "Weight decay", "", &[Axis::Objective], 1);
        assert_eq!(vault.notes[decay[0].0].title, "No weight decay");
        assert!(decay[0].1 < 0.99, "{decay:?}");
        // Asked for one part, the pairs of the others are left out.
        assert!(likeness.pairs(&vault, &[Axis::Target], LISTED).is_empty());
        assert_eq!(likeness.pairs(&vault, &[Axis::Data], LISTED)[0], pairs[0]);
    }

    #[test]
    fn a_pair_with_an_order_is_no_longer_listed() {
        let wiki = Wiki::new("order");
        wiki.condition(
            SPHERE.1,
            "data",
            "The inputs are drawn uniformly from the unit sphere of the input space.",
            "implies: [\"[[Inputs uniform on the unit sphere]]\"]\n",
        );
        let (vault, an) = wiki.read();
        let likeness = Likeness::new(&vault, &an);
        let at = |name: &str| vault.notes.iter().position(|note| note.title == name).unwrap();
        assert!(likeness.ordered(at(SPHERE.0), at(SPHERE.1)) && likeness.ordered(at(SPHERE.1), at(SPHERE.0)));
        assert!(!likeness.ordered(at(SPHERE.0), at("Isotropic Gaussian covariates")));
        let pairs = likeness.pairs(&vault, &[], LISTED);
        assert!(
            !names(&vault, &pairs).contains(&(SPHERE.0.to_string(), SPHERE.1.to_string())),
            "{pairs:?}"
        );
    }

    #[test]
    fn the_conditions_nearest_to_a_new_name_are_found() {
        let wiki = Wiki::new("nearest");
        let (vault, an) = wiki.read();
        let likeness = Likeness::new(&vault, &an);
        let near = |name: &str, axes: &[Axis]| -> Vec<String> {
            likeness
                .nearest(&vault, name, "", axes, 2)
                .into_iter()
                .map(|(note, _)| vault.notes[note].title.clone())
                .collect()
        };
        // Other words for a condition that exists, and words in another order.
        assert_eq!(near("Uniform inputs on a sphere", &[Axis::Data]), [SPHERE.0, SPHERE.1]);
        // Only the conditions on the part that was asked for.
        assert_eq!(
            near("Uniform inputs on a sphere", &[Axis::Target]),
            ["Targets uniform on the unit sphere"]
        );
        // A condition is not near itself, and a name with no word of any condition is near none.
        assert_eq!(near(SPHERE.0, &[Axis::Data])[0], SPHERE.1);
        assert!(near("Polynomial activation", &[]).is_empty());
    }
}
