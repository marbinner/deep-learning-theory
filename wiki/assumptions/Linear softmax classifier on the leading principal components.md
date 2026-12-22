---
type: assumption
summary: "The classifier sees only the projection of the input onto the leading eigenvectors of the second moment matrix, estimated from a separate unlabelled sample, and the noise is isotropic on average over the classes."
axis: [architecture, data]
source: "[[tsiolis2026sgd]]"
locator: "Section 3 and Theorem 3.1"
uses: ["[[Linear softmax classifier without bias]]"]
models: ["[[Generalized linear model]]"]
review: draft
---

The model is a [[Linear softmax classifier without bias]] whose input is $\hat S x \in \mathbb{R}^m$ in place of $x$. The rows of $\hat S$ are the $m$ leading eigenvectors of the second moment matrix $\frac{1}{N}\sum_{i=1}^N x_i x_i^\top$ of $N$ inputs that are not used for training, with $m$ at most half the number of classes. $N$ is above a threshold that depends on $m$, the dimension, the noise and the confidence that is asked for. The covariance of the noise within the classes, averaged with the class frequencies, is a multiple of the identity.

```quote
For this to hold, we introduce an additional assumption to (1.1): the average intra-class covariance matrix is a multiple of the identity, [...] In practice, this sketching procedure can be approximated in a data-driven way via PCA on the empirical second moment matrix
```

> [!notation]
> - $\hat S$ — the $m \times d$ matrix of the projection.
> - $N$ — the number of unlabelled inputs from which the projection is computed.

## Remarks

- With the condition on the noise, the leading eigenvectors of the second moment matrix are the means of the most frequent classes.
- The threshold for $N$ that the source proves grows at least as $d\, m^{4\alpha + 2}$, where $\alpha$ is the exponent of the class frequencies, and it rises further when the noise is very small. The source says that it did not try to improve it.

> [!notation]
> - $\alpha$ — the exponent with which the class frequencies fall.
