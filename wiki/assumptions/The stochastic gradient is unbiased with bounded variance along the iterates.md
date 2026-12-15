---
type: assumption
aliases: [Bounded variance along the iterates]
summary: At every iterate the stochastic gradient is an unbiased estimate of the full gradient and its expected squared error is at most a constant.
axis: algorithm
source: "[[ghadimi2013stochastic]]"
locator: "A1"
review: draft
---

At every iterate along the run, the stochastic gradient is an unbiased estimate of the full gradient and its expected squared distance from the full gradient is at most a constant. Writing $\theta_k$ for an iterate and $g_k$ for the stochastic gradient evaluated there,

$$\mathbb{E}[g_k] = \nabla_\theta \mathcal{L}(\theta_k) \qquad \text{and} \qquad \mathbb{E}\bigl[ \lVert g_k - \nabla_\theta \mathcal{L}(\theta_k) \rVert^2 \bigr] \le \nu^2 ,$$

where the expectation is over the gradient noise and $\nu \ge 0$ is a constant.

This is the condition of the source's Assumption A1. The source says it is slightly weaker than the standard setting in which the noise vectors are independent across steps, since it does not assume independence across steps. It bounds the variance along the iterates only; the global bounded variance condition bounds the variance at every parameter, which is stronger.

```quote
A1: For any $k\geq 1$, we have

a)
$\displaystyle\,\,\mathbb{E}[G(x_{k},\xi_{k})]=\nabla f(x_{k}),$

(1.2)

b)
$\displaystyle\,\,\mathbb{E}\left[\|G(x_{k},\xi_{k})-\nabla f(x_{k})\|^{2}\right]\leq\sigma^{2},$

(1.3)

for some parameter $\sigma\geq 0$.
```

> [!notation]
> - $g_k$ — the stochastic gradient evaluated at the iterate $\theta_k$.
> - $\nu$ — the noise scale: the square root of the bound on the expected squared distance between the stochastic and the full gradient along the iterates.

## Remarks

- The source writes the objective `f`, the iterates `x_k`, the stochastic gradient `G(x_k, ξ_k)` and the variance bound `σ`; this note writes $\mathcal{L}$, $\theta_k$, $g_k$ and $\nu$, since the wiki's $\sigma$ is the standard deviation of the label noise.
- For the [[Randomized stochastic gradient method]] of the same source, the source's $x_k$ is $\theta_{k-1}$ in the notation of this wiki, so its Assumption A1 bounds the variance at each iterate of that run for every $k \ge 1$.
