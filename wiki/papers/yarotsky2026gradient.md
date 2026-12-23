---
type: paper
title: "Gradient Flow Through Diagram Expansions: Learning Regimes and Explicit Solutions"
authors: [Dmitry Yarotsky, Eugene Golikov, Yaroslav Gusev]
year: 2026
venue: "International Conference on Machine Learning (ICML) 2026"
arxiv: "2602.04548"
summary: "Expands the mean loss of gradient flow for a tensor decomposition as a formal power series in time, and sums the series of the large-size limit to explicit loss curves, without a proof that the series converge."
review: draft
---

## What it shows

The model is a sum of $M$ tensors of rank one that is fitted to a target tensor of order $\nu$ and side length $q$, with the squared loss. The target is mostly the identity tensor. The weights start at independent Gaussian values with standard deviation $\sigma$ and follow gradient flow with learning rate $1/T$ (Section 2). The paper writes the mean loss as a power series in time around the start of training (Eq. 6).

- **Coefficients.** For a class of targets, each coefficient of the series is a polynomial in $M$, $q$ and $\sigma^2$, once it is multiplied by a power of $T$ (Theorem 3.1). The paper computes the terms by diagrams.
- **Regimes.** For the identity target, the terms that can dominate when $M$ and $q$ are large form a polygon (Theorem 4.1). Its corners and edges are the learning regimes. Without symmetry, one corner is lazy training (Section 5, Proposition 8.1).
- **Explicit curves.** In the limit of large sizes, the authors turn recurrences between the coefficients into differential equations and solve them (Section 6, Theorem 6.1). For the target zero, a model with few terms and without symmetry has the mean loss, relative to its start (Section 7),

$$\Bigl(1+\frac{2(\nu-1)\,q^{\nu-1}\sigma^{2(\nu-1)}\,t}{T}\Bigr)^{-\nu/(\nu-1)}.$$

- For symmetric matrices and the identity target, the solution covers every ratio of $M$ to $q$. It agrees with experiments and has the right limit at late times, although it was derived from a series at the start (Section 9).

**What it says about analyticity in time.** For finite sizes and a given start, the loss is an analytic function of time at least in a small neighbourhood of $t=0$. The authors state this in one sentence after Eq. (6), without a size for the neighbourhood. They add that it is in general no longer true after averaging over the start or in the limit of large sizes. There the series are formal: each coefficient is finite, and nothing is said about convergence.

> [!notation]
> - $M$ — the number of tensors of rank one in the model, `H` in the paper.
> - $q$ — the side length of the target tensor, `p` in the paper.
> - $\nu$ — the order of the tensor, two for a matrix.
> - $T$ — the inverse of the learning rate.

## Limits

- The paper does not prove that any of its series converges, and gives no radius of convergence. It says that its way of summing them is not easily justified and may fail in general (Section 6), and it leaves the conditions open (Section 11).
- For symmetric tensors of order four with the identity target, the series needs Borel summation. The formula holds only for negative times, which means gradient ascent. If the variance of the initial weights is large enough, it blows up at a finite negative time (Section 10).
- The formula above shows why the series alone is not enough. It is smooth for all $t\ge0$ but infinite at one negative time, so its power series at $t=0$ converges only up to the same distance on the positive side. This remark is not in the paper.
- The model is a tensor decomposition. Networks with polynomial activations are named as an extension and are not treated (Section 2).
- The explicit curves are for the loss in the limit of large sizes. The paper does not study the path of the weights or its dimension.

This note describes the second arXiv version, of June 2026, which carries the imprint of the conference proceedings.
