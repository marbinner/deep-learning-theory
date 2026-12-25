---
type: paper
title: "Joint Learning in the Gaussian Single Index Model"
authors: [Loucas Pillaud-Vivien, Adrien Schertzer]
year: 2026
venue: "International Conference on Machine Learning (ICML) 2026, PMLR 306:98805-98826"
arxiv: "2505.21336"
summary: "When gradient flow learns the hidden direction and the link function of a Gaussian single-index model together, it succeeds from either sign of the first correlation, after a time that the information exponent sets."
review: draft
---

## What it shows

The inputs are standard Gaussian and the loss is the squared loss on the population. The direction moves on the sphere and the link function moves in the space of square-integrable functions, both by gradient flow and at the same speed. The direction starts uniformly at random, and the coefficients of the link start at random values whose size does not depend on the dimension. The numbers are those of the arXiv version, with those of the published version in brackets.

- **Equations (8) and (9)**, from Lemma 2 (Lemma 3.1): the flow is a closed system for the correlation with the hidden direction and the Hermite coefficients of the link. Each coefficient relaxes to the coefficient of the target times a power of the correlation, and the correlation grows with the products of the two sets of coefficients.
- **Theorem 1** (Theorem 4.2), for an information exponent $\kappa\ge2$: with overwhelming probability over the start, the correlation converges exponentially fast to $1$ or to $-1$, according to its first sign, after a time of order $d^{\kappa-1}$. The link converges to the target or to its mirror image, so the function is learned in both cases.
- **Lemma 6** (Lemma A.5) bounds this time from above and from below by constants times $d^{\kappa-1}$, which equation (19) sums up. It is the time at which the correlation reaches a constant size.
- For $\kappa=1$ the convergence is exponential from the start, and the first coefficients decide the sign.
- **Proposition 1** (Proposition 4.1): when the link is known and fixed, a negative first correlation can leave the flow stuck. The paper calls this folklore.

## Limits

- The theorem is about the population flow. The paper leaves the number of samples open (Section 7).
- The constants depend on the target and are not explicit. The target is assumed to have a square-integrable derivative.
- The implementation with a finite number of coefficients and samples (Sections 5 and 6) is tested and not analysed.

> [!notation]
> - $\kappa$ — the information exponent of the target.
