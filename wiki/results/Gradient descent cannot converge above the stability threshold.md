---
type: result
summary: For a twice differentiable loss whose stationary points all have sharpness above two over the step size or a negative curvature, gradient descent reaches a stationary point only from a measure-zero set of initializations.
rigor: proved
kind: theorem
provenance: published
source: "[[ahn2022understanding]]"
locator: "Section 2"
about: ["[[Edge of stability]]"]
review: draft
---

Let $\mathcal{L}$ be twice continuously differentiable on an open set $V\subseteq\mathbb{R}^p$, and let $F(\theta)=\theta-\eta\nabla_\theta\mathcal{L}(\theta)$ be one gradient descent step with step size $\eta>0$. Assume that the preimage under $F$ of every set of measure zero has measure zero, and that $1/\eta$ is not an eigenvalue of $H(\theta)$ at any stationary point $\theta$ of $\mathcal{L}$ in $V$.

Suppose that every stationary point $\theta^\star\in V$ satisfies

$$\lambda_{\min}(H(\theta^\star))<0 \quad\text{or}\quad \lambda_{\max}(H(\theta^\star))>\frac{2}{\eta}.$$

Then there is a set $E\subseteq V$ of measure zero such that, for every initialization $\theta_0\in V\setminus E$, the gradient descent iterates $\theta_t=F^t(\theta_0)$ do not converge to any stationary point of $\mathcal{L}$ in $V$.

> [!notation]
> - $V$ — an open set of parameter vectors.
> - $F$ — the map that takes one gradient descent step.
> - $E$ — the exceptional set of initializations, of measure zero.

## Proof

The source uses the stable manifold theorem. At a stationary point whose Hessian has an eigenvalue $\lambda$ with $|1-\eta\lambda|>1$, the gradient descent map has an unstable direction, so the set of initializations that converge to that point is a countable union of measure-zero sets. The argument is in Section 2 of the source.

## Remarks

- The theorem says that gradient descent does not settle at a stationary point when every stationary point is unstable in the stated sense; it does not say that the loss cannot decrease.
- The statement is for almost every initialization; it excludes a measure-zero set that depends on the loss.
