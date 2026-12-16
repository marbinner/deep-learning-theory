---
type: paper
title: "Invariant Causal Prediction for Nonlinear Models"
authors: [Christina Heinze-Deml, Jonas Peters, Nicolai Meinshausen]
year: 2018
venue: "Journal of Causal Inference, 6(2)"
arxiv: "1706.08576"
doi: 10.1515/jci-2017-0016
summary: "Extends invariant causal prediction to nonlinear and nonparametric models through conditional independence tests, gives a coverage guarantee under valid tests, and evaluates several tests on simulated and real data."
review: draft
---

## What it shows

- Defines environmental variables as variables that are neither descendants nor parents of the target in the causal DAG, and formulates invariance of a predictor set as conditional independence of the target and the environment given that set (Definition 1, Equation (3)); the true causal parent set satisfies it (Equation (2)).
- Defines the nonlinear ICP estimate as the intersection of all predictor sets for which conditional independence of target and environment is not rejected, and shows that if the test rejects the true parental set with probability at most the significance level, then the estimate is contained in the true parental set with probability at least one minus that level (Equations (4)-(5)).
- Gives examples in which linear ICP fails on nonlinear data: in Example 3 it selects an ancestor instead of the direct causes, and in Example 4 a fine-tuned nonlinear model makes a set including a descendant the only linearly invariant set (Section 2.1).
- Presents and compares nonlinear conditional independence tests, including kernel tests, residual prediction tests and invariant residual distribution tests, and evaluates their type I error and power in simulations (Section 3 and Section 4).
- Reports that the performance of all approaches depends critically on the true causal structure and that achieving high power becomes challenging when the parental set includes more than two variables; discusses the fertility-rate application and defining sets (Section 2.2, Section 4, Section 5).

## Limits

- The coverage guarantee of nonlinear ICP assumes a test of conditional independence that controls the type I error rate for the true parent set; in the general nonparametric case the paper notes that no nontrivial conditional independence test is known to have level below the nominal significance level asymptotically (Section 1.4), so the tests are evaluated empirically.
- The method assumes a structural causal model with independent noise and no hidden variables (Section 1.1), and the paper does not give a count of the environments sufficient to identify the parents or a nonlinear predictor; it studies the behavior of several tests on chosen simulation settings.
- The empirical results are simulation studies and one observational fertility dataset, not a theorem about arbitrary nonlinear models or environment families.
