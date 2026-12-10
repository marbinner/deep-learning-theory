---
type: definition
kind: quantity
summary: "The average squared distance between the feature vectors of every pair of adjacent nodes, a measure of how far the node features are from being constant over the graph."
source: "[[rusch2023survey]]"
locator: "Section 3, Eqs. (2) and (3)"
review: draft
---

The **Dirichlet energy** of a feature matrix $\mathbf{F} \in \mathbb{R}^{J \times C}$ on a graph is the average squared Euclidean distance between the feature vectors of adjacent nodes,

$$\mathcal{E}(\mathbf{F}) = \frac{1}{J}\sum_{a \in V}\ \sum_{a' \in \operatorname{Nb}(a)} \lVert \mathbf{f}_a - \mathbf{f}_{a'} \rVert^2,$$

where $\mathbf{f}_a \in \mathbb{R}^C$ is the feature vector of node $a$ and $\operatorname{Nb}(a)$ is the set of its neighbours. It is zero exactly when every edge joins two nodes with the same feature vector, and it grows with the differences across the edges of the graph. Its square root is what [[rusch2023survey]] calls a node-similarity measure and uses to define over-smoothing.

```quote
Existing approaches to measure over-smoothing in deep GNNs have mainly been based on concept of Dirichlet energy on graphs, $$\mathcal{E}({\bf X}^{n})=\frac{1}{v}\sum_{i\in\mathcal{V}}\sum_{j\in\mathcal{N}_{i}}\|{\bf X}^{n}_{i}-{\bf X}^{n}_{j}\|^{2}_{2},$$ [...] It is straightforward to check that the measure, $$\mu({\bf X}^{n})=\sqrt{\mathcal{E}({\bf X}^{n})},$$ satisfies the conditions 1 and 2 in the definition 2 and thus, constitutes a bona fide node-similarity measure.
```

> [!notation]
> - $\mathcal{E}(\mathbf{F})$ — the Dirichlet energy of the feature matrix $\mathbf{F}$.
> - $J$ — the number of nodes of the graph.
> - $C$ — the number of feature dimensions of a node.
> - $V$ — the set of nodes of the graph.
> - $a$ — a node of the graph.
> - $\operatorname{Nb}(a)$ — the set of nodes adjacent to $a$.
> - $\mathbf{f}_a$ — the feature vector of node $a$, a row of $\mathbf{F}$.
> - $\mathbf{F}$ — the feature matrix, one row per node.

## Remarks

The source writes the number of nodes as `v`, the neighbourhood of a node as `$\mathcal{N}_i$` and the feature vector of node $i$ as `$\mathbf{X}_i$`; this wiki writes them $J$, $\operatorname{Nb}(a)$ and $\mathbf{f}_a$, so that the letter `v` stays the source's and $\mathbf{F}$ is a matrix. It notes that the normalization by the number of nodes is a choice, and that the terms inside the norm can equivalently be divided by the square root of one plus the node's degree. The energy is a quantity of the features and not of the graph alone: a graph does not have one Dirichlet energy, only a feature matrix on it does.
