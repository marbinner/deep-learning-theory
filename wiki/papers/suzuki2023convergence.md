---
type: paper
title: "Convergence of mean-field Langevin dynamics: Time and space discretization, stochastic gradient, and variance reduction"
authors: [Taiji Suzuki, Denny Wu, Atsushi Nitanda]
year: 2023
venue: Advances in Neural Information Processing Systems 36 (NeurIPS 2023)
arxiv: "2306.07221"
doi: 10.52202/075280-0684
summary: A uniform-in-time one-step bound for the discretized, finite-particle, stochastic-gradient mean-field Langevin dynamics, with iteration complexities for its full-gradient, stochastic and variance-reduced versions.
review: draft
---

> [!notation]
> - $N$ — the number of particles of the finite system the bounds cover; the wiki's `m` is the width of a layer, so this paper's notes write the source's `N`.
> - $\varepsilon$ — the target accuracy of the free-energy gap in the iteration-complexity statements.

## What it shows

- A one-step recursion bound (Theorem 2) for the space-discretized, finite-particle, stochastic-gradient version of the mean-field Langevin dynamics (MFLD): under convexity of the objective, a bounded Lipschitz first variation and a log-Sobolev inequality along the dynamics, the per-particle free-energy gap contracts by a factor depending on the temperature, the log-Sobolev constant and the step size at each step, up to a step-size-dependent discretization error, an $O(1/N)$ particle-approximation error and a stochastic-gradient variance term, uniformly over time; the bound holds for every step of the recursion, which is what gives the uniform-in-time propagation of chaos.
- Explicit iteration complexity for the full-gradient and mini-batch stochastic-gradient versions (Theorem 3): a stated number of iterations reaches an excess free energy $\varepsilon$ plus an $O(1/N)$ particle-approximation error, with a mini-batch-size bound that an additional smoothness assumption on the stochastic gradient reduces by a factor of order $\eta+\sqrt{\eta\lambda}$; when the loss is an empirical risk, the stochastic version has smaller total gradient complexity than the full-gradient version, with a $\sqrt n$-factor gain at one choice of the parameters.
- A variance-reduced version (Theorem 4): the SVRG control-variate estimator of the first variation brings the total gradient complexity below that of the full-gradient method by a stated factor when the step size is at most the temperature, and, when the objective is linear, recovers the best known iteration complexity for standard Langevin dynamics under a log-Sobolev inequality.
- An explicit lower bound on the log-Sobolev constant of the free-energy minimizer and of every proximal Gibbs measure (Theorem 1), from a strongly convex regularizer and a bounded first variation, with no weak-interaction or large-noise condition and for any regularization strength.

## Limits

The theory needs a log-Sobolev inequality for the free-energy minimizer and the proximal Gibbs measures (assumed as Assumption 3, with an explicit lower bound under its other assumptions), convexity of the measure-valued objective, and boundedness and Lipschitz continuity of the first variation. The analysis covers the discretized, finite-particle, stochastic-gradient algorithm; the continuous-time infinite-particle limit is not the object of the bounds. The improved rates for SGD and SVRG need an additional smoothness assumption on the stochastic gradient; without it the source still obtains the $\sqrt n$-factor improvement for SVRG. The constants are not optimized, as the source states in a footnote to Section 4.1. The paper reports no experiments.