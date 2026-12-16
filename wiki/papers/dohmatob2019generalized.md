---
type: paper
title: "Generalized No Free Lunch Theorem for Adversarial Robustness"
authors: [Elvis Dohmatob]
year: 2019
venue: "International Conference on Machine Learning (ICML) 2019"
arxiv: "1810.04065"
summary: Proves that if each class-conditional distribution satisfies a quadratic transport inequality, every classifier's adversarial accuracy decays after a critical radius set by the concentration scale and clean accuracy.
review: draft
---

## What it shows

- Defines the quadratic transport-cost inequality and the blowup property it implies, and states Marton's lemma that the former implies the latter (Definitions 1 and 2, Lemma 1, Section 2.2).
- Proves that if the class-conditional distribution of a class satisfies the quadratic transport inequality with concentration scale $\kappa_k$, then for perturbations of radius at least the critical value $\kappa_k\sqrt{2\log(1/\operatorname{err}(h\mid k))}$, a classifier's robust accuracy on that class is bounded by the smaller of its standard accuracy and a Gaussian tail that falls with the excess radius over the critical value (Theorem 2, Section 2.3).
- Gives the flat-space corollary for norm-bounded perturbations in dimension $d$, where the critical radius is scaled by a power of $d$, and in particular for $\ell_\infty$ perturbations, where it is scaled by $1/\sqrt{d}$ (Corollary 1).
- Lists classes of conditional distributions satisfying the condition, including log-concave densities on manifolds with a curvature lower bound, elliptical Gaussians, and the volume measure on compact manifolds of positive Ricci curvature, and shows how earlier examples such as the two concentric spheres follow from it (Section 2.5).
- Reports on simulated data and MNIST that adversarial accuracy decays after a phase transition and then exponentially, which the author presents as consistent with the bounds while calling for a more extensive empirical study (Section 4).

## Limits

The theorem is for a threat model given by a metric or norm ball and conditional distributions that satisfy the transport inequality; the author states that extending it to more general distributions and threat models is open (Section 5). The bound is class-conditional and excludes a classifier that is perfect on the class, for which the critical radius is infinite. The empirical part is a single simulated model and one convolutional network on MNIST, and the author describes it as preliminary.

> [!notation]
> - $\kappa_k$ — the concentration scale of the class-conditional distribution of class $k$ in the quadratic transport inequality.
> - $h$ — a classifier.
> - $\operatorname{err}(h\mid k)$ — the standard classification error of $h$ on class $k$.
