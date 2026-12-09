---
type: paper
title: "A short proof of the Marchenko–Pastur theorem"
authors: [Pavel Yaskov]
year: 2016
venue: Comptes Rendus Mathematique 354(3), 319–322
arxiv: "1506.04922"
doi: 10.1016/j.crma.2015.12.008
summary: Gives a short proof of the Marchenko-Pastur theorem for matrices with i.i.d. columns under one condition on quadratic forms that covers all the earlier conditions.
review: draft
---

## What it shows

- Studies the empirical spectral distribution of the sample covariance of a $p\times n$ random matrix $\mathbf{X}$ whose columns are i.i.d. copies of one random vector $\mathbf{x}$ in $\mathbb{R}^p$, with $p/n \to c > 0$.
- States the Marchenko–Pastur law with parameter `c` and the Marchenko–Pastur theorem as equation (1): the empirical spectral distribution converges in distribution, with probability one, to that law.
- **Theorem 2.1**: assumption (A) — the quadratic form $\mathbf{x}^\top A \mathbf{x}$ of any bounded matrix $A$ minus its trace, divided by $p$, tends to zero as $p \to \infty$ — implies equation (1).
- **Proposition 2.1**: for independent entries with mean zero and variance one, the Lindeberg condition (2) holds if and only if (A) holds. Since (A) is weaker than the variance condition assumed in earlier proofs, this covers all the results proved before it.
- The proof is a modification of the standard Cauchy–Stieltjes resolvent method: it shows that the Stieltjes transform of the empirical spectral distribution converges to the Stieltjes transform of the Marchenko–Pastur law, on the upper half-plane.

> [!notation]
> - $\mathbf{X}$ — the $p\times n$ random matrix whose columns are the samples.
> - $\mathbf{x}$ — one column of $\mathbf{X}$, a random vector in $\mathbb{R}^p$.
> - $A$ — a deterministic matrix, in the quadratic forms of assumption (A).
> - $c$ — the limiting ratio $p/n$ of rows to columns, the parameter of the Marchenko–Pastur law in this paper's notation.

## Limits

- The entries within a column may be dependent in any way, so the theorem is not about independent entries; what is assumed is instead condition (A), which is a statement about all quadratic forms with bounded matrices and is the hard part to verify for a new model.
- The limit is a statement about the empirical spectral distribution of a $p \times p$ sample covariance: it says nothing about individual eigenvalues, and it says nothing about the rate of convergence.
- The condition (A) is sufficient, not necessary in general, although Proposition 2.1 shows that for independent entries the Lindeberg condition (2) is equivalent to it.