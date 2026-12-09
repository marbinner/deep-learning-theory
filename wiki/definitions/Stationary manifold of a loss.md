---
type: definition
kind: object
summary: The connected set of stationary points that a gradient flow reaches, with the Riemannian gradient on it.
source: "[[boursier2025theoretical]]"
locator: "Section 3.1"
about: ["[[Grokking]]"]
review: draft
---

Let $\mathcal{L} : \mathbb{R}^p \to \mathbb{R}$ be a smooth loss and let $\theta_t$ be a gradient flow of $\mathcal{L}$ from $\theta_0$ that converges to a limit $\theta_\infty$. The **stationary manifold** $\mathcal{M}$ is the largest connected component of the set of stationary points $\{\theta : \nabla_\theta \mathcal{L}(\theta) = 0\}$ that contains $\theta_\infty$. When $\mathcal{M}$ is a manifold of local minimisers with a constant-rank Hessian, its tangent space at $\theta$ is $\mathcal{T}_{\mathcal{M}}(\theta) = \ker \nabla_\theta^2 \mathcal{L}(\theta)$. The **Riemannian gradient** on $\mathcal{M}$ of a differentiable function is the orthogonal projection of its gradient onto $\mathcal{T}_{\mathcal{M}}(\theta)$.

> [!notation]
> - $\mathcal{M}$ — the stationary manifold of the loss.
> - $\mathcal{T}_{\mathcal{M}}(\theta)$ — the tangent space to $\mathcal{M}$ at $\theta$.

## Remarks

At a point of a manifold of minimisers, the Hessian vanishes on the tangent space and its non-zero eigenvalues are bounded away from zero; the second assumption of [[Gradient flow with small weight decay has two timescales]] states this. A Riemannian gradient flow stays in $\mathcal{M}$ because its velocity is projected onto the tangent space at every point.
