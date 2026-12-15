---
type: result
summary: A family of 1-Lipschitz maps containing the affine nonexpansive maps, representing the scalar absolute value, closed under composition and realising parallel compositions is dense in the vector-valued 1-Lipschitz class on every compact set.
rigor: proved
kind: theorem
provenance: published
source: "[[murari2026universal]]"
locator: "Theorem 3.1"
assumes: ["[[Target is a vector-valued 1-Lipschitz map on a compact set]]"]
independent-of: [data, initialization, objective, algorithm, regime]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation with stable intermediate layers]]"]
review: draft
---

Let the target $f^\star$ be a vector-valued 1-Lipschitz map on a compact set $Q \subset \mathbb{R}^{d}$ (in the sense of [[Target is a vector-valued 1-Lipschitz map on a compact set]]), and let the family be a collection of maps from $\mathbb{R}^{d}$ to $\mathbb{R}^{c}$ that, in every pair of dimensions, consists of globally 1-Lipschitz maps and satisfies the four structural properties: it contains every affine nonexpansive map $x \mapsto Ax + b$ — a matrix $A$ of spectral norm at most one and a vector $b$ —; it represents the scalar absolute value $x \mapsto |x|$; it is closed under composition; and it realises parallel compositions on compact sets, so that two maps of the family act on disjoint blocks of coordinates together. Then for every compact $Q$, every target $f^\star$ that is a vector-valued 1-Lipschitz map on $Q$ and every $\varepsilon > 0$, there is a map in the family whose uniform distance to $f^\star$ on $Q$ is less than $\varepsilon$.

> [!notation]
> - $A$ — the matrix of an affine nonexpansive map of the family, with spectral norm at most one; $b$ its translation vector.

```quote
Suppose $(\mathcal{N}(n,m))_{n,m\geq 1}$ satisfies assumptions (A1)–(A4). Then, for every $n,m\geq 1$, every compact set $K\subset\mathbb{R}^{n}$, every $f\in\operatorname{Lip}_{1}(K;\mathbb{R}^{m})$, and every $\varepsilon>0$, there exists $N\in\mathcal{N}(n,m)$ such that $$\sup_{x\in K}\|f(x)-N(x)\|_{2}<\varepsilon.$$
```

> [!notation]
> - $\varepsilon$ — the approximation accuracy of the theorem; the source writes it with the Greek letter epsilon.
> - $N$ — the map of the family that approximates the target; the source writes it with the capital letter N.

## Proof

The source's Section 3: Proposition 2.1 reduces universality to approximate interpolation of finite 1-Lipschitz-compatible datasets, and Theorem 2.1 with Proposition 2.2 represent the interpolant as a reflected proximal map of a convex piecewise-affine function through an explicit Kirszbraun extension; the four structural properties let that map be approximated by elementary nonexpansive operations.

## Remarks

- The theorem is architectural: it says which layerwise constraints on the weights are strong enough to approximate every 1-Lipschitz target, and the four properties are checked for concrete architectures in [[Nonexpansive residual, GroupSort, spline and absolute-value networks approximate every vector-valued Lipschitz function]] and [[Spectrally constrained ReLU networks approximate every vector-valued Lipschitz function]].
- It is qualitative: the statement gives no width or depth bound; [[A nonexpansive network approximates a vector-valued Lipschitz target with error at most two radii plus a term over the square root of the depth]] quantifies the four architectures with exact absolute-value representation.
- The target class is the 1-Lipschitz class with no smoothness beyond it, so no rate that uses smoothness follows from this theorem.