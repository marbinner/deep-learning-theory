---
type: definition
kind: property
aliases: [Eigen-gap, Spectral gap of a block]
summary: "The block of eigenvalues of a symmetric matrix from r to s is separated from the rest of the spectrum by a positive gap on either side; the size of the smaller of the two gaps."
source: "[[yu2014useful]]"
locator: "Theorem 2, the assumption that the two gaps around the block are positive"
review: draft
---

In the [[Symmetric matrix perturbation setting]], the block of eigenvalues $\mu_r \ge \mu_{r+1} \ge \dots \ge \mu_s$ of $\Sigma$ has an **eigen-gap** when both gaps around the block are positive,

$$\mathrm{gap} = \min(\mu_{r-1} - \mu_r,\; \mu_s - \mu_{s+1}) > 0,$$

with the conventions $\mu_0 = +\infty$ and $\mu_{n+1} = -\infty$, so that a block that starts at the top or ends at the bottom of the spectrum needs only one gap. The number $\mathrm{gap}$ is the size of the eigen-gap. In the single-index case $r = s$ it is $\min(\mu_{j-1} - \mu_j,\; \mu_j - \mu_{j+1})$: the eigenvalue of interest is strictly between its two neighbours, or is the unique top or bottom eigenvalue.

An eigen-gap is a condition on the population matrix alone. The gap that Theorem 1 asks of is the distance between the population block and the sample eigenvalues immediately outside it, on both sides, taken over the sample eigenvalues $\hat\mu_{s-1}$ downward and $\hat\mu_{r+1}$ upward; Theorem 2 assumes only the population gap, and pays for it with the constant $2$ in the numerator of the bound.

```quote
Let $\Sigma,\hat{\Sigma}\in\mathbb{R}^{p\times p}$ be symmetric, with eigenvalues $\lambda_{1}\geq\ldots\geq\lambda_{p}$ and $\hat{\lambda}_{1}\geq\ldots\geq\hat{\lambda}_{p}$ respectively. Fix $1\leq r\leq s\leq p$ and assume that $\min(\lambda_{r-1}-\lambda_{r},\lambda_{s}-\lambda_{s+1})>0$, where $\lambda_{0}:=\infty$ and $\lambda_{p+1}:=-\infty$. [...] Let $V=(v_{r},v_{r+1},\ldots,v_{s})\in\mathbb{R}^{p\times d}$ and $\hat{V}=(\hat{v}_{r},\hat{v}_{r+1},\ldots,\hat{v}_{s})\in\mathbb{R}^{p\times d}$ have orthonormal columns satisfying $\Sigma v_{j}=\lambda_{j}v_{j}$ and $\hat{\Sigma}\hat{v}_{j}=\hat{\lambda}_{j}\hat{v}_{j}$ for $j=r,r+1,\ldots,s$. Then

$$\|\sin\Theta(\hat{V},V)\|_{\mathrm{F}}\leq\frac{2\min(d^{1/2}\|\hat{\Sigma}-\Sigma\|_{\mathrm{op}},\|\hat{\Sigma}-\Sigma\|_{\mathrm{F}})}{\min(\lambda_{r-1}-\lambda_{r},\lambda_{s}-\lambda_{s+1})}.
$$
```

> [!notation]
> - $\mathrm{gap}$ — the eigen-gap: the smaller of the two gaps between the block of eigenvalues and the rest of the spectrum.
> - $\mu_j$, $\hat\mu_j$ — the $j$-th largest eigenvalue of $\Sigma$ and of $\hat\Sigma$.
> - $r$, $s$ — the first and last index of the block of eigenvalues that the bound concerns.

## Remarks

- The eigen-gap is what the bounds ask for, and the source gives it no value: it assumes the two gaps around the block are positive and writes the smaller of them in the denominator of both bounds. The diagonal example in [[A diagonal example shows the constants of the bound are sharp]] keeps a gap of $2$ throughout and shows the constant of the second bound cannot be improved.
- The condition is on $\Sigma$ only, not on $\hat\Sigma$. The sample eigenvalues near the block may sit anywhere: if the perturbation is small enough they cannot cross the population gaps, by [[Weyl's inequality]], and the sample block stays aligned with the population one.
- The convention $\mu_0 = +\infty$ and $\mu_{n+1} = -\infty$ makes the definition cover the extreme eigenvalues, which are the ones principal component analysis and the spiked models are about.

## See also

- [[Symmetric matrix perturbation setting]] — the pair of matrices the gap is defined for.
- [[Weyl's inequality]] — why a small perturbation cannot close a positive gap.
