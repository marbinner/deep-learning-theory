//! Experiments: computations that stand behind statements of the wiki.
//!
//! A statement note names an experiment in its `experiment` property. The experiment measures
//! some numbers and says what each of them must be for the statement to hold. It is run when
//! the site is built, which shows the numbers on the statement's page, and again on every
//! change to the repository, which fails if a number is no longer what the statement says.
//!
//! An experiment takes no arguments and draws everything random from a fixed seed, so it
//! gives the same numbers on every machine.

mod adam_twin;
mod condensation_orientations;
mod constrained_trajectory;
mod curvature_after_spike;
mod deep_linear_rank;
mod dependent_inputs;
mod escape_with_decay;
mod feature_ansatz;
mod integrate;
mod landscape_from_curve;
mod layer_balance;
pub mod learnability;
mod least_squares_limit;
mod linear_state_rank;
mod linear_twin;
mod loss_curve_bound;
mod loss_curve_data_rank;
mod loss_curve_every_run;
mod mode_connectivity;
mod mode_connectivity_mean_field;
mod narrow_twin;
mod neuron_dynamics;
pub mod neuron_growth;
mod nonlinear_state_rank;
pub mod onset;
mod pinned_norm_delay;
mod planted_delay;
mod predictive_numbers;
mod price_of_direction;
mod probe_derivatives;
mod product_learning_time;
mod random_delay;
mod random_time_at_high_exponent;
mod resolution_limited;
mod reweighted_part;
mod saddle_to_saddle;
mod search_by_width;
mod small_transformer;
mod spurious_minima;
mod staircase_overfitting;
mod symmetry_alignment;
mod training_path_dimension;
mod training_paths_with_many_dimensions;
mod weak_tensor_iteration;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

pub struct Experiment {
    /// The name by which a note asks for the experiment.
    pub id: &'static str,
    /// What is compared with what. `*p*` sets a variable in italics.
    pub title: &'static str,
    /// What is computed, in enough detail to repeat it without reading the code.
    pub method: &'static str,
    /// The file that holds the experiment, from the root of the repository.
    pub file: &'static str,
    pub run: fn() -> Vec<Finding>,
}

/// One number that the experiment measured, and what it has to be.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// What was measured. `*p*` sets a variable in italics.
    pub name: String,
    pub value: f64,
    pub expected: Expected,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Expected {
    /// The value, give or take `within`.
    Near {
        value: f64,
        within: f64,
    },
    AtMost(f64),
    AtLeast(f64),
}

impl Finding {
    pub fn holds(&self) -> bool {
        match self.expected {
            Expected::Near { value, within } => (self.value - value).abs() <= within,
            Expected::AtMost(bound) => self.value <= bound,
            Expected::AtLeast(bound) => self.value >= bound,
        }
    }

    /// What the number has to be, in words.
    pub fn expected_text(&self) -> String {
        match self.expected {
            Expected::Near { value, within } => format!("{}, within {}", number(value), number(within)),
            Expected::AtMost(bound) => format!("at most {}", number(bound)),
            Expected::AtLeast(bound) => format!("at least {}", number(bound)),
        }
    }
}

static EXPERIMENTS: [&Experiment; 55] = [
    &neuron_dynamics::EXPERIMENT,
    &linear_twin::EXPERIMENT,
    &adam_twin::EXPERIMENT,
    &narrow_twin::EXPERIMENT,
    &reweighted_part::EXPERIMENT,
    &least_squares_limit::EXPERIMENT,
    &learnability::EXPERIMENT,
    &onset::EXPERIMENT,
    &onset::bias::EXPERIMENT,
    &onset::data::EXPERIMENT,
    &onset::cubic::EXPERIMENT,
    &onset::rotated::EXPERIMENT,
    &onset::rotated::width::EXPERIMENT,
    &staircase_overfitting::EXPERIMENT,
    &symmetry_alignment::EXPERIMENT,
    &condensation_orientations::EXPERIMENT,
    &neuron_growth::EXPERIMENT,
    &neuron_growth::competition::EXPERIMENT,
    &neuron_growth::sequence::EXPERIMENT,
    &neuron_growth::sequence::recursive::EXPERIMENT,
    &neuron_growth::geometry::EXPERIMENT,
    &neuron_growth::clouds::EXPERIMENT,
    &neuron_growth::clouds::transfer::EXPERIMENT,
    &neuron_growth::clouds::transfer::selection::EXPERIMENT,
    &neuron_growth::width::EXPERIMENT,
    &constrained_trajectory::EXPERIMENT,
    &saddle_to_saddle::EXPERIMENT,
    &probe_derivatives::EXPERIMENT,
    &product_learning_time::EXPERIMENT,
    &dependent_inputs::EXPERIMENT,
    &random_delay::EXPERIMENT,
    &planted_delay::EXPERIMENT,
    &predictive_numbers::EXPERIMENT,
    &training_path_dimension::EXPERIMENT,
    &training_paths_with_many_dimensions::EXPERIMENT,
    &linear_state_rank::EXPERIMENT,
    &nonlinear_state_rank::EXPERIMENT,
    &loss_curve_data_rank::EXPERIMENT,
    &loss_curve_every_run::EXPERIMENT,
    &deep_linear_rank::EXPERIMENT,
    &random_time_at_high_exponent::EXPERIMENT,
    &search_by_width::EXPERIMENT,
    &weak_tensor_iteration::EXPERIMENT,
    &resolution_limited::EXPERIMENT,
    &feature_ansatz::EXPERIMENT,
    &spurious_minima::EXPERIMENT,
    &mode_connectivity::EXPERIMENT,
    &mode_connectivity_mean_field::EXPERIMENT,
    &pinned_norm_delay::EXPERIMENT,
    &curvature_after_spike::EXPERIMENT,
    &landscape_from_curve::EXPERIMENT,
    &price_of_direction::EXPERIMENT,
    &layer_balance::EXPERIMENT,
    &escape_with_decay::EXPERIMENT,
    &loss_curve_bound::EXPERIMENT,
];

pub fn all() -> &'static [&'static Experiment] {
    &EXPERIMENTS
}

pub fn find(id: &str) -> Option<&'static Experiment> {
    EXPERIMENTS.iter().copied().find(|experiment| experiment.id == id)
}

/// What each experiment found, by its name.
type Found = Mutex<BTreeMap<&'static str, Arc<Vec<Finding>>>>;

impl Experiment {
    /// What the experiment finds. It is run once and remembered: it always finds the same.
    pub fn findings(&self) -> Arc<Vec<Finding>> {
        static FOUND: OnceLock<Found> = OnceLock::new();
        let found = FOUND.get_or_init(Default::default);
        if let Some(known) = found.lock().unwrap().get(self.id) {
            return known.clone();
        }
        let findings = Arc::new((self.run)());
        found.lock().unwrap().insert(self.id, findings.clone());
        findings
    }
}

/// A number to three significant digits, which is what a comparison within a few per cent
/// needs to be read.
pub fn number(value: f64) -> String {
    if value.is_nan() {
        return "not a number".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "∞" } else { "−∞" }.to_string();
    }
    if value == 0.0 {
        return "0".to_string();
    }
    let size = value.abs().log10().floor();
    if !(-5.0..6.0).contains(&size) {
        return format!("{value:.2e}");
    }
    format!("{value:.*}", (2.0 - size).max(0.0) as usize)
}

/// Text with its variables in italics, as HTML.
pub fn italics(text: &str) -> String {
    dlt_figures::chart::marked(text, "<i>", "</i>")
}

/// Text without the marks around its variables.
pub fn plain(text: &str) -> String {
    text.replace('*', "")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(value: f64, expected: Expected) -> Finding {
        Finding {
            name: "a number".to_string(),
            value,
            expected,
        }
    }

    #[test]
    fn a_finding_holds_when_the_number_is_what_was_expected() {
        let near = Expected::Near { value: 2.0, within: 0.1 };
        assert!(finding(2.05, near).holds() && finding(1.95, near).holds());
        assert!(!finding(2.2, near).holds() && !finding(f64::NAN, near).holds());
        assert!(finding(1.0, Expected::AtMost(1.0)).holds() && !finding(1.1, Expected::AtMost(1.0)).holds());
        assert!(finding(1.0, Expected::AtLeast(1.0)).holds() && !finding(0.9, Expected::AtLeast(1.0)).holds());
        assert_eq!(finding(0.0, near).expected_text(), "2.00, within 0.100");
        assert_eq!(finding(0.0, Expected::AtMost(12.34)).expected_text(), "at most 12.3");
    }

    #[test]
    fn numbers_keep_three_digits() {
        let written = [0.0167, 0.3399, 1.0, 12.34, 412.7, -0.05, 0.0, 2.5e7, 3.0e-7].map(number);
        assert_eq!(
            written,
            ["0.0167", "0.340", "1.00", "12.3", "413", "-0.0500", "0", "2.50e7", "3.00e-7"]
        );
        assert_eq!(number(f64::INFINITY), "∞");
        assert_eq!(number(f64::NAN), "not a number");
    }

    #[test]
    fn experiments_are_found_by_name_and_described() {
        let mut ids: Vec<&str> = all().iter().map(|experiment| experiment.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all().len(), "two experiments share a name");
        for experiment in all() {
            assert!(std::ptr::eq(find(experiment.id).unwrap(), *experiment));
            assert!(
                experiment
                    .id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            );
            assert!(!experiment.title.is_empty() && experiment.method.len() > 80);
            assert!(experiment.file.starts_with("crates/dlt-experiments/src/") && experiment.file.ends_with(".rs"));
        }
        assert!(find("no-such-experiment").is_none());
        assert_eq!(italics("risk at *p* < *n*"), "risk at <i>p</i> &lt; <i>n</i>");
        assert_eq!(plain("risk at *p* < *n*"), "risk at p < n");
    }

    /// The test that reruns every experiment: each must find what its statement says, and
    /// the same on a second run.
    #[test]
    fn every_experiment_finds_what_its_statement_says() {
        for experiment in all() {
            let findings = (experiment.run)();
            assert!(!findings.is_empty(), "{} measures nothing", experiment.id);
            for finding in &findings {
                assert!(
                    finding.holds(),
                    "{}: {} is {}, expected {}",
                    experiment.id,
                    plain(&finding.name),
                    finding.value,
                    finding.expected_text()
                );
            }
            assert_eq!(
                *experiment.findings(),
                findings,
                "{} is not the same on a second run",
                experiment.id
            );
        }
    }
}
