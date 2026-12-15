---
type: result
summary: Under the restricted isometry condition delta_3r + 3 delta_4r < 2 and noise of bounded norm, basis pursuit with that noise bound recovers an r-sparse signal to within a constant times the noise level.
rigor: proved
kind: theorem
provenance: published
source: "[[candes2006stable]]"
locator: "Theorem 1"
about: ["[[Compressed sensing]]"]
assumes: ["[[The target signal is r-sparse]]", "[[Restricted isometry property of the design matrix to order 4r]]", "[[Bounded measurement noise]]", "[[Basis pursuit with a noise bound]]"]
independent-of: [architecture, initialization, objective]
review: draft
---

Let the target signal $\theta^\star \in \mathbb{R}^d$ be $r$-sparse, let the design matrix $X \in \mathbb{R}^{n \times d}$ with $n<d$ (more columns than rows) satisfy the restricted isometry condition $\delta_{3r} + 3 \delta_{4r} < 2$ of [[Restricted isometry property of the design matrix to order 4r]], and let the measurements satisfy the [[Bounded measurement noise|bounded noise condition]] with noise level $\tau$. Let $\hat\theta$ be the solution of [[Basis pursuit with a noise bound]] with that noise level. Then the Euclidean distance $\lVert \hat\theta - \theta^\star \rVert$ is at most a constant times $\tau$, where the constant depends only on the restricted isometry constant of order $4r$.

```quote
Let $S$ be such that $\delta_{3S}+3\delta_{4S}<2$. Then for any
signal $x_{0}$ supported on $T_{0}$ with $|T_{0}|\leq S$ and any
perturbation $e$ with $\|e\|_{\ell_{2}}\leq\epsilon$, the solution
$x^{\sharp}$ to $(P_{2})$ obeys

$$\|x^{\sharp}-x_{0}\|_{\ell_{2}}\leq C_{S}\cdot\epsilon,$$

(5)

where the constant $C_{S}$ may only depend on $\delta_{4S}$. For
reasonable values of $\delta_{4S}$, $C_{S}$ is well behaved; e.g. $C_{S}\approx 8.82$ for $\delta_{4S}=1/5$ and $C_{S}\approx 10.47$ for $\delta_{4S}=1/4$.
```

## Proof

The source proves Theorem 1 in Section 2.1. The solution $\hat\theta$ lies within $2\tau$ of the noiseless measurements along $X$ (the tube constraint) and lies in the cone of descent of the $\ell_1$ norm at $\theta^\star$ (the cone constraint). The restricted isometry condition shows that every vector in that cone is measured with norm comparable to its own, so the intersection of the tube and the cone has radius of order $\tau$; the constant depends only on the restricted isometry constant $\delta_{4r}$.

## Remarks

- The source writes the measurement matrix as `A`, the sparsity as `S`, the target signal as `x_0`, the noise level as `\epsilon` and the solution as `x^\sharp`. This note writes them $X$, $r$, $\theta^\star$, $\tau$ and $\hat\theta$, with the design matrix normalization of [[Compressed sensing (definition)|compressed sensing]].
- The constant in the bound may depend only on the restricted isometry constant of order $4r$, not on the signal, its support, the dimension or the noise level. The source reports the numerical values $8.82$ for $\delta_{4r} = 1/5$ and $10.47$ for $\delta_{4r} = 1/4$.
- The source remarks that for this condition the reconstruction from noiseless data is exact, and that no method can do fundamentally better for arbitrary perturbations of size $\tau$ (Section 1.2).
