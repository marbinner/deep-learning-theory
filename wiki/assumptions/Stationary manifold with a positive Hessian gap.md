---
type: assumption
summary: The stationary points reached by the unregularised flow form a smooth manifold of local minimisers, separated by a positive gap from the other Hessian eigenvalues.
source: "[[boursier2025theoretical]]"
locator: "Assumption 2"
review: draft
---

Let $\mathcal{M}$ be the largest connected component of the set $\{\theta : \nabla \mathcal{L}(\theta) = 0\}$ of stationary points of the training objective that contains the limit point of the unregularised gradient flow. Then:

- $\mathcal{M}$ is a smooth submanifold of $\mathbb{R}^p$ of dimension $k$, so that the Hessian $\nabla^2 \mathcal{L}(\theta)$ has rank $p - k$ at every point of $\mathcal{M}$.
- Every point of $\mathcal{M}$ is a local minimiser of $\mathcal{L}$.
- There is a constant $\mu > 0$ such that every non-zero eigenvalue of $\nabla^2 \mathcal{L}(\theta)$ is at least $\mu$, for every $\theta$ in $\mathcal{M}$.

> [!notation]
> - $\mathcal{M}$ — the connected component of the stationary set that the unregularised flow reaches.
> - $\mu$ — the lower bound on the non-zero eigenvalues of the Hessian on $\mathcal{M}$.

## Remarks

This is the Morse–Bott condition. It rules out saddle points on the stationary set and gives a positive curvature in the directions normal to the manifold, so that the flow is attracted to the manifold. The source writes the manifold as `M` and its gap as `η`; this note writes $\mathcal{M}$ and $\mu$, because $\eta$ is the learning rate of the wiki.
