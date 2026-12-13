---
type: assumption
summary: "The labels of the in-context examples and of the query are a centred Gaussian vector given the context points, with the density-normalized Gaussian kernel as covariance."
axis: target
source: "[[tandon2026context]]"
locator: "Corollary 9"
review: draft
---

Let $x_1, \dots, x_n$ be the in-context examples of a prompt and let $y_1, \dots, y_n$ be their labels and $y_{\text{query}}$ the query's. These $n+1$ labels are a centred Gaussian vector given the $n+1$ points themselves — the $n$ examples and the query — with covariance $\Sigma_{ij} = \mathrm{e}^{-\lVert z_i - z_j \rVert^2/(4\tau)} / (s(z_i) s(z_j))$, where $z_1, \dots, z_{n+1}$ is the tuple of the $n$ examples and the query, $\tau > 0$ is a fixed diffusion time and $s(z) = \sum_{i=1}^{n} \mathrm{e}^{-\lVert z - x_i \rVert^2/(4\tau)}$. The covariance is the Gaussian kernel at time $\tau$ without its $(4\pi\tau)^{-d/2}$ prefactor, divided by the kernel sums at the two points; it is the density-normalized Gaussian.

```quote
Let the context points $x^{(1)},\dots,x^{(n)}$ be distinct, let $s(z):=\sum_{i=1}^{n}e^{-\|z-x^{(i)}\|^{2}/(4t)}$, and suppose that the labels, including the label $y^{(n+1)}$ of the query, satisfy $(y^{(1)},\dots,y^{(n+1)})\mid\mathcal{X}\sim\mathcal{N}(0,\Sigma)$ with $\Sigma_{ab}:=e^{-\|z_{a}-z_{b}\|^{2}/(4t)}/(s(z_{a})\,s(z_{b}))$, where $(z_{1},\dots,z_{n+1}):=(x^{(1)},\dots,x^{(n)},{x^{\text{query}}})$.
```

> [!notation]
> - $z$ — a point of the space that holds the tokens: the argument of the kernel, one of the $n+1$ points of the prompt.
> - $\tau$ — the diffusion time of the label covariance: the kernel time that sets the width of the Gaussian the labels are drawn from; the source writes it `t`.
> - $s(z)$ — the unnormalized kernel sum at $z$: $\sum_{i=1}^{n} \mathrm{e}^{-\lVert z - x_i \rVert^2/(4\tau)}$, which normalizes the covariance; the source writes it `s(z)`.

## Remarks

The condition is on the label distribution given the points, not on the points alone: a different tuple of points carries a different covariance, and the labels are not a fixed Gaussian vector on their own. It fixes the mean and the covariance together, so it is stronger than [[Noiseless labels]], which says only that a target function determines the labels, and it is not [[Gaussian label noise]], which adds independent noise to a noiseless label rather than drawing the labels themselves from a Gaussian. The source states this condition inside its Corollary 9 rather than as a named assumption.
