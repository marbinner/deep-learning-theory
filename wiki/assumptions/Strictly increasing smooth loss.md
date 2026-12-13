---
type: assumption
summary: The scalar loss of the one-dimensional deep linear network is differentiable, Lipschitz continuous and strictly increasing on every interval of the stated form, and above its global infimum on the prediction range.
axis: objective
source: "[[shamir2019exponential]]"
locator: "Assumption 1"
review: draft
---

The scalar function $g$ of the one-dimensional objective $g(\prod_{i=1}^{k} w_i)$ is differentiable, Lipschitz continuous and strictly monotonically increasing on any interval $[-\frac{1}{2}, z)$ with $z > 0$. Moreover, the values of $g$ on the prediction range $[-\frac{1}{2}, \infty)$ lie strictly above its global infimum, $\inf_{p \in [-\frac{1}{2}, \infty)} g(p) - \inf_{p \in \mathbb{R}} g(p) > 0$, so the loss takes values above its infimum wherever the network can carry the prediction.

```quote
$f:\mathbb{R}\rightarrow\mathbb{R}$ is differentiable, Lipschitz continuous and strictly monotonically increasing on any interval $[-\frac{1}{2},z)$ where $z>0$. Moreover, $\inf_{p\in[-\frac{1}{2},\infty)}f(p)-\inf_{p\in\mathbb{R}}f(p)>0$.
```

> [!notation]
> - $g$ — the scalar loss of the one-dimensional deep linear network, a function of the prediction $\prod_{i=1}^{k} w_i$; the source states it on $\mathbb{R}$ as `f` and studies the convergence time of gradient descent on `f(prod w_i)` as a function of the depth.
> - $z$ — the right end of the interval on which the loss is required to increase; it is positive, and the interval starts at $-\frac{1}{2}$.

## Remarks

- The source writes the scalar loss `f` and the prediction `p`; this wiki reserves $f$ for the output of a model and $p$ for the number of trainable parameters, so this note writes the loss as $g$ and keeps the prediction `p` in the formula of the statement, where it is the source's own letter.
- The source gives examples: $g(x) = (x+1)^{2}$ and $g(x) = \log(1 + \exp(x))$, which it illustrates as the squared loss and the logistic loss with respect to the input/output pair $(1, -1)$ (Section 3).
- The monotonicity on $[-\frac{1}{2}, z)$ and the strict inequality on the infimum rule out a loss that is flat below the prediction range; the source gives its examples with an input/output pair and does not state the assumption as a condition on a target. The source says this is arbitrary and that similar results hold with the roles of positive and negative values reversed (Section 3).