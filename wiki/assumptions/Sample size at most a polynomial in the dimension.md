---
type: assumption
summary: The number of samples is at most a polynomial in the input dimension, so that a sample is separated at the scale of the sphere.
axis: regime
source: "[[bubeck2023universal]]"
locator: "Remark 1.1"
review: draft
---

The number of samples is at most a polynomial in the input dimension, $n \le \mathrm{poly}(d)$, with a degree that does not depend on the dimension. Under it a sample of uniform points on the unit sphere has all pairwise distances at least one, with probability $1 - \mathrm{e}^{-\Omega(d)}$, which is what the interpolation construction of the source needs.

```quote
Indeed, with probability $1-e^{-\Omega(d)}$ we have $||x_{i}-x_{j}||\geq 1$ for all $1\leq i\neq j\leq n$ so long as $n\leq\mathrm{poly}(d)$.
```

> [!notation]
> - $\mathrm{poly}$ — a polynomial in the input dimension whose degree does not depend on the dimension.

## Remarks

- The condition is the one that makes the points of a uniform sample on the sphere well separated: the probability that two of $n$ points are closer than one is at most of order $n^2$ times the probability for one pair, which is exponentially small in $d$ when $n$ grows at most polynomially.
- It is a condition on how the sample size compares with the dimension, and it fixes nothing about the distribution of the inputs; the construction that uses it takes them uniform on the sphere.
