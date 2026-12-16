---
type: assumption
summary: "The activation is monotonically nondecreasing, and its derivative is at least a positive constant on an interval starting at zero."
axis: architecture
source: "[[yehudai2020learning]]"
locator: "Assumption 4.1(2)"
models: ["[[Learning a single neuron]]"]
review: draft
---

The activation $\varphi$ is monotonically non-decreasing, and there exist constants $\alpha, \gamma > 0$ such that

$$\varphi'(z) \ge \gamma \qquad \text{for all } z \in (0, 2\alpha)$$

wherever the derivative exists. The radius $\alpha$ is the one of [[Marginal spread on the planes spanned by the iterate and the target]] in the source's Assumption 4.1.

```quote
The following holds for some fixed $\alpha,\beta,\gamma>0$:
[...]
$\sigma:\mathbb{R}\mapsto\mathbb{R}$ is monotonically non-decreasing, and satisfies
$\inf_{0<z<2\alpha}\sigma^{\prime}(z)\geq\gamma$.
```

> [!notation]
> - $\alpha$ — the radius of the ball around the origin on which every two-dimensional marginal is bounded below.
> - $\gamma$ — the positive lower bound on the derivative on that interval.
> - $z$ — an argument of the activation.

## Remarks

- The source writes the activation as `σ`; this note writes $\varphi$.
- The source notes that the condition covers ReLU and ReLU-like activations such as leaky ReLU and softplus, as well as sigmoidal activations whose derivative is bounded below on bounded intervals (Section 4). The statement and the theorem that use it assume both this condition and [[Marginal spread on the planes spanned by the iterate and the target]] with the same $\alpha, \beta$.
