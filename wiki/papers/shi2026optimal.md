---
type: paper
title: "Optimal Deep Nonparametric Regression with Uniformly Bounded Lipschitz Constants"
authors: ["Jiaxin Shi", "Ziyuan Chen", "Jian Huang", "Hansheng Wang"]
year: 2026
venue: "arXiv preprint"
arxiv: "2611.23979"
summary: Constructs ReLU networks of fixed width whose split spectral norm product stays bounded and which approximate a Hölder target at the depth rate, and shows a penalized least squares estimator attains the minimax prediction rate.
review: draft
---

> [!notation]
> - $s$ — the smoothness index of the target: the Hölder index of the class on the unit cube that the approximation error is measured over.
> - $D$ — the approximation parameter: the depth of the network of Theorem 4.1 grows with $D$ as $D \log(2D)$.
> - $\eta_\star$ — the radius of the adversarial perturbation of Corollary 5.2; the wiki reserves $\eta$ for the learning rate, and the source writes the radius with the Greek letter eta.

## What it shows

- A new norm product, the split spectral norm product (SSNP): for each layer the spectral norm of the submatrix of rows and columns that can be active at once, the product over the layers; it bounds the Lipschitz constant of the network and is tight where the classical spectral norm product and the infinity-norm product of Jiao et al. [2023b] are not (Section 2.2, Eq. (3), Lemma 14).
- An approximation theorem with the norm product held fixed in $D$: for a Hölder target of smoothness $s > d/2+1$ and radius $B_0$ on the unit cube and every approximation parameter $D$, there is a ReLU network of depth of order $D\log(2D)$, of width that depends only on $d$ and $s$, of split spectral norm product at most $\max\{1,B_0\}$ times a constant of $d$ and $s$, with uniform error of order $B_0D^{-s/d}$ (Theorem 4.1). The statement is [[A ReLU network of fixed width and bounded split spectral norm product approximates a Holder target at the rate of depth to the minus smoothness over the dimension]].
- A statistical version: a penalized least squares estimator over ReLU networks, with the SSNP as penalty, attains the minimax prediction rate $n^{-2s/(2s+d)}$ up to a logarithmic factor, with expected norm product and expected Lipschitz constant bounded as the depth grows (Theorem 5.1).
- Two applications: two-stage learning with first-stage estimated covariates, where the prediction error pays a constant times the first-stage mean squared error and the coefficient of that term does not grow with the prescribed network depth (Corollary 5.1), and adversarial robustness: the expected worst-case prediction error under perturbations of radius $\eta_\star$ is at most a constant times the prediction rate plus $\eta_\star^2$, for every $\eta_\star$ (Corollary 5.2). The statement is [[A penalized least squares ReLU estimator has worst-case perturbation error at most the prediction rate plus the squared radius]].

## Limits

- The approximation theorem is for one Hölder class on the unit cube, not for a composition class; the fixed width and the bounded norm product are what the construction preserves, and the depth grows with the accuracy parameter.
- The width lower bound $W_\star \ge d$ of Theorem 5.1 is not made explicit as a function of $d$ and $s$; the paper constructs a width that works but does not prove it is the smallest.
- The results are for the SSNP as the norm product; the paper notes that different representations of the same function have different norm products, and the statistical bounds are in expectation over the sample, not uniform over all networks of the class.
- No lower bound on the width or on the norm product is proved: the paper shows the rate is attainable under a fixed norm product, not that no smaller width or product suffices.