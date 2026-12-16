---
type: definition
kind: object
axis: data
summary: Each node of an $N$-node graph is one token whose input vector is the corresponding row of the adjacency matrix.
source: "[[yehudai2025depth]]"
locator: "Section 3.1"
architectures: ["[[Transformers]]"]
review: draft
---

In the **node-adjacency tokenization**, an input graph $G$ with $N$ nodes is given to a transformer by exactly $N$ tokens, one per node. If $A\in\{0,1\}^{N\times N}$ is the adjacency matrix of $G$, the $i$-th token is the row $A_{i,:}\in\{0,1\}^{N}$ of $A$, so the input dimension is $N$ and the sequence length is $N$. The source writes the number of nodes as `n`, which this wiki reserves for the number of training examples, so the statement uses $N$.

```quote
Our primary theoretical results use what
is arguably the simplest such representation: the node-adjacency tokenization scheme. In this representation, each input embedding directly encodes a node’s edges as an adjacency vector.
That is, for graph $G$ with $n$ nodes and adjacency matrix $A\in\{0,1\}^{n\times n}$, the $i$th token input $\mathbf{x}_{i}\in\mathbb{R}^{n}$ to the transformer is defined as the $i$th row of $A$.
```

> [!notation]
> - $N$ — the number of nodes of the graph, which is also the number of input tokens; the source writes it `n`.
> - $G$ — the graph whose nodes are the tokens.
> - $A$ — the adjacency matrix of $G$, of size $N \times N$; the input vector of token $i$ is its $i$-th row.

## Remarks

- The source contrasts this with edge-list tokenization, which uses one token per edge and so $\Theta(N^2)$ tokens on dense graphs, and with Laplacian-eigenvector tokenization, which gives each node a lossy spectral vector (Section 3.1).
- In the experiments of the source, each adjacency row is concatenated with a node feature vector and padded to the largest graph size when graphs have different numbers of nodes (Appendix E).
