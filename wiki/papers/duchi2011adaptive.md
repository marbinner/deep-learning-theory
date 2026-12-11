---
type: paper
title: "Adaptive Subgradient Methods for Online Learning and Stochastic Optimization"
authors: [John Duchi, Elad Hazan, Yoram Singer]
year: 2011
venue: "Journal of Machine Learning Research 12(61):2121–2159"
url: https://jmlr.org/papers/v12/duchi11a.html
aliases: [Duchi 2011]
summary: Introduces AdaGrad, a family of adaptive subgradient methods that scale each coordinate by the inverse square root of the accumulated squared gradients, with regret bounds and efficient algorithms for regularized objectives.
review: draft
---

> [!notation]
> - $g_t$ — the (sub)gradient of the loss at step $t$.
> - $G_t$ — the matrix of accumulated outer products of the gradients up to step $t$.
> - $\delta$ — a non-negative constant added to the accumulated second moment so that the step is finite.
> - $s$ — an index over the steps whose gradients have been accumulated into $G_t$.

## What it shows

- Introduces AdaGrad, a family of adaptive subgradient methods whose proximal function is built from the accumulated outer products of the gradients: the diagonal form scales the gradient by $(\delta I + \operatorname{diag}(G_t)^{1/2})^{-1}$ and the full-matrix form by $(\delta I + G_t^{1/2})^{-1}$, with $G_t = \sum_{s=1}^{t} g_s g_s^\top$ (Section 1.1, Equation (5)).
- Proves regret bounds for the diagonal and full-matrix algorithms that are, up to a constant, as good as the best proximal function chosen in hindsight: the diagonal bounds are in Theorem 5 and its corollaries (Section 3), the full-matrix bounds in Theorem 7 and its corollaries (Section 4); Section 1.2 outlines them.
- Derives efficient algorithms for composite objectives with $\ell_1$, $\ell_2$, $\ell_\infty$ and mixed-norm regularization and with $\ell_1$-ball projections (Section 5).
- Reports experiments on text classification, image ranking, multiclass optical character recognition and income prediction in which the adaptive methods outperform the non-adaptive subgradient algorithms they are compared with (Section 6).

## Limits

The analysis is for convex online learning and stochastic convex optimization; the paper does not analyze non-convex objectives or neural networks. The experiments are on the datasets of Section 6, whose feature representations are not all sparse: the MNIST experiment uses a non-sparse Gaussian-kernel feature space (Section 6.3), while the Reuters RCV1 features are sparse (Section 6.1). They do not include neural networks. The adaptive methods are compared with the particular non-adaptive subgradient methods of the experiments, not with every optimizer.
