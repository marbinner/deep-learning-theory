---
type: assumption
summary: Over the whole time interval, the limiting population loss is strongly convex in the mean scores of the trained matrices near the path of training, so for each value of the second moments the means relax to one stable point.
axis: trajectory
source: "[[xu2026highdimensional]]"
locator: "Assumption 5"
review: draft
---

Let $\Phi(\bar m,q)$ be the limit of the population loss of an [[Attention-indexed model|attention-indexed model]] with [[Untied attention matrix|untied matrices]], as a function of the normalized traces $\bar m$ of the trained matrices and of their second moments $q$. On a neighbourhood that contains the path of training over the fixed interval of rescaled time considered, $\Phi$ is strongly convex in $\bar m$. For every $q$ there, $\Phi$ has a critical point $\bar m^\star(q)$ in the neighbourhood, and the path $(\bar m^\star(q(\tau)),q(\tau))$ stays in a compact part of it.

```quote
Assumption 5 ensures that, for each nearby covariance state, the fast dynamics has a locally unique attracting critical point $m^{\star}(q)$. This property allows the fast mean variables to be eliminated on the slow timescale.
```

> [!notation]
> - $\Phi$ — the limit of the population loss.
> - $\bar m$ — the vector of the normalized traces $\frac{1}{\sqrt d}\operatorname{tr}A_k$ of the attention matrices. Here it is not a width.
> - $A_k$ — the $k$-th attention matrix.
> - $q$ — the second moments of the attention matrices.
> - $\tau$ — rescaled training time.

## Remarks

- This is a condition on the run itself: it is not implied by conditions on the data, the model and the initialization. The source assumes it and does not verify it for a trained model.
