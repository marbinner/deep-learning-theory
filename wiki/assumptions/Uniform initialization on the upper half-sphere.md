---
type: assumption
summary: The initial parameter is drawn uniformly from the half of the unit sphere on which its correlation with the truth is non-negative.
axis: initialization
source: "[[benarous2021online]]"
locator: "Section 1.3 and Remark 1.8"
review: draft
---

The initial parameter $\theta_0$ is drawn uniformly from the half of the unit sphere on which its correlation with the truth is non-negative, $\theta_0^\top \theta^\star \ge 0$. Its correlation with the truth is therefore of order $d^{-1/2}$, the scale of a uniform draw on the sphere.

```quote
For concreteness, we state our result in the case of random initialization, namely we take $\mu_{N}$ to be the uniform measure conditioned on the upper half sphere $\{m(x)\geq 0\}$. (This conditioning is without loss of generality up to a probability $1/2$ event and is introduced to avoid obvious symmetry issues: see Remark 1.8.)
```

## Remarks

- The source conditions on the upper half-sphere to avoid the symmetry of problems that determine the direction only up to a sign, and says that for even information exponents the restriction is without loss of generality (Remark 1.8).
- The source's Theorem 3.1 is stronger in one respect: it holds uniformly over every start whose correlation with the truth is at least a fixed multiple of $d^{-1/2}$, not only for the uniform draw.
- The source writes the initial parameter `x_0`, the measure `μ_N`, the dimension `N` and the correlation `m(x)`; this note writes $\theta_0$ and $d$.
