---
type: paper
title: "The Implicit Bias of Normalized Momentum Mirror Descent for Separable Linear Classification"
authors: [Yixuan Yang, Gao Huang, Xiangkun Wu, Song Li]
year: 2026
venue: "arXiv preprint"
arxiv: "2612.14387"
summary: Proves that normalized momentum mirror flow and descent on separable linear classification converge in direction to the maximum-margin classifier of the mirror geometry, with rates for the directional error and the margin gap.
review: draft
---

## What it shows

- For separable binary linear classification with an exponentially tailed loss and an absolutely homogeneous smoothed mirror potential, normalized momentum mirror flow with every moving-average time scale has a global solution from every finite initialization (Proposition 1), and its normalized weights converge in direction to the maximum-margin direction of the mirror norm, with a directional error and a margin gap that fall at rates the source tabulates: like $\log(\mathrm{e}+t)/(1+t)$ and its square root at degree two, and like $(1+t)^{-1/(L-1)}$ and its square root above it (Theorem 1).
- Normalized momentum mirror descent, which normalizes each gradient by its exact dual norm and then averages with a constant momentum parameter, converges in direction to the same maximum-margin direction for every momentum parameter and every polynomial step size with exponent in $(0, 1]$, with rates that decay polynomially in the step-count exponent for exponent below one and logarithmically at exponent one (Theorem 2); normalized mirror descent is the case of no momentum (Corollary 1), so momentum changes the trajectory but neither the selected direction nor the rates.
- The margin guarantee transfers from the smoothed potential to the base potential with an additional error of the order of the smoothing parameter (Corollary 2).
- The variant that averages the raw gradients before normalizing them reaches the same direction under an additional relative curvature condition, with a tracking error; for the logistic and exponential losses it selects the same direction, and normalization before momentum has the sharper directional rate at degree two and step exponent below one half (Theorem E.3 and Remark 3).
- Experiments on separable linear models corroborate the predictions: the selected direction is the one of the training geometry, momentum changes the transient but not the direction, and a smaller step-size exponent decays faster; experiments on two-layer ReLU networks on binary tasks from MNIST and CIFAR-10 report the normalized margin consistently largest for the potential the iterates are trained with, intermediate for a second potential and smallest for a third, an ordering consistent across datasets and training regimes.

## Limits

The theory is for full-batch updates, binary classification and a linear predictor; minibatch training, multiclass classification, non-separable data and networks beyond the experiments are left open by the source. The rates are proved for the smoothed potential; the base potential is covered only through the transfer of Corollary 2, and the unsmoothed $\ell_p^p$ potentials need the additional conditions of Appendix F. The network experiments are observations, not theorems.
