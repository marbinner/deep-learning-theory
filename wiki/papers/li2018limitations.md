---
type: paper
title: "On the Limitations of First-Order Approximation in GAN Dynamics"
authors: [Jerry Li, Aleksander Madry, John Peebles, Ludwig Schmidt]
year: 2018
venue: "International Conference on Machine Learning (ICML 2018)"
arxiv: "1706.09884"
summary: "Studies GAN dynamics on mixtures of two univariate Gaussians, proves convergence with an optimal discriminator, and reports that first-order updates often fail through mode and discriminator collapse."
review: draft
---

## What it shows

- Introduces GMM-GAN: the data and generator are mixtures of two univariate unit-variance Gaussians with uniform mixing weights, and the discriminator is the indicator of a union of at most two disjoint intervals, which realizes total variation distance on this family (Section 3, Eqs. (2) and (5)).
- Proves that under optimal discriminator updates, when the data means and initial generator means are bounded and separated by $\delta$ (for $\delta$ sufficiently small) and with step size and step count polynomial in $1/\delta$ and $\exp(-C^2)$, the generator distribution is within total variation distance $\delta$ of the data distribution; the proof explicitly rules out mode collapse (Theorem 4.1 and Lemma 4.5).
- Reports experimentally that simultaneous first-order updates, and unrolled discriminator updates, often fail to converge on the same model, exhibiting mode collapse, oscillation or vanishing gradients; even many discriminator steps per generator step do not remove the failures (Sections 1, 4 and 5, Figures 1 and 2).
- Identifies "discriminator collapse": a first-order discriminator update can shrink an interval of positive width to zero when it lies in a region where the generator's density exceeds the data's, after which the interval contributes no generator gradient and never uncollapses (Section 6, Figure 3).

> [!notation]
> - $\delta$ — the target total-variation accuracy and the required separation between the two means in Theorem 4.1; the source uses the same letter for both.
> - $C$ — a bound on the absolute value of the data and initial generator means in Theorem 4.1.

## Limits

- The two modes have equal mixing weight and equal unit variance, so the model has no low-probability mode and cannot test whether imbalance alone destabilizes a shared parameter.
- The convergence theorem is for optimal discriminator updates, an idealization the source says is computationally difficult for neural networks; it gives no convergence theorem for first-order dynamics.
- The failure of first-order dynamics is empirical: the source says it does not prove convergence for them because the simulations show they do not converge (Section 4).
- The source writes the second author's name as Aleksander Mądry in the text and as Aleksander Madry in the arXiv metadata; this note follows the metadata.
