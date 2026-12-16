---
type: paper
title: "Lower Bounds for Finding Stationary Points II: First-Order Methods"
authors: [Yair Carmon, John C. Duchi, Oliver Hinder, Aaron Sidford]
year: 2021
venue: "Mathematical Programming, 185(1-2):315-355"
arxiv: "1711.00841"
doi: 10.1007/s10107-019-01431-x
summary: "Proves lower bounds for deterministic first-order methods finding a stationary point of a smooth nonconvex function: epsilon^(-8/5) with higher-order smoothness and epsilon^(-12/7) with a Lipschitz Hessian."
review: draft
---

## What it shows

- Proves that deterministic first-order methods on smooth nonconvex functions with bounded initial suboptimality and Lipschitz derivatives up to order $r \ge 3$ need at least order $\Delta \varepsilon^{-8/5}$ oracle queries, even though the function may have arbitrarily high-order smoothness (Theorem 2 and the abstract).
- Proves that when only the first and second derivatives are Lipschitz, deterministic first-order methods need at least order $\Delta \varepsilon^{-12/7}$ queries (Theorem 2, the case $r=2$).
- Shows that for convex functions with Lipschitz gradient, the rate is slower in $\varepsilon$, at least order $\varepsilon^{-1}$ for deterministic first-order methods, which is attained by accelerated gradient descent up to a logarithm (Theorem 1 and the abstract).
- Establishes the lower bounds first for zero-respecting algorithms on a hard zero-chain and extends them to all deterministic first-order algorithms by orthogonal invariance (Section 2 and Section 5.2).

> [!notation]
> - $r$ — the order of smoothness: the largest derivative assumed Lipschitz continuous; the source writes `p`.
> - $\Delta$ — the bound on the initial suboptimality of the objective.
> - $\varepsilon$ — the target accuracy on the gradient norm.

## Limits

- The lower bound applies to deterministic first-order algorithms, or to zero-respecting first-order algorithms, and not to randomized first-order algorithms; the source explicitly leaves the randomized extension open in Section 6.2.
- The lower bounds require smoothness of higher derivatives, bounded initial suboptimality and a small enough target accuracy $\varepsilon$ relative to the smoothness constants; they do not bound what happens at large $\varepsilon$.
- The paper does not close the gap to the best known upper bounds for higher-order smoothness; it states the remaining gap in $\varepsilon$ is $\varepsilon^{-1/28}\log(1/\varepsilon)$ for $r=2$ and $\varepsilon^{-1/15}\log(1/\varepsilon)$ for $r \ge 3$ (Section 5 and Section 7.2).
- The hard functions are constructed for the lower bound and are not taken from a particular data distribution, target or network architecture.
