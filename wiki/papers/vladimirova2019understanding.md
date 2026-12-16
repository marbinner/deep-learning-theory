---
type: paper
title: "Understanding Priors in Bayesian Neural Networks at the Unit Level"
authors: [Mariia Vladimirova, Jakob Verbeek, Pablo Mesejo, Julyan Arbel]
year: 2019
venue: "Proceedings of the 36th International Conference on Machine Learning (PMLR 97)"
arxiv: "1810.05193"
summary: Proves that in a deep Bayesian network with independent Gaussian weights the marginal prior of every hidden unit is sub-Weibull with tail parameter half its layer index, so the induced prior grows heavier tailed with depth.
review: draft
---

## What it shows

- Proves, in Theorem 3.1, that for a feedforward Bayesian neural network with independent centred Gaussian weights of a common variance, including biases, and an activation with the extended envelope property of Definition 3.1, the marginal prior distribution of any unit, pre- or post-nonlinearity, of the $\ell$-th hidden layer is sub-Weibull with optimal tail parameter $\theta = \ell/2$.
- Notes in Remark 3.1 that for a bounded activation such as the sigmoid or the tanh the units are bounded and therefore sub-Gaussian, and in Remark 3.2 that normalization operations do not change the tail parameter.
- Gives an interpretation of the tail growth as a regularization effect at the level of units: a MAP estimate under the induced prior penalizes the units with norms matched to the sub-Weibull geometry of each layer (Section 4).

## Limits

- The theorem is about the marginal prior at a fixed input, before any training or conditioning on labels; the paper does not compute the posterior or connect the tails to generalization, only suggesting the regularization reading (Sections 4 and 6).
- The weights share one variance across layers, and the biases are included in the same Gaussian; per-layer variances, as in scaled initializations, are not covered.
- The tail statement is about optimality of the sub-Weibull parameter through the moment growth $\lVert X \rVert_k \asymp k^\theta$, not an exact density.
