---
type: assumption
summary: The representation random vector and the concept label random vector each have finite second moments.
axis: [data, target]
source: "[[belrose2023leace]]"
locator: "Theorem 4.3"
review: draft
---

The jointly distributed representation $x \in \mathbb{R}^d$ and concept label vector $z \in \mathbb{R}^k$ each have finite second moment:

$$\mathbb{E}\lVert x \rVert^2 < \infty, \qquad \mathbb{E}\lVert z \rVert^2 < \infty .$$

```quote
Let ${\mathrm{X}}$ and ${\mathrm{Z}}$ be random vectors taking values in $\mathbb{R}^{d}$ and $\mathbb{R}^{k}$ respectively, each of finite second moment.
```

> [!notation]
> - $z$ — the random vector of concept labels, taking values in $\mathbb{R}^k$.

## Remarks

- For one-hot concept labels of [[One-hot concept labels with positive class probability]], the second moment of $z$ is finite automatically, so the restriction is then only on $x$.
- The source also states the centered case in Theorem 4.2 with the same moment condition; centering is handled by the bias in Theorem 4.3.
