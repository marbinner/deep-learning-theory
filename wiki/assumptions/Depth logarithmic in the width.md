---
type: assumption
summary: The depth grows at least logarithmically in the width and in the inverse failure probability.
axis: regime
source: "[[malach2019deeper]]"
locator: "Corollary 4"
review: draft
---

The width $k$ is at least $10$, and the depth $t$ is larger than $c_1\log(k/\delta)+c_2$ for constants $c_1,c_2$ and a failure probability $\delta\in(0,1)$. The depth therefore grows without bound as the width grows or as the required confidence increases.

```quote
There exist two constants $c_{1},c_{2}$, such that
for every width $k\geq 10$ and $\delta\in(0,1)$, for
every depth $t>c_{1}\log(\frac{k}{\delta})+c_{2}$ there exists
a distribution $\mathcal{D}$ on $\mathbb{R}\times\{\pm 1\}$ for which:
```

## Remarks

- The logarithm is what the proof pays for separating the intervals of the Cantor set with the hyperplanes of the network; a depth that grows only logarithmically already suffices for the failure.
- The condition leaves the constants free; the paper does not give them numerically.

> [!notation]
> - $c_1$, $c_2$ — the constants in the depth threshold.
> - $\delta$ — the failure probability: the statement holds with probability at least $1-\delta$.
