---
type: definition
kind: object
summary: "Input features that are random draws rather than the features a dataset carries: standard normal on Cora, one-dimensional uniform on the grid."
axis: data
source: "[[rusch2023survey]]"
locator: "Section 3.1"
review: draft
---

The input feature matrix $\mathbf{F}^{(0)} \in \mathbb{R}^{J \times C}$ of a graph is filled with random draws, one for every node and every feature dimension, in place of the features the dataset carries. [[rusch2023survey]] uses this condition to study the propagation of features through a graph neural network without the structure that the original node attributes would add. The survey reports the replacement for Cora alone, whose input features become independent standard normal draws; on the $10 \times 10$ grid the features are the one-dimensional uniform random draws of the earlier experiment that it extends; and for the Texas and Cornell5 graphs it does not say what features are propagated.

```quote
Since we are interested only in the dynamics of the Dirichlet energy and MAD associated with the propagation of node features through different GNN architectures, we omit the original input node features of the real-world graph dataset Cora and exchange them for standard normal random variables, i.e., ${\bf X}_{jk}\sim\mathcal{N}(0,1)$ for all nodes $j$ and every feature $k$.
```

> [!notation]
> - $\mathbf{F}^{(0)}$ — the feature matrix, one row per node.
> - $J$ — the number of nodes of the graph.
> - $C$ — the number of feature dimensions of a node.

## Remarks

The source writes the entry in row $j$ and column $k$ as `$\mathbf{X}_{jk}$` and draws it from $\mathcal{N}(0,1)$; this wiki writes the matrix as $\mathbf{F}^{(0)}$ to mark it as the input of the propagation. The condition is on the data only: it replaces the dataset's own features for every node, and the graph, its edges and its degrees stay as the dataset has them. It is the setup of the measurement and not a model of any real dataset's features.