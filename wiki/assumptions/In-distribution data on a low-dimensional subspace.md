---
type: assumption
summary: The in-distribution data lie with a density on a subspace of dimension between the number of features and the input dimension minus it.
axis: [data, regime]
source: "[[kumar2022fine]]"
locator: "Assumption 3.4"
review: draft
---

The in-distribution inputs lie on a $\rho$-dimensional subspace $\mathcal{S}$ of $\mathbb{R}^d$ with $\kappa < \rho < d - \kappa$, their distribution on $\mathcal{S}$ has a density, and there are at least $\rho$ training examples.

```quote
We assume that the ID data lies on an $m$-dimensional subspace $S$ where $k<m<d-k$, and we have $n\geq m$ training examples. Formally, let $P_{z}$ be a distribution on $\mathbb{R}^{m}$ which has density, and let the columns of $F\in\mathbb{R}^{d\times m}$ form an orthonormal basis for $S$. Then $P_{\mathsf{id}}$ has the distribution of $Fz$ where $z\sim P_{z}$.
```

> [!notation]
> - $\rho$ — the dimension of the row space of the training inputs.
> - $\mathcal{S}$ — the row space of the training inputs.
> - $\kappa$ — the number of pretrained features.

## Remarks

- The source writes the dimension as `m`, the subspace as `S`, the number of training examples as `n` and the number of features as `k`. This note writes $\rho$ for the dimension, because the wiki uses $m$ for a width.
- The condition is the source's "ID subspace assumption", used to compare linear probing with fine-tuning out of distribution.