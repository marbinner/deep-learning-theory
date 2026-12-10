---
type: paper
title: "Online stochastic gradient descent on non-convex losses from high-dimensional inference"
authors: [Gerard Ben Arous, Reza Gheissari, Aukosh Jagannath]
year: 2021
venue: "Journal of Machine Learning Research 22(106):1-51"
arxiv: "2003.10409"
summary: Defines the information exponent of a rank-one estimation problem and proves nearly matching upper and lower bounds on the number of online SGD samples needed to recover the parameter.
review: draft
---

## What it shows

Let the parameter be a unit vector $\theta^\star$ in $\mathbb{R}^d$, let the population loss depend on the parameter only through its correlation $s(x) = x^\top \theta^\star$, and let the information exponent be the degree of the first non-zero derivative of that function at the equator (Definition 1.2).

- Proves that online spherical SGD from a random start recovers $\theta^\star$ once the number of samples is a suitable multiple of the dimension: with $n = \alpha_d d$ and $\alpha_d$ growing at most polynomially, the correlation tends to one in probability when $\alpha_d$ exceeds a threshold that is constant for $k = 1$, logarithmic for $k = 2$, and $d^{k-2}$ for $k \ge 3$, up to logarithmic factors (Theorem 1.3).
- Proves the matching lower bound: below the same threshold, the correlation stays at zero in probability, uniformly over the run (Theorem 1.4). The thresholds are therefore sharp up to a factor $(\log d)^2$.
- Shows that for information exponent at least two, almost all of the samples are used in the search phase, and the descent to full correlation takes $O(d)$ further steps (Theorem 1.5).
- Applies the classification to single-index regression on Gaussian inputs: the information exponent of a link function is one, two or at least three according to whether its first non-zero Hermite coefficient has degree one, two or more (Corollary 2.2), and phase retrieval has information exponent two (Section 2.1.1).

> [!notation]
> - $s$ — the correlation of a parameter with the truth, $s(x) = x^\top \theta^\star$.
> - $\alpha_d$ — the number of samples per dimension, $\alpha_d = n/d$; the paper writes it `α_N`.
> - $\kappa$ — the information exponent; the paper writes it `k`.

## Limits

- The analysis is for rank-one parameter estimation on the sphere, with a population loss that is a function of the correlation alone; the paper says it expects a similar classification for finite-rank estimation and for the full space with an $\ell^2$ penalty, and leaves both open.
- The results are asymptotic in the dimension, up to logarithmic factors, and require the step-size window and the moment bounds of Assumptions A and B.
- The thresholds are proved for the online algorithm that uses a fresh sample at every step, not for several passes over a fixed sample.
