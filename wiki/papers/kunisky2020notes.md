---
type: paper
title: "Notes on Computational Hardness of Hypothesis Testing: Predictions using the Low-Degree Likelihood Ratio"
authors: [Dmitriy Kunisky, Alexander S. Wein, Afonso S. Bandeira]
year: 2019
venue: "arXiv preprint"
arxiv: "1907.11636"
summary: "Surveys the low-degree method for predicting computational hardness of high-dimensional hypothesis testing, from the low-degree likelihood ratio to spiked tensor and Wigner examples."
review: draft
---

## What it shows

The notes introduce the **low-degree likelihood ratio**: the orthogonal projection of the likelihood ratio of a planted and a null distribution onto the polynomials of degree at most $D$ in the coordinates of the observation (Definition 1.14). Its $L^2$ norm under the null is the largest expected value of a degree-$D$ polynomial normalized to have second moment one under the null (Proposition 1.15), and the notes state the informal **low-degree conjecture** that if this norm stays bounded at degree $D$ growing slightly faster than $\log$ of the problem size, no polynomial-time test strongly distinguishes the two distributions (Conjecture 1.16).

- Defines the additive Gaussian noise model: under the planted distribution the observation is a signal drawn from a prior plus independent standard Gaussian noise, and under the null it is the noise alone (Definition 2.1). In this model the squared norm of the degree-$D$ low-degree likelihood ratio equals the expectation over two independent signal draws of the degree-$D$ truncation of $\exp\langle \Xi^1,\Xi^2\rangle$ (Theorem 2.6).
- Applies the calculation to the order-$k$ spiked tensor model with a Rademacher spike prior: when the signal-to-noise parameter is below a constant times $d^{-k/4}D^{(2-k)/4}$ the norm stays bounded, and when it is above a larger constant times the same rate, with $D=\omega(1)$ and $D\le (2/k)d$ for all sufficiently large $d$, the norm diverges (Theorem 3.3). The notes interpret this as a predicted tradeoff between degree and runtime.
- Analyses the spiked Wigner matrix model, where PCA succeeds above its threshold (Theorem 3.6 and Corollary 3.7), and proves that for spike priors with a local Chernoff bound and a norm bound the low-degree likelihood ratio stays bounded below that threshold for $D=o(d/\log d)$ (Theorem 3.9).
- Gives formal consequences: distinguishing by thresholding a low-degree polynomial forces the low-degree likelihood ratio to grow (Theorem 4.3), and a spectral method whose entries are low-degree polynomials forces growth at logarithmic degree (Theorem 4.4).
- Reviews applications to planted clique, community detection, the spiked tensor and spiked Wishart models, and sparse PCA (Section 4.2.5), and discusses limitations including non-robust algorithms such as Gaussian elimination on XOR-SAT (Section 4.2.1).

## Limits

- The low-degree conjecture is informal, and the notes state that the link between bounded low-degree likelihood ratio and the absence of polynomial-time algorithms is a conjecture, not a theorem (Conjecture 1.16 and Section 4.2.4).
- The formal results bound low-degree polynomials and certain spectral methods; they do not rule out all polynomial-time algorithms, and the notes discuss non-robust algorithms such as Gaussian elimination that evade the prediction (Section 4.2.1).
- The notes use polynomial degree rather than the coordinate degree of Hopkins's thesis, and say that no natural problem is known where the distinction matters (Section 4.2.4).
- The low-degree analysis of the spiked Wigner model below the PCA threshold assumes a local Chernoff bound and a bound on the squared norm of the spike prior (Theorem 3.9).

> [!notation]
> - $D$ — the degree of the low-degree likelihood ratio, the largest total degree in the coordinates of the observation.
> - $\Xi$ — the signal vector of the additive Gaussian noise model, drawn from its prior; $\Xi^1$ and $\Xi^2$ are two independent draws.
> - $\omega$ — the order-of-growth symbol: a quantity that grows faster than any constant.
