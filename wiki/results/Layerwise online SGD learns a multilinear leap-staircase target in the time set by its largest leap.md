---
type: result
summary: There is an activation for which a two-layer network trained by layerwise projected online SGD fits a multilinear leap-staircase target in a number of first-layer steps that grows as the input dimension to the largest leap minus one.
rigor: proved
kind: corollary
provenance: published
source: "[[abbe2023leap]]"
locator: "Corollary 2; Appendix E.2"
models: ["[[Two-layer network]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Low-degree polynomial target on a low-dimensional subspace]]", "[[Target on a coordinate subspace]]", "[[Bounded number of latent coordinates as the dimension grows]]", "[[Smooth activation with non-vanishing Hermite coefficients]]", "[[Layerwise projected online SGD]]", "[[Squared loss]]", "[[Random sign initialization of the two-layer network]]"]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let the inputs be standard Gaussian and the labels be the value of the target at the input plus independent sub-Gaussian noise; let the target be a polynomial in $r$ of the input coordinates, $f^\star(x) = g(u)$ where $u$ is the vector of those coordinates, and let $g$ be a **multilinear leap-staircase** function,

$$g(u) = u_1 \cdots u_{r_1} + u_1 \cdots u_{r_2} + \dots + u_1 \cdots u_{r_s},$$

with $0 = r_0 < r_1 < \dots < r_s = r$ and $r_\ell - r_{\ell-1} \ge 2$ for every $\ell$, so that the $\ell$-th monomial adds $r_\ell - r_{\ell-1}$ new coordinates and the largest leap is $D = \max_{\ell} (r_\ell - r_{\ell-1}) \ge 2$. Then there is an activation that satisfies [[Smooth activation with non-vanishing Hermite coefficients]] such that for every accuracy there are choices of the hyperparameters of [[Layerwise projected online SGD]] on a two-layer network of width polynomial in the inverse accuracy for which the first phase runs for $\tilde\Theta(d^{D-1})$ steps and the second for a number of steps polynomial in the inverse accuracy, and the population risk of the trained network is at most the accuracy with high probability.

If the monomials are not nested — for instance if two monomials push the first-layer weights in opposite directions — the result does not apply, and the source says its proof technique does not cover that case.

```quote
Let $h_{*}({\bm{z}})$ be as in (12). Then there is an activation function $\sigma$ satisfying Assumption 1 such that for any $\varepsilon>0$ there are choices of hyperparameters for SGD on a $\mathrm{poly}(1/\epsilon)$-width two-layer network (Algorithm 1) such that for step counts $\overline{T}_{1}=\tilde{\Theta}(d^{\mathrm{Leap}(h_{*})-1})$ and $\overline{T}_{2}=\mathrm{poly}(1/\epsilon)$ we have with high probability $R({\bm{\Theta}}^{\overline{T}_{1}+\overline{T}_{2}})\leq\varepsilon$.
```

> [!notation]
> - $s$ — the number of monomials of the nested sum.
> - $u$ — the vector of the $r$ relevant coordinates of an input.

## Proof

The source states the corollary informally in the main text and proves it in Appendix E.2. The first phase is the sequential alignment of Theorem 2, whose first-layer step count is set by the largest leap and is $\tilde\Theta(d^{D-1})$. The second phase is a linear regression in the output weights, with a ridge penalty, which reaches the required accuracy on a width polynomial in its inverse (Appendix E.2).

## Remarks

- The width is polynomial in the inverse accuracy, not in the input dimension: the network needs enough neurons to fit the target from the aligned features, and the cost of alignment is paid in steps, not in width.
- The target is stated for Gaussian inputs, and its relevant coordinates are a subset of the input coordinates rather than a general subspace ([[Target on a coordinate subspace]]). The source says this restriction comes from its entrywise projection step, which is not rotationally equivariant (Section 3).
- Every leap is at least two, as the source assumes in the section that states the corollary. The restriction is needed for the step count: the paper's $\tilde\Theta(d^{\max(k-1,1)})$ steps for a leap-$k$ target are $\tilde\Theta(d)$ for a vanilla staircase, whereas the corollary's $\tilde\Theta(d^{D-1})$ would give $\tilde\Theta(1)$ at $D=1$ (Section 1 and Section 3.3).
- The paper's Conjecture 1 says that for a fully connected network with polynomially many edges, trained by vanilla online SGD on the squared loss, the time is $\tilde\Theta(d^{\max(\mathrm{Leap}(f^\star), 2)})$; this corollary proves a version for a modified algorithm and a class of multilinear targets, not the conjecture.
- The source writes the target as `h_*`, the number of monomials is not named there but the index sets are `P_1, ..., P_L`, and the largest leap is `D`; this note writes the target as the wiki's $f^\star$, its link as $g$, the index sets as $r_1, \dots, r_s$, and keeps $D$ as the largest leap, because `P` is the number of relevant Boolean coordinates in the merged-staircase result and `L` is the depth in this wiki.
