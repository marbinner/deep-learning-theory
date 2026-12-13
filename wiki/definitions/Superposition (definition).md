---
type: definition
kind: property
summary: A linear representation of more features than dimensions, so that the feature directions cannot all be orthogonal.
source: "[[elhage2022superposition]]"
locator: "Summary: A Hierarchy of Feature Properties"
review: draft
---

A **linear representation** of $N$ features in $m$ dimensions assigns to each feature $i$ a direction $E_{\cdot,i}$ in $\mathbb{R}^m$, the $i$-th column of an embedding matrix $E \in \mathbb{R}^{m \times N}$, and represents the feature vector $x \in \mathbb{R}^N$ by $Ex$. The paper states its test on the feature directions: the representation is in **superposition** when the Gram matrix of those directions, the matrix of the inner products $E_{\cdot,i} \cdot E_{\cdot,j}$, is not invertible. In the case the paper studies there are more features than dimensions, $N > m$, so that at most $m$ of the feature directions can be mutually orthogonal and superposition simply means this excess.

```quote
Although we've described superposition with respect to neurons, it can also occur in representations with an unprivileged basis, such as a word embedding. Superposition simply means that there are more features than dimensions.
```

> [!notation]
> - $E$ — the feature embedding matrix; its column $E_{\cdot,i}$ is the direction of feature $i$.
> - $N$ — the number of features.

## Remarks

The definition follows the paper's summary of a linear representation: features are directions, and the paper's test is that the Gram matrix of those directions is not invertible. The hierarchy states this for a representation in which features are directions, before the toy model fixes the shape of the embedding; the test is non-trivial exactly when there are at least as many directions as the space has dimensions. The paper also uses the shorter phrase that superposition means there are more features than dimensions, which is the case it studies, and there the embedding $E$ is $m \times N$ with $N > m$. The source writes `W` for the embedding matrix; this page writes $E$ because $W$ is a layer's weight matrix in this wiki's notation.
