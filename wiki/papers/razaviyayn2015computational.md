---
type: paper
title: "Computational Intractability of Dictionary Learning for Sparse Representation"
authors: [Meisam Razaviyayn, Hung-Wei Tseng, Zhi-Quan Luo]
year: 2015
venue: "arXiv preprint"
arxiv: "1511.01776"
summary: "Shows that fitting a dictionary and sparse coefficients jointly by least squares with a hard sparsity constraint is NP-hard even for one non-zero coefficient per signal and two atoms, by reduction from densest cut."
review: draft
---

## What it shows

- The dictionary learning problem stated as least-squares reconstruction error over a dictionary and coefficient matrix, with the constraint that every coefficient vector has at most $s$ non-zeros, is NP-hard: even for $s = 1$ and two atoms, no polynomial-time algorithm finds an $\varepsilon$-optimal solution unless P = NP, where polynomial time is in the number of signals, the dimension and $\lceil 1/\varepsilon \rceil$.
- The hardness comes from a polynomial-time reduction of the densest cut problem to the dictionary learning problem. Because the input size taken is $\lceil 1/\varepsilon \rceil$ rather than $\lceil \log(1/\varepsilon) \rceil$, the same proof rules out a quasi-polynomial time algorithm for the problem unless P = NP (Remark 1 of the source).
- A successive convex approximation scheme for several formulations of the problem generates iterates that provably converge to the set of stationary points, without solving $\ell_1$-type subproblems or recovering active supports at each step.

> [!notation]
> - $s$ — the bound on the number of non-zero coefficients of every signal.
> - $\varepsilon$ — the accuracy of an approximate solution: a point whose error is at most $\varepsilon$ above the optimum.

## Limits

- The NP-hardness statement is for the formulation with a hard $\ell_0$ sparsity constraint on the coefficients and the squared error; the source states no hardness result for the $\ell_1$-penalized form, and it does not by itself exclude efficient algorithms for particular data distributions or for the population objective of related work.
- The hardness holds even for $k = 2$ atoms and $s = 1$ non-zero per signal, but it is worst-case over data; the paper gives no average-case or distributional counterpart.
- The convergence result guarantees stationary points, not the global optimum or recovery of any ground-truth dictionary.