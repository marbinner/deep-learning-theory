---
type: result
summary: As the weight decay vanishes, the endpoint of gradient flow approaches the stationary point whose norm is smallest, and a strict local minimum of the norm on the stationary manifold is the limit.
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

## Proof

In the source, by Proposition 3 and Proposition 4, with the proofs in Appendix A.4 and A.5. Proposition 3 uses the stationarity of the endpoint of the regularised flow, a Taylor expansion around its projection on $\mathcal{M}$, and the lower bound on the non-zero curvature. Proposition 4 adds a Grönwall estimate near the strict local minimum to show that, for small $\lambda$, the endpoint stays in a neighbourhood of $\theta^\star$.

## Remarks

The KKT points are the points of $\mathcal{M}$ at which the Riemannian gradient of the squared norm vanishes; they are the natural candidates for a minimum-norm stationary point. The result is again about gradient flow and the limit of vanishing weight decay, and it does not by itself compare test risks. In linear regression, the limit is the minimum-norm interpolant, which is the point the unregularised flow reaches only when it starts from $\theta_0 = 0$.
