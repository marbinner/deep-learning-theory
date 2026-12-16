---
type: assumption
summary: "Each measurement is a dictionary times a sparse code whose nonzero entries are Gaussian on a uniformly chosen or arbitrary random support of size k, plus Gaussian noise."
axis: data
source: "[[chidambaram2023hiding]]"
locator: "Assumption 3.5"
review: draft
---

Each measurement is generated as $y = A z + \varepsilon$, where the support of the $k$-sparse code $z$ is drawn from an arbitrary probability distribution over all size-$k$ subsets of $[N]$, the nonzero entries of $z$ are independent $\mathcal{N}(0,\sigma_z^2 I_k)$ on that support, and $\varepsilon \sim \mathcal{N}(0,\sigma^2 I_d)$ with $\sigma>0$.

```quote
We assume each measurement $y$ is generated as $y\sim Az+\epsilon$, where $[z]_{\mathrm{supp}(z)}\sim\mathcal{N}(0,\sigma_{z}^{2}\mathrm{I}_{k})$ with $\mathrm{supp}(z)$ drawn from an arbitrary probability distribution over all size-$k$ subsets of $[d]$, and $\epsilon\sim\mathcal{N}(0,\sigma^{2}\mathrm{I}_{d})$ for some $\sigma>0$.
```

> [!notation]
> - $A$ — the ground-truth dictionary.
> - $z$ — the $k$-sparse code with Gaussian nonzero entries.
> - $\varepsilon$ — the Gaussian measurement noise, with covariance $\sigma^2 I_d$.
> - $N$ — the number of ground-truth atoms; the source writes `d` in the support phrase.

## Remarks

- The signal grows as $\sigma_z \to \infty$: the variance of the nonzero entries increases, so the signal norm $A z$ grows relative to the Gaussian measurement noise.
- Together with [[Incoherent masked restriction of the dictionary]], this is the data-generating model of the masked sparse coding theorem.
