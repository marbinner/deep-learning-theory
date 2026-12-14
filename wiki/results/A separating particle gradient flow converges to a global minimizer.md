---
type: result
summary: A Wasserstein gradient flow of a 2-homogeneous measure-valued objective on $\mathbb{R}^D$ with $D\ge 2$ that starts with a separating support converges, if it converges at all, to a global minimizer.
rigor: proved
kind: theorem
provenance: published
source: "[[chizat2018global]]"
locator: "Theorem 3.3"
uses: ["[[The many-particle limit is a Wasserstein gradient flow]]"]
review: draft
---

Let $\mathcal{W}=\mathbb{R}^D$ with $D\ge 2$, and let the feature map $\Phi$ of [[The many-particle limit is a Wasserstein gradient flow]] be differentiable with $d\Phi$ locally Lipschitz, the regularizer $V$ be semiconvex, and both be positively 2-homogeneous: multiplying the parameter by a positive scalar multiplies each of them by its square. Let $R$ be convex, differentiable, with a differential that is Lipschitz on bounded sets and bounded on sublevel sets, and assume the Sard-type regularity of Assumption 3.2 of the source.

Let $\rho_t$ be a Wasserstein gradient flow of $F$ such that, for some $0<r_1<r_2$, the support of $\rho_0$ is contained in the ball $\lVert\theta\rVert\leq r_2$ and separates the spheres $\lVert\theta\rVert=r_1$ and $\lVert\theta\rVert=r_2$: every continuous path from the inner sphere to the outer sphere meets the support. If $\rho_t$ converges in $W_2$ to a distribution $\rho_\infty$, then $\rho_\infty$ is a global minimizer of $F$ over the nonnegative measures on $\mathcal{W}$. In particular, if classical particle gradient flows are initialized in the ball $\lVert\theta\rVert\leq r_2$ and their initial empirical distributions converge weakly to $\rho_0$, then (the limits in $t$ and $m$ can be interchanged)

$$\lim_{t,m\to\infty}F(\hat\rho_{m,t})=\min_{\rho}F(\rho) .$$

```quote
We now state our first global convergence result. It involves a condition on the initialization, a separation property, that can only be satisfied in the many-particle limit. In an ambient space $\Omega$, we say that a set $C$ separates the sets $A$ and $B$ if any continuous path in $\Omega$ with endpoints in $A$ and $B$ intersects $C$. [...] #### Theorem 3.3 .

Under Assumptions 3.2, let $(\mu_{t})_{t\geq 0}$ be a Wasserstein gradient flow of $F$ such that, for some $0<r_{a}<r_{b}$, the support of $\mu_{0}$ is contained in $B(0,r_{b})$ and separates the spheres $r_{a}{\mathbb{S}}^{d-1}$ and $r_{b}{\mathbb{S}}^{d-1}$. If $(\mu_{t})_{t}$ converges to $\mu_{\infty}$ in $W_{2}$, then $\mu_{\infty}$ is a global minimizer of $F$ over $\mathcal{M}_{+}(\Omega)$. In particular, if $(\mathbf{u}_{m}(t))_{m\in\mathbb{N},t\geq 0}$ is a sequence of classical gradient flows initialized in $B(0,r_{b})$ such that $\mu_{m,0}$ converges weakly to $\mu_{0}$ then (limits can be interchanged)

$$\lim_{t,m\to\infty}F(\mu_{m,t})=\min_{\mu\in\mathcal{M}_{+}(\Omega)}F(\mu).$$
```

> [!notation]
> - $r$ — the radius of a sphere centred at the origin.
> - $\rho_\infty$ — the limit distribution of the flow.
> - $\mathcal{U}$ — the space of the positions in the partially 1-homogeneous case of Theorem 3.5 of the source, whose domain is a box $[-r_0,r_0]\times\mathcal{U}$ over it.

## Proof

In the source, Appendix C: a criterion (Proposition C.1) for a Wasserstein gradient flow to escape neighborhoods of non-optimal measures, which holds for any initialization, and then the separation of the support is preserved by the dynamics (Appendix C.3), so the flow of the theorem satisfies the criterion.

## Remarks

The theorem assumes that the flow converges; it does not prove convergence, and it gives no rate. The source describes the result as non-quantitative.

The partially 1-homogeneous case is Theorem 3.5 of the source, whose domain is a box $[-r_0,r_0]\times\mathcal{U}$ with $r_0>0$ over a second space $\mathcal{U}$: the support of the initialization is contained in that box and separates the two parallel slices $\{-r_0\}\times\mathcal{U}$ and $\{r_0\}\times\mathcal{U}$ instead of two spheres. That case applies to single-hidden-layer networks with a bounded activation such as a sigmoid (Proposition 4.2). The 2-homogeneous case applies to ReLU-like units after a differentiable reparameterization (Proposition 4.3).