---
type: assumption
summary: Every weight matrix of a tensor program has independent Gaussian entries whose variance is a common scale divided by the dimension of its input side.
axis: initialization
source: "[[yang2019tensor]]"
locator: "Assumption F.3"
review: draft
---

Each weight matrix $W$ of a tensor program, of size $m' \times m$, has independent Gaussian entries with mean zero and variance $\sigma_W^2/m$, where $m$ is the dimension of its input side and $\sigma_W^2 > 0$ is a variance scale attached to that matrix.

```quote
Suppose for each A-var $W:\mathsf{A}(m^{\prime},m)$, we sample $W_{\alpha\beta}\sim\mathcal{N}(\sigma_{W}^{2}/m)$ for some $\sigma_{W}^{2}>0$.
```

> [!notation]
> - $\omega$ — the untrained factor of a weight matrix: $W = \omega/\sqrt{m}$.

## Remarks

- The source writes the normal distribution as `\mathcal{N}(\sigma_W^2/m)`, with the mean omitted; this note writes the mean zero explicitly.
- The scaling is what keeps a matrix-vector product of a vector with entries of order one of order one as the dimension grows.
- In a network in the [[NTK parameterization]] this is the distribution of the untrained factors $\omega = \sqrt{m}\, W$: their entries are standard normal.
