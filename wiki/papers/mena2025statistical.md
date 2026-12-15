---
type: paper
title: "Statistical Properties of Rectified Flow"
authors: [Gonzalo Mena, Arun Kumar Kuchibhotla, Larry Wasserman]
year: 2025
venue: "arXiv preprint"
arxiv: "2511.03193"
summary: "Studies the velocity field of rectified flow as a statistical object: its regularity, four representations under the independent coupling, and semiparametric estimators with an n to the minus one half rate at fixed interior time."
review: draft
---

## What it shows

- The velocity field of a rectified flow, the conditional expectation of the endpoint direction given the point of the interpolation, need not be Lipschitz in space with a constant uniform in time, even when both endpoint densities are infinitely smooth on a bounded support and compactly supported in that case it need not even be continuous (Section 1). The existence and uniqueness theorems of ordinary differential equations that the classical theory applies do not cover it, and the paper proves existence (Theorem 3) and uniqueness (Theorem 4) of solutions under Carathéodory-type conditions instead.
- Under the independent coupling the velocity field has four representations in terms of the two endpoint densities and their convolutions with the interpolation (Lemma 1, Section 3), which give density-based and regression-based estimators of the field and of the rectified map; the estimators assume the two supports are the same set $\Omega$, and in the compact case the paper works with Carathéodory solutions, since a solution of the ODE for all $t$ need not exist.
- At each fixed interior time $t$, the semiparametric efficient estimator of the velocity field attains the parametric rate $n^{-1/2}$ and is asymptotically normal, with the efficient influence function computed explicitly (Theorem 2).
- The variance of that estimator is of order $1/(t^d (1-t)^d)$ as $t(1-t) \to 0$ (Lemma 4), so the $n^{-1/2}$ rate is not uniform in $t$ and the dimension enters the constant; the paper's remedy is a hybrid estimator that is nonparametric on interior times and parametric near the ends, where the field is a mean.
- The rectified map and the optimal transport map coincide only in special cases: for Gaussian endpoints they coincide when the two covariance matrices commute (Section 3), and in general the rectified map is not the optimal transport map.

## Limits

- The estimation theory is written for the independent coupling: the paper states that throughout the manuscript $X_0$ and $X_1$ are independent (Section 1), so its rates say nothing about how the error of the estimated field depends on the coupling.
- The rates are at a fixed interior time and for densities estimated in $L_2$; the variance of the efficient estimator blows up near the ends of the interval, and no rate is given uniformly in $t$ on $[0,1]$.
- The regularity results assume both supports are the same convex set with non-empty interior, a hypothesis stated once at the start of the paper; the paper says convexity is crucially used in most of its results and that relaxing it would need significantly different proofs, while the same-support part can be easily relaxed and is assumed for simplicity.
- The paper is a study of the population field and of nonparametric estimators of it; it says nothing about a neural network trained by the flow matching objective from a finite sample, and nothing about the error of the simulated flow.