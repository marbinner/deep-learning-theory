---
type: paper
title: "Sorting out Lipschitz function approximation"
authors: [Cem Anil, James Lucas, Roger Grosse]
year: 2019
venue: "International Conference on Machine Learning (ICML 2019), PMLR 97:291-301"
arxiv: "1811.05381"
summary: Shows that norm-constrained networks with monotone 1-Lipschitz activations cannot represent functions with gradient norm one everywhere unless linear, and that norm-constrained GroupSort networks are universal.
review: draft
---

## What it shows

- A neural net $f:\mathbb{R}^n\to\mathbb{R}$ with matrix 2-norm constrained weights ($\lVert W\rVert_2\le 1$) and 1-Lipschitz, element-wise, monotonic activation functions whose gradient has Euclidean norm one almost everywhere is linear (Theorem 1). As a special case, 2-norm-constrained ReLU networks cannot represent the absolute value function (Section 3).
- A scalar-valued network built with matrix 2-norm constrained weights and with gradient norm one almost everywhere can have each weight matrix replaced, without changing the function, by a matrix whose singular values all equal one (Theorem 2).
- The GroupSort activation separates pre-activations into groups, sorts each group, and outputs the combined vector; its Jacobian is a permutation matrix, so it is 1-Lipschitz and preserves every vector norm (Section 4.1).
- A restricted Stone-Weierstrass theorem for a lattice of 1-Lipschitz functions implies that the class of fully connected networks whose first weight matrix has mixed norm one, all other weight matrices have induced infinity norm one, and whose GroupSort activations have group size two is dense in the real-valued 1-Lipschitz functions on a closed and bounded subset of $\mathbb{R}^n$ with the $L_p$ metric (Theorem 3 and Lemma 1).
- The paper notes that its construction fails for 2-norm constrained weights and leaves open whether 2-norm constrained GroupSort networks are universal (after Theorem 3).
- Empirically, norm-constrained GroupSort networks estimate Wasserstein distances more tightly than their ReLU counterparts, and classifiers with GroupSort achieve provable adversarial robustness with little cost to accuracy (Section 7 and Abstract).

## Limits

- The universality theorem is for scalar-valued networks and for the stated mixed and infinity norm constraints on the weights; it does not cover 2-norm constrained GroupSort networks.
- The impossibility result of Theorem 1 requires the gradient norm to equal one almost everywhere in addition to the architectural constraints; it does not say that every non-linear function of a norm-constrained monotone-activation network is impossible, only that such a network cannot represent a function with gradient norm one almost everywhere unless it is linear.
- The empirical comparisons are on the synthetic distributions and datasets of Section 7 and its appendices, not a guarantee for all training procedures.
