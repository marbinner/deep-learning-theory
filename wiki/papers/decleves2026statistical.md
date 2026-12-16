---
type: paper
title: "Statistical Benefits of Fine-Tuning from Pretrained Initialization in Diagonal Linear Networks"
authors: [Alexandre Declèves, Etienne Boursier, Nicolas Flammarion]
year: 2026
venue: arXiv preprint
arxiv: "2609.34756"
summary: Shows that fine-tuning a diagonal linear network from a nonzero pretrained predictor selects an interpolant whose leading limit depends on the signed support of that predictor, and derives noisy and noiseless sparse-recovery guarantees.
review: draft
---

## What it shows

- In sparse linear regression with an independent Gaussian design, if the gradient flow of a two-layer diagonal linear network from a nonzero pretrained predictor with vanishing layer imbalance converges to an interpolator, that interpolator minimizes the Bregman divergence of the hyperbolic entropy from the pretrained predictor (Section 3.2, Eq. 4).
- As the layer imbalance vanishes with the pretrained predictor fixed, the Bregman divergence divided by half the logarithm of the inverse imbalance converges to a penalty that charges the usual $\ell_1$ cost outside the pretrained support, zero leading cost on inherited coordinates whose signs are preserved, and twice the coefficient magnitude on inherited coordinates whose signs are reversed; the pretrained magnitudes appear only at second order (Proposition 2, Section 4.1).
- In the noiseless setting, when the design is Gaussian and the target is sparse, the true predictor is the unique minimizer of that leading penalty and the limits of the gradient-flow endpoints recover it with high probability once the sample size exceeds a constant times the target sparsity, the number of inherited false positives, the number of missing or wrongly signed true coordinates times the logarithm of the dimension, and the logarithm of the inverse failure probability (Theorem 1, Section 4.1).
- In the noisy balanced low-noise regime, the limiting saddle-to-saddle trajectory with an ideal or gradient-calibrated early-stopping rule recovers all true coordinates before proposing a new false positive, while inherited false positives may remain; the sample-size requirement includes extra terms in the missing and false-positive counts that the authors conjecture can be removed (Theorems 2 and 3, Sections 4.2 and 4.3).
- The paper compares the fine-tuning guarantees with a weighted-Lasso benchmark that uses the pretrained support explicitly through a smaller $\ell_1$ weight (Proposition 1 and Section 4.4).

## Limits

- The model is a two-layer diagonal linear network on sparse linear regression with an independent Gaussian design; the main noisy guarantees use a balanced low-noise regime on the nonzero coefficients and noise.
- The terminal interpolant is characterized only when the gradient flow converges to an interpolator; the noisy recovery results concern the limiting saddle-to-saddle trajectory as the layer imbalance vanishes and use ideal or oracle-calibrated stopping rules.
- The authors state that extending the recovery analysis to correlated designs, finite layer imbalance and sharper trajectory bounds remains open (Sections 4.2 and 5).
