---
type: result
summary: At every global minimum of the reconstruction loss, the product of the two layers of a linear autoencoder is the orthogonal projection of the data onto the span of its top m principal directions.
rigor: proved
kind: theorem
provenance: published
source: "[[kunin2019landscapes]]"
locator: "Section 1, invoking Eckart & Young (1936)"
assumes: ["[[Linear autoencoder (definition)]]", "[[Mean-centered data with distinct nonzero singular values]]"]
independent-of: [target, initialization, algorithm, regime]
uses: ["[[Singular value decomposition (definition)]]"]
review: draft
---

Consider a [[linear autoencoder (definition)|linear autoencoder]] with bottleneck $m$ on mean-centered data $X$ whose singular values are positive and distinct, $s_1 > \dots > s_r > 0$ where $r$ is the rank of $X$, with left singular vectors $u_1, \dots, u_r$ in order of the singular values, and let

$$P = \sum_{i=1}^{m} u_i u_i^\top$$

be the [[singular value decomposition (definition)|orthogonal projection]] onto the span of the top $m$ principal directions. Then the product $W^{(2)} W^{(1)}$ at every global minimum of the unregularized reconstruction loss $\mathcal{L}$ equals $P$. The loss depends on the two layers only through their product, so the minimum is attained on a smooth submanifold of pairs of layers, and the latent coordinates are determined only up to an invertible linear map of the bottleneck: for every invertible $m \times m$ matrix $G$, the pair $(G^{-1} W^{(1)}, W^{(2)} G)$ is a global minimum too.

```quote
Parameterizing $\mathcal{L}$ by the product $W=W_{2}W_{1}$, the Eckart-Young Theorem (Eckart & Young, 1936) states that the optimal $W$ orthogonally projects $X$ onto the subspace spanned by its top $k$ principal directions11 1 The principal directions of $X$ are the eigenvectors of the $m\times m$ covariance of $X$ in descending order by eigenvalue, or equivalently the left singular vectors of the mean-centered $X$ in descending order by (squared) singular values..
```

> [!notation]
> - $P$ — the orthogonal projection onto the span of the top $m$ principal directions of the data.
> - $G$ — an invertible $m \times m$ matrix acting on the bottleneck of the autoencoder.

## Proof

In the source, by the Eckart–Young theorem, cited as Eckart & Young (1936): the optimal $W$ in the parameterization by the product orthogonally projects the data onto the subspace spanned by its top principal directions. The source gives no proof of its own and states no value of the loss at the minimum. The value of the squared Frobenius loss at the projection is the sum of the squared singular values left out, a consequence of Eckart–Young that this wiki adds and the source does not state; [[martin2012extraordinary]] (Theorem 2) proves the operator-norm version of the low-rank approximation, and the Frobenius statement is its standard companion.

## Remarks

- The source states this for the unregularized loss $\mathcal{L}$ and cites Eckart & Young (1936) for the low-rank approximation; its Theorem 4.2 gives the different answers for the two penalized losses, so the objective is part of what the result is stated for, and the statement of the minimum value is this wiki's consequence of it, written with the loss as the source defines it, the sum of squared errors over the sample and not its average.
- The loss depends on the two layers only through the product, so the theorem says nothing about which factorization of $P$ a given optimizer reaches; [[kunin2019landscapes]] characterize the critical points of the three losses they study in their Theorem 4.2.
- The principal directions of $X$ here are the eigenvectors of the sample covariance $X^\top X / n$, which the source's footnote defines as "the eigenvectors of the $m\times m$ covariance of $X$ in descending order by eigenvalue, or equivalently the left singular vectors of the mean-centered $X$".
- The result is about the global minimum of the loss and not about what a run reaches; [[plaut2018principal]] state the same fact as background, attributing it to Bourlard & Kamp (1988) and Baldi & Hornik (1989).
- The source writes the data matrix with one column per example and its bottleneck as `k`; this wiki writes the data matrix with one row per example, so its principal directions are the left singular vectors of $X$ here, and its `k` is this wiki's $m$.