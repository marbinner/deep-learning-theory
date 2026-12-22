---
type: result
summary: As the weight decay vanishes, the endpoint of gradient flow approaches a KKT point of the minimum-norm problem on the stationary manifold, and a strict local minimum of the norm on that manifold is the limit.
rigor: proved
kind: proposition
provenance: published
source: "[[boursier2025theoretical]]"
locator: "Propositions 3 and 4"
assumes: ["[[Smooth loss with a bounded unregularised gradient flow]]", "[[Stationary set is a manifold of minimisers with a curvature gap]]"]
uses: ["[[Stationary manifold of a loss]]", "[[Gradient flow with small weight decay has two timescales]]"]
about: ["[[Grokking]]"]
review: draft
---

Let $\mathcal{L}$ satisfy [[Smooth loss with a bounded unregularised gradient flow]] and [[Stationary set is a manifold of minimisers with a curvature gap]], with stationary manifold $\mathcal{M}$ and parameter dimension $p$. For $\lambda > 0$, let $\theta^\lambda$ be the gradient flow of $\mathcal{L}_\lambda(\theta) = \mathcal{L}(\theta) + \frac{\lambda}{2}\lVert\theta\rVert^2$ from $\theta_0$. Then for every sequence $\lambda_k$ with $\lambda_k \to 0$, the limit points of $\lim_{t\to\infty} \theta^{\lambda_k}(t)$ lie in the set of KKT points of
$$\min_{\theta \in \mathcal{M}} \lVert\theta\rVert^2.$$
If in addition the slow flow of [[Gradient flow with small weight decay has two timescales]] converges to a strict local minimum $\theta^\star$ of this problem, then
$$\lim_{\lambda \to 0} \lim_{t \to \infty} \theta^\lambda(t) = \theta^\star.$$

```quote
By monotonicity of its norm, $\tilde{w}^{\circ}$ is obviously bounded over time. Typical optimisation results then guarantee that the limit set of $\tilde{w}^{\circ}(t)$ as $t\to\infty$ is contained in the set of critical points of the squared Euclidean norm on the manifold $\mathcal{M}$, given by the KKT points of the following constrained problem:
$$\min_{w\in\mathcal{M}}\|w\|_{2}^{2}.$$
[...]
If Assumptions 1 and 2 hold, then for any sequence $(\lambda_{k})_{k\in\mathbb{N}}$ such that $\lambda_{k}\underset{k\to\infty}{\rightarrow}0$, the limit points of $(\lim_{t\to\infty}w^{\lambda_{k}}(t))_{k\in\mathbb{N}}$ are included in the KKT points of Equation 7.
[...]
Let Assumptions 1 and 2 hold and, assume additionally that $w^{\circ}(t)$ converges towards a strict local minimum $w^{\star}$ of the constrained problem (7). Then $\lim_{\lambda\to 0}\lim_{t\to\infty}w^{\lambda}(t)=w^{\star}$.
```

## Proof

In the source, by Proposition 3 and Proposition 4, with the proofs in Appendix A.4 and A.5. Proposition 3 uses the stationarity of the endpoint of the regularised flow, a Taylor expansion around its projection on $\mathcal{M}$, and the lower bound on the non-zero curvature. Proposition 4 adds a Grönwall estimate near the strict local minimum to show that, for small $\lambda$, the endpoint stays in a neighbourhood of $\theta^\star$.

## Remarks

The KKT points are the points of $\mathcal{M}$ at which the Riemannian gradient of the squared norm vanishes; they are the natural candidates for a minimum-norm stationary point. The result is again about gradient flow and the limit of vanishing weight decay, and it does not by itself compare test risks. In linear regression, the limit is the minimum-norm interpolant, which the unregularised flow reaches only when $\theta_0$ is a linear combination of the training inputs, for example $\theta_0 = 0$.

The result says where the slow phase ends. It gives neither the length of a delay nor an improvement of the test loss, so it is not listed as support for [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]. The two phases and their times are in [[Gradient flow with small weight decay has two timescales]].
