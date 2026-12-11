---
type: definition
kind: object
summary: A transformer feed-forward layer is read as a key-value memory when each of its units is a key vector, its activation is the coefficient of that key, and its value vector is added to the output in proportion to it.
source: "[[geva2021transformer]]"
locator: "Section 2"
review: draft
---

A **transformer feed-forward layer as a key-value memory** is the reading of a position-wise feed-forward layer with $m$ units as a store of $m$ pairs $(\kappa_i, \nu_i)$. The layer computes $\sum_{i=1}^{m} \varphi(x^\top \kappa_i) \, \nu_i$ for an input $x$, where $\kappa_i$ is the key of unit $i$, $\nu_i$ is its value, and $\varphi$ is the activation; the activation of unit $i$ is the coefficient with which its value enters the output. The view differs from a neural memory only in that the transformer uses an unnormalized activation instead of a softmax over the keys.

```quote
Comparing equations 1 and 2 shows that feed-forward layers are almost identical to key-value neural memories;
the only difference is that neural memory uses softmax as the non-linearity $f(\cdot)$, while the canonical transformer does not use a normalizing function in the feed-forward layer.
The hidden dimension $d_{m}$ is essentially the number of memories in the layer, and the activation $\mathbf{m}=f(\mathbf{x}\cdot K^{\top})$, commonly referred to as the hidden layer, is a vector containing an unnormalized non-negative coefficient for each memory.
```

> [!notation]
> - $\kappa_i$ — the key vector of unit $i$ of a feed-forward layer.
> - $\nu_i$ — the value vector of unit $i$ of a feed-forward layer.

## Remarks

The source writes the keys as rows of a matrix `K` and the values as rows of `V`, and the activation as `f`. This wiki uses $K$ for a kernel, so the key of unit $i$ is written $\kappa_i$ here; the value is $\nu_i$ and the activation is $\varphi$.
