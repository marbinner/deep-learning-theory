---
type: paper
title: "Mining Invariance from Nonlinear Multi-Environment Data: Binary Classification"
authors: [Austin Goddard, Kang Du, Yu Xiang]
year: 2024
venue: "2024 IEEE International Symposium on Information Theory (ISIT), pp. 190-195"
arxiv: "2404.15245"
doi: 10.1109/ISIT57864.2024.10619423
summary: "Defines the binary invariant matching property for nonlinear multi-environment binary classification, gives sufficient conditions for an invariant representation under general interventions, and proposes a heuristic estimator."
review: draft
---

## What it shows

- Sets up multi-environment binary classification with a binary label and predictors, allowing the structural assignment of the label and the noise distributions to change across environments (Section II, Equations (1)-(3)).
- Defines the binary invariant matching property (bIMP): a pair of a coordinate and a predictor subset satisfies it if the conditional expectation of that coordinate given the subset and the label does not depend on the environment and the conditional expectation of the label given the subset is recovered by the ratio in Equation (8) for all observed environments (Definition 1).
- Gives sufficient conditions for the bIMP (Proposition 1) and proves that if a pair satisfies it, then the representation formed from the subset and the conditional expectation of the coordinate given the subset yields the same conditional distribution of the label given the representation in every observed environment (Theorem 1).
- Gives a causal interpretation: under a structural causal model whose assignments may change across environments, the bIMP holds if the coordinate follows an additive noise assignment with the subset and the label as parents, and the remaining predictors contain only non-descendants of the coordinate (Corollary 1).
- Notes that in practice invariance can only be tested on the training environments, so the training set must contain at least two environments (Section V), and proposes a test and estimator using the bIMP (Algorithms 1 and 2).
- Reports synthetic and two real-data experiments (census and mushroom) in which the bIMP method outperforms logistic regression and an ICP baseline in several test environments (Section VI, Tables I and II).

## Limits

- The theorem guarantees invariance over the observed environments under the stated structural conditions; it gives no guarantee that the selected representation predicts well in an unseen test environment, and the paper says so explicitly (Section V).
- The practical method uses an approximate invariance test and a heuristic prediction-score filter; the source lists erroneously accepted pairs under nonlinear invariance tests, computational cost and model misspecification as open challenges (Remark 2).
- The paper does not prove that two environments identify a unique nonlinear predictor, and the experimental evidence is limited to one synthetic setting and two real datasets.
