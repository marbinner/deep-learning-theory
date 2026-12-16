---
type: assumption
summary: Each per-example loss is strongly convex in the parameters with the same lower curvature constant.
axis: objective
source: "[[defazio2014saga]]"
locator: "Section 1 and Section 5, Lemma 1"
implies: ["[[Convex loss in the parameters]]", "[[Strong convexity of the training objective]]"]
review: draft
---

Every per-example loss $\ell_i$ is $\mu$-strongly convex as a function of the parameters, with the same constant $\mu > 0$ for all $i$, in the sense of [[Strong convexity of the training objective|strong convexity]]: for all $\theta$ and $\theta'$,

$$\ell_i(\theta') \ge \ell_i(\theta) + \nabla_\theta \ell_i(\theta)^\top (\theta' - \theta) + \frac{\mu}{2}\lVert \theta' - \theta \rVert^2 .$$

Their average $\mathcal{L} = \frac{1}{n}\sum_{i=1}^{n} \ell_i$ is then $\mu$-strongly convex too.

```quote
where $x\in\mathbb{R}^{d}$, each $f_{i}$ is convex and has Lipschitz continuous derivatives with constant $L$.
We will also consider the case where each $f_{i}$ is strongly convex with constant $\mu$, and the “composite” (or proximal) case where an additional regularisation function is added:
```

> [!notation]
> - $\mu$ — the lower curvature constant, the same for every per-example loss.

## Remarks

- The source writes the per-example loss as `f_i`, the parameters as `x` and the strong-convexity constant as `\mu`; the wiki writes $\ell_i$, $\theta$ and $\mu$.
- The source notes that this requirement can be relaxed from strong convexity of each $f_i$ to strong convexity on average, at the cost of a worse geometric rate (Section 2). This condition is therefore the stronger one, under which the theorem of [[SAGA converges linearly on strongly convex finite sums]] is stated.
- The condition is objective-only: it says nothing about the data, the network or the optimizer, and holds of the finite sums of convex losses with a quadratic penalty that motivate variance reduction.
