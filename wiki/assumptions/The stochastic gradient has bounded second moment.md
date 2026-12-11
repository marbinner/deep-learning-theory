---
type: assumption
summary: The squared norm of the stochastic gradient is bounded in expectation by a constant uniform over the steps of the run.
axis: algorithm
source: "[[zou2019sufficient]]"
locator: "Assumption (A4)"
review: draft
---

The second moment of the stochastic gradient — the gradient of the loss on a minibatch, as in [[Stochastic gradient descent (definition)]] — is uniformly bounded over the steps of the run: there is a constant $G_{\mathrm{sg}} > 0$ with

$$\mathbb{E}\, \lVert g_t \rVert^2 \le G_{\mathrm{sg}}^2 \qquad \text{for every } t ,$$

so no single step can carry an arbitrarily large gradient in expectation. Together with an unbiased gradient this is the standard noise condition for convergence rates of stochastic first-order methods on non-convex objectives.

```quote
The second-order moment of stochastic gradient $\bm{g}_{t}$ is uniformly upper-bounded, i.e., $\mathbb{E}\,\|\bm{g}_{t}\|^{2}\leq G$.
```

> [!notation]
> - $G_{\mathrm{sg}}$ — the uniform bound on the root of the second moment of the stochastic gradient.

## Remarks

- The source writes the stochastic gradient as `\bm{g}_t` and its bound as `G`; the wiki writes $g_t$ and $G_{\mathrm{sg}}$, because `G` is the bound on the gradient of the loss in [[Lipschitz loss in the parameters]] and a page that uses both says which it means.
- The bound is on the stochastic gradient itself, not on its noise: it bounds the whole update, while [[Bounded gradient noise]] bounds the deviation from the mean. The two are independent conditions, and a run can meet one without the other.
- It rules out heavy-tailed gradient noise with infinite second moment, which the tail-index measurements of [[simsekli2019tail]] find in the noise of deep networks; a convergence result that assumes it says nothing about those runs.