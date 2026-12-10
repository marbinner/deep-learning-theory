---
type: assumption
summary: The stochastic gradient is an unbiased estimate whose squared distance from the full gradient has expectation bounded by a constant at every parameter.
axis: algorithm
source: "[[koloskova2023revisiting]]"
locator: "Assumption 1.4"
review: draft
---

The stochastic gradient $g_t$ that [[Gradient clipping (definition)|gradient clipping]] uses at any parameter $\theta$ is an unbiased estimate of the full gradient, $\mathbb{E}[g_t] = \nabla_\theta \mathcal{L}(\theta)$, and there is a constant $\nu > 0$ such that its variance is bounded at every parameter:

$$\mathbb{E}\bigl[ \lVert g_t - \nabla_\theta \mathcal{L}(\theta) \rVert^2 \bigr] \le \nu^2 .$$

The bound is in expectation and not with probability one, so a gradient may be arbitrarily large on a set of small probability; the source calls this the heavy-tailed case and says that it is weaker than a uniform bound on the noise.

```quote
#### Assumption 1.4 (Bounded variance) .

We say that the variance of $f_{\xi}$ is bounded by $\sigma^{2}$ if for all $\mathbf{x}\in\mathbb{R}^{d}$

$$\mathbb{E}\left[\left\|\nabla f_{\xi}(\mathbf{x})-\nabla f(\mathbf{x})\right\|^{2}\right]\leq\sigma^{2}.$$

(7)
```

> [!notation]
> - $\nu$ — the noise scale: the square root of the bound on the expected squared distance between the stochastic and the full gradient.

## Remarks

- The source writes the objective as `f`, its stochastic version for a sample as `f_ξ`, and the parameters as `x`; this note writes $\mathcal{L}$, $g_t$ and $\theta$, as the [[Notation]] does, and writes the noise scale $\nu$ because the wiki's $\sigma$ is the standard deviation of the label noise.
- A uniform bound on the noise — a bound that holds with probability one — implies this condition with the same constant, and the converse does not hold. The source says that [[Gaussian gradient noise with a constant covariance]] meets this condition but not a uniform bound: its words are that with Gaussian noise "the assumption of uniform boundness does not hold". It adds that a single outlier in the dataset can make a uniform bound large.
- The condition is on the gradient estimate and so on the algorithm: it fixes how the gradient is estimated, not the objective. It does not say that the estimate is symmetric about the full gradient, and the page [[Gradient clipping]] reports what follows when it is not.
