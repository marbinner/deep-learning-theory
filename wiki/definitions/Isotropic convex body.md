---
type: definition
kind: object
axis: data
summary: A convex body is isotropic when a vector drawn uniformly from it has zero mean and identity covariance, the scaling in which its volume is spread around the sphere of radius root d.
source: "[[vershynin2015estimation]]"
locator: "Section 3.2, Eq. (3.1)"
review: draft
---

A **convex body** $\mathcal{K} \subset \mathbb{R}^d$ is a closed, bounded, convex set with non-empty interior. It is **isotropic** when a vector $u$ drawn uniformly from it according to the Lebesgue measure has zero mean and identity covariance,

$$\mathbb{E} u = 0, \qquad \mathbb{E} u u^\top = I_d .$$

```quote
These results assume that $K$ is isotropic, which means that
the random vector $X$ distributed uniformly in $K$ (according to the Lebesgue measure)
has zero mean and identity covariance:

$$\E X=0,\quad\E XX^{\mathsf{T}}=I_{n}.$$

(3.1)

Isotropy is just an assumption of proper scaling – one can always make a convex body $K$
isotropic by applying a suitable invertible linear transformation.
```

> [!notation]
> - $\mathcal{K}$ — the convex body: a closed, bounded, convex subset of $\mathbb{R}^d$ with non-empty interior.
> - $u$ — a vector drawn uniformly from $\mathcal{K}$ according to the Lebesgue measure. The source writes `X` for it.

## Remarks

- Isotropy fixes the second moment of the uniform distribution on the body, so it is a choice of scale and shape; any convex body can be put in this position by an invertible affine map, a translation and a linear map. The source says an invertible linear transformation, which is enough once the body is centred.
- The body is a condition on the data because it fixes the distribution of an input: an input drawn uniformly from $\mathcal{K}$ is a draw from the distribution that the results below are about. The source states its results for this distribution, not for a dataset.
- The source writes the dimension as `n`; this wiki writes the input dimension as $d$, and the statements below use $d$.
