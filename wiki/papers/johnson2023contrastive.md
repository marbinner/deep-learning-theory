---
type: paper
title: "Contrastive Learning Can Find An Optimal Basis For Approximately View-Invariant Functions"
authors: ["Daniel D. Johnson", "Ayoub El Hanchi", "Chris J. Maddison"]
year: 2022
venue: "International Conference on Learning Representations (ICLR 2023)"
arxiv: "2210.01883"
summary: "Reinterprets contrastive losses as approximating a positive-pair kernel, shows Kernel PCA of that kernel is minimax-optimal for approximately view-invariant targets, and bounds excess risk by their discrepancy."
review: draft
---

## What it shows

- Defines the positive-pair kernel $K_+$ as the ratio of the positive-pair density to the product of the marginal densities of augmented views, and shows that contrastive losses approximate it (Section 2, Definition 2.1).
- Assumption 1.1 requires each target function $g$ on augmented views to have small positive-pair discrepancy $\mathbb{E}[(g(a_1)-g(a_2))^2]\leq \varepsilon$ over positive pairs; the paper argues this holds when the label is independent of the augmentation given the original input and $g$ preserves the label up to small error (Section 1, Appendix A).
- Decomposes any function in the eigenfunctions of the positive-pair Markov chain and relates its positive-pair discrepancy to the eigenvalues (Proposition 3.1), and shows that population Kernel PCA on $K_+$ recovers the eigenfunction basis (Theorem 3.2).
- Proves that the top eigenfunctions minimize the worst-case quadratic approximation error among $r$-dimensional linear predictors for targets satisfying Assumption 1.1 (Theorem 4.1), and bounds the expected excess risk of a constrained empirical risk minimizer by $\frac{2r\zeta}{\sqrt{n}}+\sqrt{r}(\lVert\beta^\star\rVert_2-\zeta)_++\sqrt{\frac{\varepsilon}{2(1-\lambda_{r+1})}}$ (Proposition 4.2).

## Limits

- The theory assumes a fixed positive-pair distribution shared between contrastive learning and downstream evaluation; distribution shift between pretraining and downstream is left open (Section 7).
- The minimax-optimality result is for linear predictors on a representation, and Assumption 1.1 is an assumption on the target function relative to the augmentation pairs; the paper does not characterize which augmentations satisfy it for a given task.
- The empirical validation is on synthetic tasks (overlapping regions and subsampled MNIST) where the exact positive-pair kernel can be computed.

> [!notation]
> - $a$ — an augmented view; $a_1,a_2$ are the two views of a positive pair.
> - $g$ — a target function on augmented views.
> - $\varepsilon$ — the positive-pair discrepancy bound.
> - $r$ — the number of eigenfunctions in the representation; the source writes `d`.
> - $\zeta$ — the bound on the coefficient norm; the source writes `R`.
> - $\beta$ — the coefficients of a linear predictor; $\beta^\star$ are those of the lowest-risk predictor, and the source writes `\beta^{*}`.
