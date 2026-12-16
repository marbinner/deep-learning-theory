---
type: assumption
summary: The feature covariance matrix has rank at most the bottleneck width, so the features lie in an m-dimensional principal subspace.
axis: [data, architecture]
source: "[[prieto2026from]]"
locator: "Section 3.1"
review: draft
---

For a feature vector $x \in \mathbb{R}^d$ with covariance matrix $\Sigma = \mathbb{E}[x x^\top]$ (after centering if the mean is nonzero), the rank of $\Sigma$ is at most the bottleneck width $m$ of the autoencoder. Equivalently, the features lie in an $m$-dimensional linear subspace, so a rank-$m$ linear reconstruction has zero residual variance.

```quote
When $\mathrm{rank}(\mathbf{\Sigma})\leq m$, the data lies in the principal subspace, so $\varepsilon=0$ and $\mathcal{I}_{i}=(1-P_{ii})f_{i}$.
```

> [!notation]
> - $\varepsilon$ — the reconstruction residual vector of the linear autoencoder in the source's notation; when the covariance has rank at most $m$, it is zero.
> - $\mathbf{f}$ — the source's feature vector, written $x$ in this note.
> - $\mathbf{\Sigma}$ — the source's covariance matrix, written $\Sigma$ in this note.

## Remarks

The source's $\mathbf{f}$ is the feature vector $x$ here, and its $\mathbf{\Sigma}$ is the covariance $\Sigma$. This condition is on the data covariance together with the bottleneck: it says the covariance has no variance outside the leading $m$ directions. The source contrasts it with the approximately low-rank case of real data (Section 3.1), where the residual outside the top $m$ subspace is nonzero.
