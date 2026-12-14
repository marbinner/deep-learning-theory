---
type: assumption
summary: The features have mean zero, unit variance and are uncorrelated, with no further restriction on their distribution, and a common finite fourth moment.
axis: data
source: "[[scherlis2022polysemanticity]]"
locator: "Section 3.2"
review: draft
---

The features $x_1, \dots, x_N$ have $\mathbb{E}[x_i] = 0$ and $\operatorname{Cov}(x_i, x_j) = \delta_{ij}$, with no further restriction on their distribution, and a common fourth moment $\kappa = \mathbb{E}[x_i^4]$.

> [!notation]
> - $\kappa$ — the kurtosis of a feature, $\mathbb{E}[x_i^4]$, which is the same for every feature.
> - $N$ — the number of features.
> - $\delta_{ij}$ — the symbol $1$ when $i = j$ and $0$ otherwise, so that the condition reads $\operatorname{Cov}(x_i, x_j) = \delta_{ij}$: a feature has variance one and two distinct features are uncorrelated.

```quote
We now assume that $\mathbb{E}[x_{i}]=0$ and $\text{Cov}[x_{i},x_{j}]=\delta_{ij}$, but do not impose any additional restrictions on the distribution of $\{x_{i}\}$.
```

## Remarks

The source imposes no further restriction on the distribution of the features than mean zero and the identity covariance, in Section 3.2, where the expected loss is written out; Appendix A of the source states the condition on the features as IID with mean zero and variance one, and its derivation keeps only the partitions of four terms that independence leaves nonzero. The fourth moment is what enters the expected loss and the capacity allocation.

The source says that sparsity raises the fourth moment, and that the marginal loss curves of the model are convex, flat or concave according as the inputs are dense or sparse; it reports its phase diagrams over sparsity from mild to extreme and names no value of $\kappa$ for the runs of Figures 4 and 7.
