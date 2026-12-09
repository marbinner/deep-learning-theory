---
type: definition
kind: property
summary: A linear representation of more features than dimensions, so that the feature directions cannot all be orthogonal.
source: "[[elhage2022superposition]]"
locator: "Summary: A Hierarchy of Feature Properties"
review: draft
---

A **linear representation** of $N$ features in $m$ dimensions assigns to each feature $i$ a direction $E_{\cdot,i}$ in $\mathbb{R}^m$, the $i$-th column of an embedding matrix $E \in \mathbb{R}^{m \times N}$, and represents the feature vector $x \in \mathbb{R}^N$ by $Ex$. The representation is in **superposition** when $E^\top E$ is not invertible. In the usual case there are more features than dimensions, $N > m$, so at most $m$ of the feature directions can be mutually orthogonal.

> [!notation]
> - $E$ — the feature embedding matrix; its column $E_{\cdot,i}$ is the direction of feature $i$.
> - $N$ — the number of features.

## Remarks

The definition follows the paper's summary of a linear representation: features are directions, and the representation is in superposition when the map from features to directions is not invertible. The paper also uses the shorter phrase that superposition means there are more features than dimensions, which is the case it studies. The source writes `W` for the embedding matrix; this page writes $E$ because $W$ is a layer's weight matrix in this wiki's notation.
