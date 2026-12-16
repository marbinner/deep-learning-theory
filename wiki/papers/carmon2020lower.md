---
type: paper
title: "Lower Bounds for Finding Stationary Points I"
authors: [Yair Carmon, John C. Duchi, Oliver Hinder, Aaron Sidford]
year: 2020
venue: "Mathematical Programming, 184(1-2):71-120"
arxiv: "1710.11606"
doi: 10.1007/s10107-019-01406-y
summary: "Proves oracle lower bounds for finding an approximate stationary point of a smooth nonconvex function with access to all derivatives, matching gradient descent and higher-order regularization methods."
review: draft
---

## What it shows

- Studies algorithms that query a function and all its derivatives at a point, and proves that for every integer $r \ge 1$ and positive $\Delta, V_r, \varepsilon$, any randomized algorithm needs at least order $\Delta V_r^{1/r} \varepsilon^{-(r+1)/r}$ queries on some function whose $r$-th derivative is $V_r$-Lipschitz and whose initial suboptimality is at most $\Delta$ (Theorem 2 and the summary in Section 1.3).
- Shows that the lower bound matches known upper bounds up to constants, so gradient descent is optimal for $r=1$, cubic-regularized Newton's method for $r=2$, and $r$-th order regularization for general $r$ (Section 1.3).
- Proves the same rate first for zero-respecting algorithms and transfers it to all deterministic algorithms by an orthogonal rotation argument (Theorem 1), then extends it to all randomized algorithms through a distribution over orthogonally rotated hard instances (Theorem 2).
- Shows that its deterministic and randomized lower bounds hold on instances of dimension linear and polynomial in the number of queries, respectively (Section 1.3 and Theorem 2).

> [!notation]
> - $r$ — the order of smoothness: the derivative assumed Lipschitz continuous.
> - $\Delta$ — the bound on the initial suboptimality of the objective.
> - $V_r$ — the Lipschitz constant of the $r$-th derivative of the objective.
> - $\varepsilon$ — the target accuracy on the gradient norm.

## Limits

- The oracle returns the value and all derivatives of the function at a queried point; the lower bound does not restrict the algorithm to first-order information. On first-order methods with higher-order smoothness, the sharper bounds are in [[carmon2021lower]].
- The result applies to general smooth functions, not to a specific model architecture, data distribution or target; it does not say that a particular training problem realizes the hard instance.
- The lower bound is on the number of queries required in the worst case, not on the loss attained by the returned point, and a near-stationary point need not be a global minimizer.
