---
type: assumption
summary: "The weights of the directions of the target fall as a power of their rank, with an exponent above one half, so that the sum of the squared weights stays bounded as directions are added."
axis: target
source: "[[ren2025emergence]]"
locator: "Proposition 2.2, Section 2.3"
review: draft
---

The target is a weighted sum over $P$ directions, and the weight of the $k$-th one is

$$a_k^\star = \frac{k^{-\gamma}}{Z}, \qquad \gamma > \tfrac12,$$

where $Z$ makes the squares of the weights add up to one.

```quote
Consider the same setting as Theorem 2.1, and suppose $a_{p}=p^{-\beta}/Z$ where $\beta>1/2$ and $Z=\sum_{p=1}^{P}p^{-2\beta}$ is the normalizing constant.
```

> [!notation]
> - $P$ — the number of directions of the target. Here $P$ counts directions, not parameters.
> - $a_k^\star$ — the weight of the $k$-th direction in the target.
> - $\gamma$ — the exponent with which the weights fall.
> - $Z$ — the constant that normalizes the weights.

## Remarks

- For $\gamma > 1/2$ the sum of $k^{-2\gamma}$ converges, so a fixed number of directions carries most of the target, however large $P$ is. For $\gamma < 1/2$ the weight is spread over all $P$ directions.
- The source prints the sum of the squares $k^{-2\gamma}$ as the normalizing constant. The squares of the weights add up to one when $Z$ is the square root of this sum. The orders of magnitude are the same, because both are bounded for $\gamma > 1/2$.
- The source writes the exponent as `\beta`. [[Scale-free sum of even ridge functions with a nonzero second Hermite coefficient]] uses the same power law with any exponent $\gamma > 0$.
