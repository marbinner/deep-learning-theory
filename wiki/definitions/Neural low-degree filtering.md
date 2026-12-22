---
type: definition
kind: procedure
axis: algorithm
aliases: [Neural LoFi]
summary: A layer-by-layer spectral procedure. Each layer keeps the eigenvectors of the label-weighted covariance of its input that have the largest eigenvalues in absolute value, and passes the projections through a random non-linear map.
source: "[[dandi2026deep]]"
locator: "Section 2.1, Eq. (3), and Section 2.2, Algorithm 1"
review: draft
---

Let $S = \{(x_i, y_i)\}_{i=1}^n$ be a training set with real labels whose mean is zero. **Neural low-degree filtering** builds a representation layer by layer, without gradient descent. Start from $z^{(0)}(x) = x$. For $l = 1, \dots, L$, compute the label-weighted mean and the label-weighted covariance of the current representation,

$$\hat g^{(l)} = \frac{1}{n} \sum_{i=1}^{n} y_i\, z^{(l-1)}(x_i), \qquad \hat M^{(l)} = \frac{1}{n} \sum_{i=1}^{n} y_i\, z^{(l-1)}(x_i)\, z^{(l-1)}(x_i)^\top .$$

Keep the direction of $\hat g^{(l)}$ and a chosen number $k_l$ of eigenvectors of $\hat M^{(l)}$ whose eigenvalues are largest in absolute value, as the columns of a matrix $V^{(l)}$. Project on them, and pass the projections to the $m_l$ units of the layer through a random matrix $\Xi^{(l)}$ and the activation:

$$z^{(l)}(x) = \frac{1}{\sqrt{m_l}}\, \varphi\bigl( \Xi^{(l)} V^{(l)\top} z^{(l-1)}(x) \bigr).$$

A linear or logistic readout is fitted on the last representation.

> [!notation]
> - $z^{(l)}(x)$ — the output of layer $l$ on the input $x$, with $z^{(0)}(x) = x$.
> - $\hat g^{(l)}$ — the label-weighted mean of the input of layer $l$ over the training set.
> - $\hat M^{(l)}$ — the label-weighted covariance of the input of layer $l$ over the training set, not centred.
> - $V^{(l)}$ — the matrix whose columns are the directions that layer $l$ keeps.
> - $\Xi^{(l)}$ — a random matrix that is drawn once and not trained.

```quote
The simplest choice of such weights is top- $k$ selection by $|\lambda_{r}^{(\ell)}|$ : $w(\lambda_{r}^{(\ell)})=1$ for $r\leq k$ after magnitude ordering, and $0$ otherwise, which we use in Algorithm 1.
```

## Remarks

- An eigenvector with a large eigenvalue is a direction whose squared projection correlates with the label. The name refers to this: only the first two degrees of the current representation are used, the mean and the covariance.
- The source puts the procedure forward as a surrogate for the early part of the training of a deep network, and calls this a hypothesis (Section 2.1). What it proves about gradient descent is [[Early layerwise gradient descent moves a weight along the label-weighted mean and covariance of its layer's input]]. What it observes is [[Layerwise gradient descent on CIFAR-10 grows the features of neural low-degree filtering one layer at a time]].
- The source writes the label-weighted mean `û_ℓ`, the covariance `Ĉ^(ℓ)`, the width `p_ℓ` and the activation `σ`.
