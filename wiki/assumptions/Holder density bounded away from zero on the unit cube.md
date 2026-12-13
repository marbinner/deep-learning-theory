---
type: assumption
title: "Hölder density bounded away from zero on the unit cube"
summary: The target is a law on the unit cube with a Hölder density of order s greater than two, bounded away from zero, with derivatives extending continuously to the boundary.
axis: data
source: "[[gao2026local]]"
locator: "Assumption 2.3"
review: draft
---

The target law $P$ admits a density $g$ supported on the unit cube $\Xi = [0, 1]^d$ that is bounded away from zero there and Hölder smooth of order $s > 2$ up to the boundary: the infimum of $g$ over the cube is at least $\kappa$, and the norm of $g$ in the Hölder space of order $s$ on the cube is at most $M$. The integer order of the derivatives that the norm bounds is one below the ceiling of $s$, and the Hölder exponent of those derivatives is $s$ minus that integer, in $(0, 1]$. The norm bounds the derivatives through that order and the Hölder seminorms of the derivatives of exactly that order, and the derivatives extend continuously from the interior to the boundary.

```quote
Assumption 2.3 (Hölder density on the unit cube).

Fix $s>2$, $\kappa>0$, and $M>0$. Let $\mathcal{D}=[0,1]^{d}$, $k=\lceil s\rceil-1$, and $\alpha=s-k\in(0,1]$. The target law $P$ admits a density $p$ supported on $\mathcal{D}$ such that [...]

$\inf_{y\in\mathcal{D}}p(y)\geq\kappa,\qquad\|p\|_{C^{k,\alpha}(\mathcal{D})}\leq M.$ [...]
```

> [!notation]
> - $P$ — the target distribution: the law of one observation of the data, a probability law on $\mathbb{R}^d$.
> - $g$ — the density of the target distribution, with respect to Lebesgue measure. The source writes it `p`; the wiki reserves $p$ for the number of trainable parameters.
> - $\Xi$ — the unit cube $[0, 1]^d$, the support of the target. The source writes it `\mathcal{D}`; the wiki reserves $\mathcal{D}$ for the data distribution.
> - $s$ — the order of the Hölder smoothness of the density on the cube, greater than two. The integer order of the derivatives that the Hölder norm bounds is one below the ceiling of $s$.
> - $\alpha$ — the Hölder exponent of the derivatives of the order one below the ceiling of $s$: $s$ minus that integer, in $(0, 1]$.
> - $\beta$ — the order of the smoothing bias: the exponent of the noise scale in the bound.
> - $\kappa$ — the lower bound on the density on the cube.
> - $M$ — the upper bound on the Hölder norm of the density.

## Remarks

- The source writes the cube `\mathcal{D}`, the density `p`, the integer order of the derivatives `k`, the Hölder exponent `\alpha`, the class `\mathcal{P}_{s}(\mathcal{D},\kappa,M)` and the norm `\|p\|_{C^{k,\alpha}(\mathcal{D})}`; this note writes the cube $\Xi$ and the density $g$, and names the rest in the declarations above. The Hölder norm of a function bounds the supremum norms of all its partial derivatives up to the integer order and the Hölder seminorms of the partial derivatives of exactly that order.
- The smoothness of the density measures smoothness on the cube, including up to its boundary; it is a different quantity from the order $\beta$ of the [[Gaussian smoothing bias of order beta]] condition, which measures the smoothing bias of a density on all of $\mathbb{R}^d$. The source says that smoothness on the cube alone does not imply an $O(\sigma^s)$ bias for $s > 1$, because Gaussian smoothing carries mass across the boundary of the cube, and that even the uniform density incurs a first-order total variation bias (Section 1.2, Section 8).
- The density bounded away from zero rules out a target supported on a lower-dimensional set inside the cube; the source's construction uses the lower bound to control the reciprocal of the smoothed approximating density on a set of high probability (Section 8).
- The condition restricts the target alone: nothing is assumed of how the sample is drawn beyond the target being the law of each observation.