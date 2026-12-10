---
type: result
summary: Below a batch of the order of the dimension to the leap index, one full-batch gradient step on the first layer leaves every neuron almost entirely outside the target's index subspace, so it learns no features.
rigor: proved
kind: theorem
provenance: published
source: "[[dandi2023how]]"
locator: "Theorem 4"
models: ["[[Two-layer network]]"]
assumes: ["[[Multi-index model (definition)]]", "[[Noiseless labels]]", "[[Smooth link with bounded derivatives]]", "[[Isotropic Gaussian covariates]]", "[[Smooth activation with zero Gaussian mean]]", "[[Symmetrized initialization with a zero output]]", "[[Squared loss]]", "[[One full-batch gradient step then ridge regression on a fresh batch]]", "[[Sample size below the dimension to the leap index]]"]
excludes: ["[[Non-vanishing captured fraction]]"]
quantity: ["[[Captured fraction of a weight]]"]
about: ["[[Feature learning after one gradient step]]"]
review: draft
---

Let the inputs be [[Isotropic Gaussian covariates|isotropic Gaussian]], $x \sim \mathcal{N}(0, I_d)$, let the labels be $y = f^\star(x)$ with no noise ([[Noiseless labels]]), and let the target be a [[Multi-index model (definition)|multi-index model]] $f^\star(x) = g(Ux)$ with a fixed number $r$ of orthonormal directions, [[Leap index|leap index]] $q \ge 1$ and a link that satisfies [[Smooth link with bounded derivatives]], and let the network be a two-layer network of width $m$ whose activation $\varphi$ satisfies [[Smooth activation with zero Gaussian mean]]. Train it from the [[Symmetrized initialization with a zero output]] by [[One full-batch gradient step then ridge regression on a fresh batch]], the step being taken on the [[Squared loss]] with any step size, and let the batch be

$$n = O(d^{q - \delta}) \quad \text{for some } \delta > 0$$

([[Sample size below the dimension to the leap index]]). Then with probability tending to one, for every unit $i$,

$$\frac{\lVert \varpi_i \rVert^2}{\lVert w_i \rVert^2} \le c\,\frac{\mathrm{polylog}(d)}{d^{(1 \wedge \delta)/2}},$$

where $\varpi_i$ is the projection of the unit's first-layer weight $w_i$ onto the target's index subspace and $c$ is a universal constant: the fraction of the weight that lies in the target's directions vanishes, and for $\delta > 1$ the step does not improve on the random features at initialization. The step therefore does not [[Non-vanishing captured fraction|learn features]].

```quote
Let $\ell$ be the leap index of $f^{\star}$ (3), and assume that $n=\mathcal{O}(d^{\ell-\delta})$ for some $\delta>0$. Then, with probability at least $1-cpe^{-c(\delta)\log(d)^{2}}$, there exists a universal constant $c$ such that for any $i\in[p]$, [...] In other words, for every neuron $i$, only a vanishing fraction of the weight $\bm{w}_{i}^{1}$ lies in the target subspace $V^{\star}$. In particular, if $\delta>1$, this large gradient step does not improve over the initial random feature weights.
```

> [!notation]
> - $c$ — a universal constant.
> - $\delta$ — the exponent by which the batch falls short of the dimension to the leap index.
> - $\varpi_i$ — the projection of the first-layer weight of unit $i$ onto the target's index subspace.
> - $\mathrm{polylog}(d)$ — a polynomial in $\log d$.

## Proof

In the source: the projection of the updated weight is at most of the order of the initial projection plus a term that carries the power of the step size, while the norm of the updated weight grows as the step size times $d^{\delta/2}$ over the width, so the ratio is bounded by the maximum of the initial projection and its $(q-1)$-th power over $d^{\delta/2}$, which is of the stated order (Appendix B.5, proof of Theorem 4). The initial projection is itself of order $\log(d)/\sqrt{d}$ with high probability.

## Remarks

- The bound is on the ratio, so it holds at every step size: a larger step moves the weight further, but the part that leaves the target's subspace grows at least as fast, and the ratio does not improve. The source says in particular that for $\delta > 1$ the step does not improve on the random features at initialization.
- The statement is about the weights only. It does not say that the loss does not fall, and it does not say that no direction outside the index subspace is learned: it bounds the component in the target's own directions.
- Together with [[One gradient step learns a leap-index subspace when the batch reaches the dimension to the leap index]] it places the batch-size threshold of one gradient step at $d^q$, where $q$ is the [[Leap index|leap index]] of the target; the two conditions on the batch do not overlap and neither implies the other.
- The source writes the leap index as `\ell`, the width as `p` and the failure probability with a constant $c(\delta)$; this note writes the leap index $q$ and keeps the bound to the ratio, because $p$ is the number of parameters and $\ell$ the loss in this wiki's notation.
