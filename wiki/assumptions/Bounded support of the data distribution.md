---
type: assumption
summary: The data distribution is supported in a ball of a given radius around the origin.
axis: data
source: "[[chen2023sampling]]"
locator: "Section 3.2"
review: draft
---

The data distribution $q$ is supported in the ball of radius $r \ge 1$ around the origin: every draw from it lies in $\{x : \lVert x \rVert \le r\}$. Nothing is assumed of a density: the data may lie on a lower-dimensional set, and may be an empirical distribution.

```quote
We now elaborate upon the implications of our results under the sole assumption that the data distribution $q$ is compactly supported, $\supp q\subseteq\mathsf{B}(0,R)$. In particular, we do not assume that $q$ has a smooth density w.r.t. Lebesgue measure, which allows for studying the case when $q$ is supported on a lower-dimensional submanifold of $\mathbb{R}^{d}$ as in the manifold hypothesis.
```

> [!notation]
> - $q$ — the data distribution: the distribution that the sampler is meant to draw a sample from.
> - $r$ — the radius of the ball that contains the support of the data distribution.

## Remarks

- The source writes the radius as `R`; this note writes it as $r$, because $R$ is the risk in the wiki's notation, and takes $r \ge 1$ in the corollaries that use this condition, and a radius below one is covered by taking $r = 1$.
- This is the [[manifold hypothesis]] as a condition on the support: the data may be supported on a set of dimension below $d$, which the Lipschitz score assumption excludes and which makes the KL divergence from the Gaussian infinite. The source says that no non-trivial total variation guarantee is possible in this case, because the sampler's output has full support (Section 3.2).