---
type: assumption
summary: Every scalar weight of a deep linear network of width one starts within a small negative power of the depth from one, and their product starts between two positive constants.
axis: initialization
source: "[[shamir2019exponential]]"
locator: "Assumption 3"
models: ["[[Deep linear network]]"]
review: draft
---

The weights $w_1, \dots, w_L$ of the single units of a [[Deep linear network of width one|deep linear network of width one]] and depth $L$ start at a point with

$$\max_{l} \bigl|w_l - 1\bigr| \le L^{-c_1} \qquad \text{and} \qquad c_2 \le \prod_{l=1}^{L} w_l \le c_3 ,$$

for positive constants $c_1, c_2, c_3$ that do not depend on the depth. It is the analogue, for a network of width one, of starting every layer of a deep linear network near the identity.

```quote
For some absolute constants $c_{1},c_{2},c_{3}>0$ independent of $k$, gradient descent is initialized at a point $\mathbf{w}(1)$ which satisfies $\max_{j}|w_{j}(1)-1|~\leq~k^{-c_{1}}$ and $c_{2}\leq\prod_{i}w_{i}(1)\leq c_{3}$.
```

> [!notation]
> - $c_1, c_2, c_3$ — positive constants of the condition, independent of the depth.

## Remarks

- The source writes the depth as `k` and states the condition about the first iterate `w(1)`.
- The condition is deterministic. The source justifies it by noting that weights drawn independently and not within $1 \pm L^{-c_1}$ of one have a product that is likely to explode or vanish as the depth grows (Section 3.2); it says that the deterministic conditions of that section hold with high probability for reasonable distributions, and states no distribution of its own.
- The random start of the source's Theorem 1, [[Independent unit-variance scalar weights with mean absolute value below one]], is a different condition on the same part of the setup: weights of mean zero, not near one.
- The source never mentions balancedness. [[Approximate balancedness]] is a condition of a related kind for a deep linear network whose layers are matrices; the comparison is the wiki's.
