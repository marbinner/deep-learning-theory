---
type: paper
title: "Marchenko–Pastur law with relaxed independence conditions"
authors: [Jennifer Bryson, Roman Vershynin, Hongkai Zhao]
year: 2021
venue: "Random Matrices: Theory and Applications 10(04), 2150040"
arxiv: "1912.12724"
doi: 10.1142/s2010326321500404
summary: Proves the Marchenko-Pastur law for two models without independent coordinates, by new concentration inequalities for quadratic forms in block-independent vectors and in random tensors.
review: draft
---

## What it shows

- Writes the Marchenko–Pastur law in the density form that the rest of this wiki uses, as equation (1.1): the limiting spectral density of the sample covariance $\hat\Sigma = \frac{1}{m}XX^\top$ of a $p\times m$ matrix with independent, mean-zero, unit-variance entries, when $p\to\infty$ and $p/m \to \lambda \in (0,\infty)$; and notes the extra point mass of $1-1/\lambda$ at the origin when $\lambda>1$.
- **Theorem 1.3**: the law holds for the block-independent model — the $p$ coordinates split into blocks whose entries may be dependent within a block and independent between blocks, with $\max_k d_k = o(p)$ and uniformly bounded fourth moments.
- **Theorem 1.5**: the law holds for the random tensor model, whose coordinates are all products of $d$ variables chosen from $n$ independent variables, when $d = o(n^{1/3})$.
- **Theorems 1.8 and 1.9**: new variance bounds for quadratic forms in block-independent vectors and in random tensors, the technical tool behind both theorems.
- Recalls the Bai–Zhou criterion (Theorem 1.7), under which the limit is given by the fixed-point equation (1.3) for the Stieltjes transform, and shows that it reduces to the Marchenko–Pastur law (1.1) when the columns are uncorrelated with unit variance.

> [!notation]
> - $A$ — a deterministic matrix, in the variance bounds for the quadratic forms $x^\top A x$.

## Limits

- Both new models give up independence of the coordinates of a single data point: the block-independent model allows dependence inside a block, and the random tensor model has none. The law then needs the block sizes $d_k$ to be $o(p)$, or the tensor degree $d$ to be $o(n^{1/3})$, and Section 1.7 shows that the first is necessary.
- The variance bounds are one-sided: they bound the variance of a quadratic form $x^\top A x$ for these models, and the concentration needed for the theorem is only sufficient, not necessary (as noted in the paper for Adamczak's example).
- Nothing here is a rate: the statements are almost sure weak convergence of the empirical spectral distribution, and no statement is made about individual eigenvalues or about finite $p$ and $m$.