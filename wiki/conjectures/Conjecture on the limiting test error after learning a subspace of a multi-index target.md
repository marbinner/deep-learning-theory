---
type: conjecture
summary: If the first layer learns only a subspace of the target's directions under polynomial overparameterization, the limiting test error is at least the squared norm of the part of the target that is not low-degree in the orthogonal directions.
status: open
provenance: published
source: "[[dandi2023how]]"
locator: "Section 3.3, equation (25)"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Polynomial growth of width and sample size with the input dimension]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]", "[[Multi-index teacher with a finite number of directions]]", "[[Symmetric uniform initialization of a two-layer network]]", "[[One full-batch gradient step then ridge regression on a fresh batch]]"]
quantity: ["[[Population risk]]"]
about: ["[[Gaussian equivalence after feature learning]]"]
review: draft
---

Suppose the width $m$ and the sample size $n$ grow at most as $d^{\kappa_1}$ and $d^{\kappa_2}$ with the input dimension $d$, the first layer learns only a subspace $U^\star$ of the target's relevant directions $V^\star$, and the second layer is fitted by ridge regression with any penalty $\lambda$. Then the limiting squared test error satisfies

$$\mathbb{E}\big[(f^\star(z) - \hat f(z))^2\big] \ge \lVert P_{U^\star,>\kappa} f^\star \rVert_\gamma^2 - o(1),$$

where $\kappa = \min\{\kappa_1, \kappa_2\}$ and $P_{U^\star,>\kappa}$ projects in $L^2$ of the standard Gaussian measure onto the functions that are not polynomials of degree at most $\kappa$ in the directions orthogonal to $U^\star$. The source has proved the bounded-width case $\kappa = \kappa_1 = 0$ as Proposition 8 and the proportional case $\kappa_1 = \kappa_2 = 1$ as [[Conditional Gaussian equivalence after one giant first-layer gradient step]], and notes that the general conjecture requires substantial further work.

```quote
Assume that $p={\cal O}(d^{\kappa_{1}})$ and $n={\cal O}(d^{\kappa_{2}})$, and that the first layer $W$ only learns a subspace $U^{\star}\subseteq V^{\star}$. Then, if $\hat{\bm{a}}$ is obtained as in Eq. (13) for any value of $\lambda$,

$$\mathbb{E}\left[\left(f^{\star}(\bm{z})-\hat{f}(\bm{z};W,\hat{\bm{a}})\right)^{2}\right]\geq\lVert P_{U^{\star},>\kappa}f^{\star}\rVert^{2}_{\gamma}-o(1),$$

(25)

where $\kappa=\min(\kappa_{1},\kappa_{2})$ and $\lVert\>\cdot\>\rVert_{\gamma}$ is the norm in $\ell^{2}(\mathbb{R},\gamma)$.
```

> [!notation]
> - $U^\star$ — the subspace of the target's relevant directions that the first layer learns.
> - $V^\star$ — the target's relevant subspace.
> - $\kappa_1$ — the exponent of the dimension in the polynomial bound on the width.
> - $\kappa_2$ — the exponent of the dimension in the polynomial bound on the sample size.
> - $\kappa$ — the minimum of the two exponents.
> - $P_{U^\star,>\kappa}$ — the projection onto functions that are not polynomials of degree at most $\kappa$ in the directions orthogonal to $U^\star$.
> - $z$ — a standard Gaussian test input in $\mathbb{R}^d$.
> - $\gamma$ — the standard Gaussian measure in $\mathbb{R}^d$.
> - $\hat f$ — the second-layer ridge estimator on the trained features.

## Remarks

- The source writes the width as $p$; this note writes $m$.
- The source says the theorem in the proportional case confirms that features in the learned direction can be learned with fewer samples while the component orthogonal to the learned direction still behaves like a kernel method (Section 3.3 and Corollary 11).
