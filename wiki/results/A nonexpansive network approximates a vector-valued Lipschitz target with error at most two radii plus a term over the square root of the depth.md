---
type: result
summary: Each of the four architectures with exact absolute-value representation has networks of width of order the depth times the dimension plus the covering number, with error at most twice the cover radius plus a term over the root depth.
rigor: proved
kind: theorem
provenance: published
source: "[[murari2026universal]]"
locator: "Theorem 5.1"
assumes: ["[[Target is a vector-valued 1-Lipschitz map on a compact set]]"]
independent-of: [data, initialization, objective, algorithm, regime]
uses: ["[[Approximation error (definition)]]"]
quantity: ["[[Approximation error (definition)]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation with stable intermediate layers]]"]
review: draft
---

Let the target $f^\star$ be a vector-valued 1-Lipschitz map on a nonempty compact set $Q \subset \mathbb{R}^{d}$ contained in a ball of radius $R_\mathrm{dom}$, with values of norm at most $B_\infty$, and let the architecture be any one of the four of [[Nonexpansive residual, GroupSort, spline and absolute-value networks approximate every vector-valued Lipschitz function]] — residual, GroupSort, spline and absolute-value networks — each of which represents the scalar absolute value exactly. Then for every cover radius $\rho > 0$ and every integer $L \ge 1$ there is a network $N$ of the architecture with

$$\sup_{x \in Q} \lVert N(x) - f^\star(x) \rVert_2 \le 2\rho + \frac{C(R_\mathrm{dom}, B_\infty)}{\sqrt{L}} \left(1 + \frac{2R_\mathrm{dom}}{\rho}\right)^{d/2},$$

where $C(R_\mathrm{dom}, B_\infty)$ is an explicit constant depending only on the two radii, and the network can be chosen with width of order

$$L\,(d + c) + \left(1 + \frac{2R_\mathrm{dom}}{\rho}\right)^{d}$$

and depth of order $L$: the cover radius trades the two terms of the error, and the width grows exponentially in the input dimension through the covering number of the domain.

```quote
Fix $n,m\in\mathbb{N}$, and consider $\mathcal{C}\in\{\mathcal{R},\mathcal{G},\mathcal{P},\mathcal{A}\}$. Let $K\subset\mathbb{R}^{n}$ be nonempty and compact, with $K\subseteq B_{R}(0)$, $R>0$, and let $f\in\mathrm{Lip}_{1}(K;\mathbb{R}^{m})$ satisfy $\sup_{x\in K}\|f(x)\|_{2}\leq B$. [...] For every $\rho>0$ and integer $L\geq 1$, there exists $N_{L,\rho}\in\mathcal{C}(n,m)$ such that $$\sup_{x\in K}\|N_{L,\rho}(x)-f(x)\|_{2}\leq 2\rho+\frac{C(R,B)}{\sqrt{L}}\left(1+\frac{2R}{\rho}\right)^{n/2}.$$ [...] Moreover, the network can be chosen with $$\mathrm{width}(N_{L,\rho})=\mathcal{O}\left(L(n+m)+\left(1+\frac{2R}{\rho}\right)^{n}\right),\quad\mathrm{depth}(N_{L,\rho})=\mathcal{O}(L).$$
```

> [!notation]
> - $R_\mathrm{dom}$ — the radius of the ball that contains the compact domain; the source writes it with the capital letter R, which the wiki reserves for the risk.
> - $B_\infty$ — the bound on the norm of the values of the target on its domain; the source writes it with the capital letter B, which the wiki reserves for the batch size.
> - $c$ — the output dimension of the networks; the source writes it with the lower-case letter $m$, and the input dimension with $n$.
> - $C(R_\mathrm{dom}, B_\infty)$ — an explicit constant depending only on the radius of the domain and the bound on the values of the target; the source writes it with the letter C and two arguments.
> - $\rho$ — the radius of the cover of the domain: the construction approximates the target on a $\rho$-net, and the two terms of the error trade off against it.
> - $N$ — the approximating network; the source writes it with the capital letter N, and indexes it by the depth $L$ and the cover radius.

## Proof

The source's Section 5: a standard covering argument builds a $\rho$-net of the domain, the target is interpolated on the net by a reflected proximal map of a convex piecewise-affine function through the explicit Kirszbraun extension, and the map is approximated by iterating nonexpansive operations, which the architecture realises with the stated width and depth; nonexpansiveness keeps the interpolation error from growing with the number of iterations.

## Remarks

- The width bound is exponential in the input dimension through the covering number $(1 + 2R_\mathrm{dom}/\rho)^d$, and the source says the construction does not aim at optimally-sized networks, leaving more efficient interpolation sets to future work (Section 5).
- Spectrally constrained ReLU networks are excluded from the quantitative theorem, which relies on exact representations of the absolute value: for ReLU networks the additional approximation introduces an error that must be accounted for in the network complexity bounds ([[Spectrally constrained ReLU networks approximate every vector-valued Lipschitz function]]).
- The error bound has no rate in any smoothness of the target, because the 1-Lipschitz class has none beyond the Lipschitz bound; the depth enters only through the $1/\sqrt{L}$ term.