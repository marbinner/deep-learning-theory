---
type: assumption
summary: Each coordinate of the target coefficient vector is nonzero with probability epsilon and has magnitude proportional to the square root of the ratio of samples to features.
axis: target
source: "[[li2021minimum]]"
locator: "Section 2.1, Eq. (11)"
models: ["[[Linear regression]]"]
review: draft
---

The target coefficient vector $\theta^\star \in \mathbb{R}^p$ has independent coordinates, each of which is zero with probability $1-s$ and equal to $M\sqrt{\delta}$ with probability $s$, where $s \in (0,1)$ is the sparsity ratio, $M > 0$ is the magnitude of a nonzero entry, and $\delta = n/p$ is the ratio of the sample size to the number of features. The number of nonzero coordinates therefore concentrates around $s p$.

```quote
Linear sparsity. Suppose that each coordinate of $\bm{\theta}^{\star}=[\theta^{\star}_{i}]_{1\leq i\leq p}$ is identically and independently drawn as follows

$$\theta^{\star}_{i}\overset{\mathrm{i.i.d.}}{\sim}\epsilon\mathcal{P}_{M\sqrt{\delta}}+(1-\epsilon)\mathcal{P}_{0},$$

(11)

where $\mathcal{P}_{c}$ denotes the Dirac measure at point $c\in\mathbb{R}$,
and $M>0$ is some given quantity that determines the magnitude of a non-zero entry.
In words, each coordinate is non-zero (and with magnitude $M\sqrt{\delta}$) with probability $\epsilon$.
```

> [!notation]
> - $s$ — the sparsity ratio: the probability that a coordinate of the target is nonzero.
> - $M$ — the magnitude of a nonzero coordinate of the target, up to the factor $\sqrt{\delta}$.
> - $\delta$ — the ratio of the sample size to the number of features, $n/p$.

## Remarks

- The number of nonzero coordinates grows with the number of features, in contrast with [[Sparse target coefficients]], where it is fixed. The paper calls this the linear sparsity regime.
- The factor $\sqrt{\delta}$ makes the signal-to-noise ratio $s M^2 / \sigma^2$ independent of the number of features.
