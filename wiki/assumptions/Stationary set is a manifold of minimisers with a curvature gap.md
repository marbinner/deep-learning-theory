---
type: assumption
summary: The stationary manifold, the stationary set the unregularised flow reaches, is a smooth manifold whose non-zero curvature is bounded away from zero; local minimality follows.
axis: objective
source: "[[boursier2025theoretical]]"
locator: "Assumption 2"
about: ["[[Grokking]]"]
review: draft
---

Let $\mathcal{M}$ be the [[Stationary manifold of a loss|stationary manifold]] of [[Smooth loss with a bounded unregularised gradient flow]]. Then $\mathcal{M}$ is a smooth submanifold of $\mathbb{R}^p$ of dimension $k \in [p]$; every $\theta \in \mathcal{M}$ satisfies $\operatorname{rank} \nabla_\theta^2 \mathcal{L}(\theta) = p - k$; and there is $\kappa > 0$ such that every non-zero eigenvalue of $\nabla_\theta^2 \mathcal{L}(\theta)$ is at least $\kappa$, for every $\theta \in \mathcal{M}$.

```quote
$\mathcal{M}$ is a smooth submanifold of $\mathbb{R}^{d}$ of dimension $k\in[d]$, i.e. for any $w\in\mathcal{M}$, $\mathrm{rank}(\nabla^{2}F(w))=d-k$.
Also, there exists $\eta>0$ such that for any $w\in\mathcal{M}$, all non-zero eigenvalues of $\nabla^{2}F(w)$ are lower bounded by $\eta$.
```

> [!notation]
> - $\kappa$ — the lower bound on the non-zero curvature of the loss at the stationary manifold.

## Remarks

The condition implies that every point of $\mathcal{M}$ is a local minimiser of $\mathcal{L}$ and that all gradient flow trajectories are locally attracted to $\mathcal{M}$; the source draws both consequences from it. It is the Morse–Bott property. The source writes `\eta` for the bound; the wiki uses $\eta$ for the learning rate.
