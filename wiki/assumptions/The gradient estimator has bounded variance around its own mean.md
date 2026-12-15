---
type: assumption
summary: The variance of the gradient estimator around its own mean is bounded by a constant at every parameter, whether or not the estimator is unbiased.
axis: algorithm
source: "[[aicher2019adaptively]]"
locator: "Assumption (A-4)"
review: draft
---

The gradient estimator $\hat g(\theta)$ that an optimizer draws at the parameters $\theta$ has its variance around its own mean bounded at every parameter: there is a constant $V$ with

$$\mathbb{E}\,\lVert \hat g(\theta) - \mathbb{E}\,\hat g(\theta) \rVert^2 \le V \qquad \text{for every } \theta .$$

The bound says nothing about whether the estimator is centered on the gradient: an estimator whose expectation differs from the gradient by a relative factor may still meet it. This is the noise condition under which the source's Theorem 2 proves a convergence rate for a biased estimator.

```quote
Second, we assume that the variance of our stochastic gradient estimator is uniformly bounded.

Assumption (A-4).

$\mathbb{E}\,\|\hat{g}(\theta)-\math{E}\,\hat{g}(\theta)\|^{2}\leq\sigma^{2}$ for all $\theta$.
```

> [!notation]
> - $\hat g(\theta)$ — the gradient estimator at the parameters $\theta$; it may be biased, so its mean need not be the gradient.
> - $V$ — the bound on the variance of the estimator around its own mean; the source writes it `\sigma^{2}`.
> - $\delta$ — the bound on the relative bias of the estimator, which the bound on the variance does not constrain.

## Remarks

- The bound is on the deviation from the estimator's own mean, $\mathbb{E}\,\hat g(\theta)$, and not from the gradient. An estimator with a relative bias $\delta$ therefore meets it while being far from the gradient on average, which is what makes it the condition a rate for biased gradients needs.
- [[The stochastic gradient has bounded second moment]] bounds the second moment of the whole update, and [[Bounded gradient noise]] bounds the deviation from the mean of an *unbiased* estimator; this note's condition is the deviation bound without the unbiasedness. A bound on the second moment of an estimator with relative bias $\delta < 1$ implies this one, since $\mathbb{E}\,\lVert \hat g - \mathbb{E}\,\hat g \rVert^2 \le \mathbb{E}\,\lVert \hat g \rVert^2$.
- [[Bounded variance of the stochastic gradient]] states the same deviation bound but for an estimator that is unbiased, so that its deviation from its own mean is its deviation from the gradient; this note drops the unbiasedness, which the source's Theorem 2 does not assume.
- The source's estimator is the truncated backpropagation estimate of [[Truncated backpropagation through time]], whose variance grows inside a subsequence; [[Randomizing the truncation length with compensation factors removes the bias]] trades that variance against memory, and this condition is what keeps it finite.