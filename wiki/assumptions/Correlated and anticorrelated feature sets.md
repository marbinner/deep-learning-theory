---
type: assumption
summary: Features are grouped into sets whose elements share a common zero/nonzero indicator (correlated), or into sets where at most one feature is active (anticorrelated).
axis: data
source: "[[elhage2022superposition]]"
locator: "Correlated and Anticorrelated Features: Setup"
review: draft
---

The features of the toy model are grouped into sets that are either correlated or anticorrelated. In a **correlated set** of $k$ features, all features share the same activity pattern: with probability $\pi_0$ every feature in the set is zero, and otherwise the features are independently uniform on $[0,1]$. In an **anticorrelated set** of $k$ features, the whole set is zero with probability $\pi_0$, and otherwise one feature chosen uniformly from the set is uniform on $[0,1]$ and the others are zero. In a correlated set each feature is active with probability $1-\pi_0$; in an anticorrelated set each is active with probability $(1-\pi_0)/k$. Thus the marginal activity probabilities differ, while two features in a correlated set are active together and two in an anticorrelated set are never active together.

```quote
Correlated Feature Sets. Our correlated feature sets can be thought of as "bundles" of co- occurring features. [...] Mathematically, we represent this by linking the choice of whether all the features in a correlated feature set are zero or not together. [...] We simply have the same sample determine whether they're zero.
Anticorrelated Feature Sets. One could also imagine anticorrelated features which are extremely unlikely to occur together. To simulate these, we'll have anticorrelated feature sets where only one feature in the set can be active at a time. To simulate this, we'll have the feature set be entirely zero with probability [...]
```

> [!notation]
> - $\pi_0$ — the sparsity probability that a feature is zero.

## Remarks

- The source writes the sparsity probability as `S` and the active values uniformly on $[0,1]$, as in [[Sparse independent features]]; this note writes the sparsity probability as $\pi_0$. The marginal activity probability is $1-\pi_0$ in a correlated set and $(1-\pi_0)/k$ in an anticorrelated set of $k$ features.
- The source uses these constructions to study how correlation changes feature geometry in a ReLU output model.
