---
type: result
summary: A Wasserstein gradient flow of a 2-homogeneous measure-valued objective that starts with a separating support converges, if it converges at all, to a global minimizer.
rigor: proved
kind: theorem
provenance: published
source: "[[chizat2018global]]"
locator: "Theorem 3.3"
uses: ["[[The many-particle limit is a Wasserstein gradient flow]]"]
review: draft
---

Let $\mathcal{W}=\mathbb{R}^D$, and let the feature map $\Phi$ and the regularizer $V$ of [[The many-particle limit is a Wasserstein gradient flow]] both be positively 2-homogeneous: multiplying the parameter by a positive scalar multiplies each of them by its square. Let $R$ be convex, differentiable, with a differential that is Lipschitz on bounded sets and bounded on sublevel sets, and assume the Sard-type regularity of Assumption 3.2 of the source.

Let $\rho_t$ be a Wasserstein gradient flow of $F$ such that, for some $0<r_1<r_2$, the support of $\rho_0$ is contained in the ball $\lVert\theta\rVert\leq r_2$ and separates the spheres $\lVert\theta\rVert=r_1$ and $\lVert\theta\rVert=r_2$: every continuous path from the inner sphere to the outer sphere meets the support. If $\rho_t$ converges in $W_2$ to a distribution $\rho_\infty$, then $\rho_\infty$ is a global minimizer of $F$ over the nonnegative measures on $\mathcal{W}$. In particular, if particle gradient flows have initial empirical distributions that converge to $\rho_0$, then

$$\lim_{t,m\to\infty}F(\hat\rho_{m,t})=\min_{\rho}F(\rho) .$$

> [!notation]
> - $r$ — the radius of a sphere centred at the origin.
> - $\rho_\infty$ — the limit distribution of the flow.

## Proof

In the source, Appendix C: a criterion (Proposition C.1) for a Wasserstein gradient flow to escape neighborhoods of non-optimal measures, which holds for any initialization, and then the separation of the support is preserved by the dynamics (Appendix C.3), so the flow of the theorem satisfies the criterion.

## Remarks

The theorem assumes that the flow converges; it does not prove convergence, and it gives no rate. The source describes the result as non-quantitative.

The partially 1-homogeneous case is Theorem 3.5 of the source, with the separation condition on an interval in the parameter space instead of two spheres. That case applies to single-hidden-layer networks with a bounded activation such as a sigmoid (Proposition 4.2). The 2-homogeneous case applies to ReLU-like units after a differentiable reparameterization (Proposition 4.3).