---
type: paper
title: "The Power of Interpolation: Understanding the Effectiveness of SGD in Modern Over-parametrized Learning"
authors: ["Siyuan Ma", "Raef Bassily", "Mikhail Belkin"]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning, PMLR 80:3325-3334"
arxiv: "1712.06559"
summary: Shows that when every per-example convex loss vanishes at a common minimizer, mini-batch SGD with a constant step size converges exponentially for strongly convex objectives and identifies a critical batch size.
review: draft
---

## What it shows

- States the interpolation assumption: for a minimizer $\theta^\star$ of the empirical objective $\mathcal{L}(\theta) = \frac{1}{n}\sum_i \ell_i(\theta)$, every per-example loss vanishes at $\theta^\star$ (Assumption 1).
- Theorem 1: when each $\ell_i$ is non-negative, convex and $\Lambda$-smooth, and $\mathcal{L}$ is $U$-smooth and $\mu$-strongly convex, mini-batch SGD with batch size $B$ (indices drawn uniformly with replacement), constant step size $\eta^\star(B) = B/[\Lambda + U(B-1)]$ and any starting point satisfies
  $$\mathbb{E}[\mathcal{L}(\theta_t)] \le \frac{U}{2} (1 - \eta^\star(B)\mu)^t \lVert \theta_0 - \theta^\star \rVert^2.$$
- Section 3 discusses the linear scaling regime for batch sizes below a critical value and the saturation regime above it, and compares the interpolated rate with variance-reduction methods.
- Section 4 treats the quadratic loss, derives the optimal step size and rate as functions of the batch size, and shows that batch size one minimizes total gradient computations when computations have unit cost; Section 5 reports experiments on MNIST, HINT-S and TIMIT.

> [!notation]
> - $\Lambda$ — the smoothness constant of every per-example loss: the constant of its Lipschitz gradient. The source writes it `\beta`.
> - $U$ — the smoothness constant of the training objective. The source writes it `\lambda`.
> - $\mu$ — the strong-convexity constant of the training objective. The source writes it `\alpha`.

## Limits

- The exponential guarantee is for strongly convex, smooth empirical objectives with per-example non-negative, convex, smooth losses; the paper says the quadratic analysis is needed for explicit optimal batch sizes and that the general case is covered only by an upper bound.
- The rates are for the training objective, not the test risk; the paper says it does not explain why interpolating solutions generalize well.
- The critical batch size and optimal step-size expressions depend on unknown smoothness and strong-convexity constants.
