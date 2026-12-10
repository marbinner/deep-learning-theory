---
type: definition
kind: property
summary: "The property of a sequence of layer features that a node-similarity measure of them falls exponentially with the number of layers, which unifies the earlier measures of oversmoothing."
source: "[[rusch2023survey]]"
locator: "Definition 2 and Section 2"
review: draft
---

**Over-smoothing with respect to a node-similarity measure** is the property of the successive feature matrices $\mathbf{H}^{(0)}, \dots, \mathbf{H}^{(L)}$ of an $L$-layer network on a connected graph that the measure falls exponentially with the number of layers: there are constants $C_1, C_2 > 0$ with $\mu(\mathbf{H}^{(l)}) \le C_1 \mathrm{e}^{-C_2 l}$ for every layer $l$. A **node-similarity measure** is a function $\mu$ from a feature matrix to the non-negative reals such that $\mu$ is zero exactly when every node carries the same feature vector, and the measure of a sum of two feature matrices is at most the sum of their measures. On a disconnected graph the definition is applied to each connected component and the measures are added.

```quote
This effect is known as over-smoothing, which we axiomatically define as the exponential convergence of suitable similarity measures on the node features. Our definition unifies previous approaches and gives rise to new quantitative measures of over-smoothing.
```

> [!notation]
> - $\mu$ — a node-similarity measure of the feature matrix.
> - $\mathbf{H}^{(l)}$ — the feature matrix at layer $l$.
> - $C_1$, $C_2$ — the constant and the rate of the exponential bound.

## Remarks

The definition is a property of a sequence of features and of a chosen measure, not of an architecture: a network over-smooths under this definition when the measure of its layer features decays exponentially, and a measure that only decays algebraically does not suffice. The source's third condition, the exponential bound, is the one that distinguishes over-smoothing from a slow loss of diversity; its Remark 2.1 says that the condition provides a more stringent, quantitative measure of the convergence, and its Section 3.1 says that algebraic convergence is not sufficient. This page's definition is the general property; [[Oversmoothing (definition)]] records the two readings of the term and the measures that the earlier work proposed, and [[Dirichlet energy of the node features]] is the measure that the source favours.