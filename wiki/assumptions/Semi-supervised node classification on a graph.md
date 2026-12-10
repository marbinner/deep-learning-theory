---
type: assumption
summary: "The task is semi-supervised node classification on a single graph: a feature vector at every node, a subset of nodes labeled, and the labels of the rest to predict."
axis: [data, target]
source: "[[zhao2020pairnorm]]"
locator: "Section 2"
review: draft
---

The setting is semi-supervised node classification on a graph: every node carries a feature vector, a subset of the nodes is labeled with one of a finite set of classes, and a hypothesis predicts the class of each unlabeled node from its feature vector and the structure of the graph around it. The graph is given by its adjacency matrix and its degree matrix, with a self-loop added at every node.

```quote
In this work, we consider the semi-supervised node classification (SSNC) problem on a graph. In the general setting, a graph [...] is given in which each node $i$ is associated with a feature vector $\mathbf{x}_{i}$ where $\mathbf{X}$ denotes the feature matrix, and a subset [...] of the nodes are labeled, i.e. $y_{i}\in\{1,\ldots,c\}$ for each [...] where $c$ is the number of classes. Let $\mathbf{A}$ be the adjacency matrix and $\mathbf{D}$ be the degree matrix of [...] with added self-loops on all nodes, respectively.
```

> [!notation]
> - $\mathbf{A}$ — the adjacency matrix of the input graph.
> - $\mathbf{D}$ — the degree matrix of the input graph.
> - $\tilde{\mathbf{A}}$, $\tilde{\mathbf{D}}$ — the adjacency and degree matrices with a self-loop added at every node.
> - $\mathbf{X}$ — the feature matrix of the input graph, one column per node.
> - $\mathbf{x}$ — the feature vector of one node, a column of $\mathbf{X}$.

## Remarks

The source writes the feature matrix as $\mathbf{X} = [\mathbf{x}_1, \ldots, \mathbf{x}_n]^\top$ and the normalized adjacency as $\tilde{\mathbf{A}}_{\text{sym}}$ and $\tilde{\mathbf{A}}_{\text{rw}}$; this wiki keeps those letters for the graph, because $n$, $d$ and $\mathbf{X}$ of the notation registry belong to training problems and not to a single graph. The condition restricts the data (a graph with a feature vector at each node) and the target (the class of each node, predicted from its features and its neighbors), which is why it names both axes.