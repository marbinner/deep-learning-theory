---
type: result
summary: If a Wasserstein gradient flow of a partially one-homogeneous measure-valued objective starts from a separating support and converges, its limit is a global minimizer, and the particle flows converge to the minimum.
rigor: proved
kind: theorem
provenance: published
source: "[[chizat2018global]]"
locator: "Theorem 3.5"
assumes: ["[[Partially one-homogeneous parameterization]]", "[[Separating initialization]]", "[[Convex loss with a Lipschitz differential]]", "[[Wasserstein gradient flow]]"]
independent-of: ["data", "target", "regime"]
uses: ["[[The many-particle limit is a Wasserstein gradient flow]]"]
about: ["[[Global convergence in the mean-field regime]]"]
review: draft
---

Let the parameter space be $\mathcal{W}=\mathbb{R}\times\mathcal{Z}$, and let the feature map $\Phi$ and the regularizer $V$ of [[The many-particle limit is a Wasserstein gradient flow]] be those of [[Partially one-homogeneous parameterization]]: $\Phi(c,\theta)=c\,\psi(\theta)$ and $V(c,\theta)=|c|\,\tilde V(\theta)$, with $\psi$ and $\tilde V$ bounded and differentiable with Lipschitz differential. Let $R$ be a [[Convex loss with a Lipschitz differential|convex loss with a Lipschitz differential]], and assume the Sard-type regularity and the boundary conditions of Assumptions 3.4 of the source.

Let $\rho_t$ be a [[Wasserstein gradient flow]] of $F$ from an initial distribution $\rho_0$ that satisfies [[Separating initialization]] in its form for the partially 1-homogeneous case. If $\rho_t$ converges in $W_2$ to a distribution $\rho_\infty$, then $\rho_\infty$ is a global minimizer of $F$ over the nonnegative measures on $\mathcal{W}$. In particular, if particle gradient flows have initial empirical distributions that converge to $\rho_0$, then

$$\lim_{t,m\to\infty}F(\hat\rho_{m,t})=\min_{\rho}F(\rho) .$$

> [!notation]
> - $\rho_\infty$ — the limit distribution of the flow.

```quote
Under Assumptions 3.4, let $(\mu_{t})_{t\geq 0}$ be a Wasserstein gradient flow of $F$ such that for some $r_{0}>0$, the support of $\mu_{0}$ is contained in $[-r_{0},r_{0}]\times\Theta$ and separates $\{-r_{0}\}\times\Theta$ from $\{r_{0}\}\times\Theta$. If $(\mu_{t})_{t}$ converges to $\mu_{\infty}$ in $W_{2}$, then $\mu_{\infty}$ is a global minimizer of $F$ over $\mathcal{M}_{+}(\Omega)$. In particular, if $(\mathbf{u}_{m}(t))_{m\in\mathbb{N},t\geq 0}$ is a sequence of classical gradient flows initialized in $[-r_{0},r_{0}]\times\Theta$ such that $\mu_{m,0}$ converges to $\mu_{0}$ in $W_{2}$ then (limits can be interchanged) $$\lim_{t,m\to\infty}F(\mu_{m,t})=\min_{\mu\in\mathcal{M}_{+}(\Omega)}F(\mu).$$
```

## Proof

In the source, Appendix C.4.2: Theorem C.17 proves the statement for the projection of the flow onto the position domain, and Theorem 3.5 is its corollary. The proof uses the criterion of Proposition C.4, by which a flow escapes a neighborhood of a non-optimal measure when it carries mass where the potential is negative; Lemma C.13, by which the flow preserves the separation of the two slices; and Lemma C.18, which handles the case in which the mass sits on a ridge of the potential and a particle has to slide along it before it reaches the region where the potential is negative.

## Remarks

- The theorem assumes that the flow converges. It does not prove convergence and it gives no rate; the source calls its results non-quantitative ([[chizat2018global]], Section 1.1).
- The source writes that a gradient flow that does not converge is "an unexpected (in some sense adversarial) behavior" and that it could not exclude it under interesting assumptions ([[chizat2018global]], Section 3.2).
- The 2-homogeneous counterpart is [[A separating particle gradient flow converges to a global minimizer]]: there the two sets are spheres, the structural condition is 2-homogeneity of $\Phi$ and $V$, and the conclusion is the same.
- The statement names no model system because it is about a measure-valued optimization problem, not about a network. Its application to a single-hidden-layer network with a bounded activation is [[A separating particle gradient flow of a sigmoid network converges to a global minimizer]].
- The source writes the parameter space as `\Omega`, the position domain as `\Theta`, the output weight as `w` and the distribution as `\mu`; this note uses the symbols of [[The many-particle limit is a Wasserstein gradient flow]] and of [[Partially one-homogeneous parameterization]].
