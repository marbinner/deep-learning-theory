---
type: paper
title: "Invariant Ancestry Search"
authors: [Phillip B. Mogensen, Nikolaj Thams, Jonas Peters]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning (PMLR 162), pp. 15832-15857"
arxiv: "2202.00913"
doi:
url: "https://proceedings.mlr.press/v162/mogensen22a.html"
summary: "Shows that invariant causal prediction can return a strict subset of the causal parents, or the empty set, when environments affect few mechanisms, and proposes invariant ancestry search as an invariant superset contained in the ancestors."
review: draft
---

## What it shows

- Defines an invariant set of predictors as a subset of predictors that renders the response independent of the environment conditional on that subset, and defines the oracle output of invariant causal prediction (ICP) as the intersection of all invariant sets (Section 2.2, Equation (1)).
- Characterizes the oracle output of ICP in a faithful acyclic structural causal model with an exogenous environment variable: it is the set of causal parents of the response that are either children of the environment or parents of ancestors of the response that are children of the environment (Proposition 4.1, under Assumption 2.1 and with the environment not a parent of the response). The paper notes that the output is small or empty when environments act on too few variables or on uninformative ones (Section 2.2).
- Defines minimally invariant sets and the invariant ancestry search (IAS) output, the union of all minimally invariant sets (Definition 3.1, Equation (2)).
- Proves that the IAS output is contained in the ancestors of the response (Proposition 3.3) and is an invariant set that contains the ICP output, with equality if and only if the ICP output is invariant (Proposition 3.4, under the environment not being a parent of the response).
- Gives tests for minimal invariance and an estimator with an asymptotic guarantee that it is contained in the ancestors with probability at least one minus the significance level, assuming the invariance test has asymptotic level and power (Theorem 5.1, Theorem 5.2), and a bounded-size variant (Proposition 5.4, Theorem 5.5).
- Reports oracle simulations on random DAGs, finite-sample simulations on linear Gaussian structural causal models, and a gene-perturbation data analysis (Sections 6.1-6.3); in the oracle simulations with two environments (observational and interventional), the IAS output is often strictly larger than the ICP output and more so when fewer nodes are intervened on, while in the finite-sample simulations, when the oracle outputs differ, the estimated IAS output has higher average Jaccard similarity to the ancestors than the estimated ICP output.

## Limits

- The population results are oracle statements about a known causal graph or an invariance oracle, not a count of the environments sufficient to recover a nonlinear predictor; the data guarantees are asymptotic and require an invariance test with asymptotic level and power (Theorem 5.2).
- The model assumes causal sufficiency (all variables observed), faithfulness, acyclicity and an exogenous environment variable (Assumption 2.1); extensions to hidden variables and to non-exogenous environments are given in Section 7, with some results changed.
- The output is a set of causal ancestors, not a predictor or a representation, and the source leaves finite-sample guarantees, convergence rates and the complexity of computing the output open (Section 8).
