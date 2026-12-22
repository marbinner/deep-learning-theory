---
type: result
summary: As the weight decay vanishes, gradient flow first follows the unregularised flow to a stationary manifold, then drifts along it by a Riemannian flow that decreases the squared parameter norm.
rigor: proved
kind: theorem
provenance: published
source: "[[boursier2025theoretical]]"
locator: "Theorem 1, Propositions 1 and 2"
assumes: ["[[Smooth loss with a bounded unregularised gradient flow]]", "[[Stationary set is a manifold of minimisers with a curvature gap]]"]
uses: ["[[Stationary manifold of a loss]]"]
supports: ["[[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]"]
about: ["[[Grokking]]"]
review: draft
---

Let $\mathcal{L}$ satisfy [[Smooth loss with a bounded unregularised gradient flow]] and [[Stationary set is a manifold of minimisers with a curvature gap]], with stationary manifold $\mathcal{M}$. For $\lambda > 0$, let $\theta^\lambda$ be the gradient flow of
$$\mathcal{L}_\lambda(\theta) = \mathcal{L}(\theta) + \frac{\lambda}{2}\lVert\theta\rVert^2$$
from $\theta_0$, and let $\theta^{\mathrm{GF}}$ be the gradient flow of $\mathcal{L}$ from the same $\theta_0$. Write $\tilde\theta^\lambda(t) = \theta^\lambda(t/\lambda)$ for the trajectory with time rescaled by $\lambda$. Then, as $\lambda \to 0$:

- For every $T \ge 0$, $\theta^\lambda$ converges to $\theta^{\mathrm{GF}}$ uniformly on the interval $[0, T]$.
- For every $0 < \tau \le T$, $\tilde\theta^\lambda$ converges uniformly on $[\tau, T]$ to the Riemannian gradient flow on $\mathcal{M}$ of $\theta \mapsto \frac12\lVert\theta\rVert^2$, started at the limit of $\theta^{\mathrm{GF}}$.

```quote
If Assumption 1 holds, then for all $T\geq 0$, $w^{\lambda}\underset{\lambda\to 0}{\longrightarrow}w^{GF}$ in $(\mathcal{C}^{0}([0,T],\mathbb{R}^{d}),\|\cdot\|_{\infty})$
[...]
Now the mapping $\Phi$ is well defined on a neighbourhood of $\mathcal{M}$, it can be used to describe the limit of the slow dynamics. For $\lambda>0$, we let $\tilde{w}^{\lambda}:t\mapsto w^{\lambda}(t/\lambda)$. [...] The slow dynamics will be shown to approximate the Riemannian flow of the squared Euclidean norm on the stationary manifold $\mathcal{M}$ for $t>0$. This limit flow is defined by $\tilde{w}^{\circ}$, which is the solution of the following differential equation on $\mathbb{R}_{+}$, for the function $\ell_{2}:w\mapsto\|w\|_{2}^{2}/2$, [...]
If 1 and 2 hold, then for all $T,\varepsilon>0$, we have $\tilde{w}^{\lambda}\underset{\lambda\to 0}{\longrightarrow}\tilde{w}^{\circ}$ in $(\mathcal{C}^{0}([\varepsilon,T],\mathbb{R}^{d}),\|\cdot\|_{\infty})$, where $\tilde{w}^{\circ}$ is the unique solution on $\mathbb{R}_{+}$ of the differential equation (6).
```

> [!notation]
> - $T$ — a finite time horizon.
> - $\tau$ — a positive lower bound on the rescaled time.

## Proof

In the source, by Proposition 1 for the first part and Proposition 2 for the second, with the proofs in Appendix A.1 and A.3. Proposition 1 compares the two flows with an integral Grönwall inequality. Proposition 2 rescales time by $\lambda$, writes the regularised flow as a singularly perturbed system, and studies the map that sends a point to the limit of the unregularised flow from it; the differential of that map is the projection onto the kernel of the Hessian, which is the Riemannian gradient. Lemma 2 handles the junction between the two timescales.

## Remarks

The convergence in the first part cannot be uniform on all of $\mathbb{R}_{\ge 0}$, and the convergence in the second cannot include the rescaled time $0$. The result is about gradient flow, not about gradient descent with a fixed step size or about stochastic gradients. It is a statement about the trajectory of the parameters only: it does not say that the minimum-norm solution has a lower test risk than the one the unregularised flow reaches. So it supports [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]] in the two phases and in the time of order $1/\lambda$. That the test loss improves only during the drift is shown in experiments, in [[Grokking in matrix completion and a two-layer ReLU network]], and is proved for ridge regression, in [[Gradient descent on ridge regression provably groks after a time of at least the order of the inverse weight decay]].
