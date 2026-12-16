---
type: definition
kind: procedure
aliases: [Self-supervised ridge matrix, SSR predictor, SSR matrix]
summary: "The matrix of coordinate-wise ridge predictors that predict each coordinate of a vector from all the others with the diagonal constraint that a coordinate cannot use itself."
axis: algorithm
source: "[[wortsman2026random]]"
locator: "Section 2, Eqs. (2.1)-(2.3)"
review: draft
---

Given $n$ training vectors $x_i \in \mathbb{R}^d$ with rows collected in $X \in \mathbb{R}^{n \times d}$, the **masked self-supervised ridge predictor** is the matrix $\hat{A} = [\hat{a}_1,\dots,\hat{a}_d] \in \mathbb{R}^{d \times d}$ whose $k$-th column solves the ridge regression of coordinate $k$ on the remaining coordinates,

$$\hat{a}_k = \arg\min_{\substack{a \in \mathbb{R}^d \\ a_k = 0}} \left\{ \frac{1}{n}\lVert X_k - X a \rVert_2^2 + \lambda \lVert a \rVert_2^2 \right\},$$

where $X_k$ is the $k$-th column of $X$ and $\lambda>0$ is the ridge penalty. By construction the diagonal entries of $\hat{A}$ vanish. The source evaluates the predictor by the total reconstruction generalization error on a fresh vector $x$,

$$L(\hat{A}) = \frac{1}{d}\,\mathbb{E}\left[\lVert x - \hat{A}^\top x \rVert^2\right].$$

```quote
Equation 2.1 is a strictly convex problem for $\lambda>0$ — denote by $\hat{a}_{k}$ its minimizer for each $k\in[d]$. We can define the following aggregate prediction matrix:

$$\hat{A}:=[\hat{a}_{1},\hat{a}_{2},\dots,\hat{a}_{d}]\in\mathbb{R}^{d\times d}.$$

(2.2)

Note that by construction $\mathrm{diag}(\hat{A})=0$. This matrix, which we will refer to as the self-supervised ridge matrix (SSR matrix), contains aggregated information about the correlations in the training data $X$.
[...]
In the following, we will be mainly interested in two questions: (i) what properties of the data are captured by the SSR matrix $\hat{A}$? (ii) How well does $\hat{A}$ perform reconstruction of the masked entries at a fixed training data budget, as quantified by the total reconstruction population risk:

$$L(\hat{A})=\frac{1}{d}\mathbb{E}_{x}\left[\|x-\hat{A}^{\top}x\|^{2}\right],$$

(2.3)

where the expectation is taken over a new sequence $x\in\mathbb{R}^{d}$ that is not in the training set.
```

> [!notation]
> - $\hat{A}$ — the self-supervised ridge matrix whose columns are the coordinate-wise ridge predictors.
> - $\hat{a}_k$ — the ridge coefficient vector predicting coordinate $k$ from the other coordinates.
> - $a_k$ — the $k$-th entry of the coefficient vector $a$ of coordinate $k$, constrained to zero.
> - $q$ — the number of PCA directions in the comparison; the source writes `p`.

## Remarks
