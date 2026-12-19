---
type: paper
title: "Critical Learning Periods Emerge Even in Deep Linear Networks"
authors: [Michael Kleinman, Alessandro Achille, Stefano Soatto]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024, Spotlight"
arxiv: "2308.12221"
summary: "Shows that deep linear networks display critical learning periods: an early gating deficit on one pathway makes the other pathway learn all the features, and pre-training on a higher-rank task damages generalization."
review: draft
---

## What it shows

- In a multi-pathway deep linear network trained on a hierarchical task, a gating deficit to one pathway over the first epochs makes every feature be learned by the other pathway, while a deficit applied late has a negligible effect; the competition between the pathways and the critical period grow with the depth (Sections 3.2--3.3, Figures 1--3). See [[Early epochs decide the learned features in a deep linear network]] and [[A deficit applied late in training leaves the outcome unchanged]].
- The learning of each singular mode follows the scalar differential equation (Eq. 7) that the gradient flow of the multi-pathway loss gives in the continuous-time limit, and the integrated equation matches the SGD dynamics before, during and after the deficit.
- In matrix completion parameterized by a deep linear factorization, pre-training on a higher-rank task before training on a lower-rank one impairs the generalization to the unobserved entries of the final task, and the effect grows with the depth of the factorization; a depth-1 parameterization is unaffected (Section 4, Figures 4--6).
- The same gating deficits applied to nonlinear networks with tanh or ReLU activations show the same early-only sensitivity (Figures 11 and 12 of the source).

## Limits

- The exact results are for the linear models and their continuous-time limits: the matrix-completion equations describe batch gradient descent on the observed entries, and the match with the matrix-completion runs is numerical, not a proof about the runs of Section 4.
- The paper's account of why the effect is stronger at greater depth is the depth-dependent exponent of the singular-value equation (Eq. 10), which amplifies the early differences; it does not extend the analysis to nonlinear networks, where the same behaviour is reported only from simulations.