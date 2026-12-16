---
type: assumption
summary: "The ground-truth dictionary has unit-norm columns satisfying a restricted-isometry condition, the code is an arbitrary k-sparse random vector, and the measurements carry Gaussian noise."
axis: data
source: "[[chidambaram2023hiding]]"
locator: "Assumption 3.1"
review: draft
---

The ground-truth dictionary $A \in \mathbb{R}^{d \times N}$ has unit-norm columns and satisfies the $(2k,\delta)$-restricted isometry property for sparsity $k = o(d/\log N)$ and $\delta = o(1)$, with $\sigma_{\min}^2(A) = \Omega(N/d)$. Each measurement is generated as

$$y = A z + \varepsilon,$$

where the code $z$ is drawn from an arbitrary probability measure on $k$-sparse vectors in $\mathbb{R}^N$, and $\varepsilon \sim \mathcal{N}(0, \sigma^2 I_d)$ with $\sigma > 0$.

```quote
Let $A\in\mathbb{R}^{d\times p}$ be an arbitrary matrix with unit-norm columns satisfying $(2k,\delta)$-RIP for $k=o\left(\frac{d}{\log p}\right)$ and $\delta=o(1)$, and suppose $\sigma_{\min}^{2}(A)=\Omega(p/d)$.
We assume each measurement $y$ is generated as $y\sim Az+\epsilon$, where $z$ is a random vector drawn from an arbitrary probability measure $\mathbb{P}_{z}$ on $k$-sparse vectors in $\mathbb{R}^{p}$, and $\epsilon\sim\mathcal{N}(0,\sigma^{2}\mathrm{I}_{d})$ for some $\sigma>0$.
```

> [!notation]
> - $q$ — the number of columns of the learned dictionary.
> - $A$ — the ground-truth dictionary, of size $d \times N$.
> - $N$ — the number of ground-truth atoms; the source writes `p`.
> - $\delta$ — the restricted-isometry constant of $A$ at sparsity $2k$.
> - $z$ — the $k$-sparse code, drawn from an arbitrary distribution $\mathbb{P}_z$.
> - $\varepsilon$ — the Gaussian measurement noise, with covariance $\sigma^2 I_d$.

## Remarks

- The source verifies that the condition is non-vacuous by noting that after rescaling, rectangular matrices with i.i.d. subgaussian entries satisfy it and the restricted-isometry property for moderate $k$ (Remark 3.3 of [[chidambaram2023hiding]]).
- The learned dictionary is over-realized relative to the ground-truth dictionary: $A$ has $N$ columns and the learned dictionary can have more columns $q$.
