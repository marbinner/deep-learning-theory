---
type: assumption
summary: Each training example is the one-hop ego-graph extracted at a node of a fixed graph; examples are sampled i.i.d. and there are at most as many as there are nodes.
axis: data
source: "[[verma2019stability]]"
locator: "Section 3.1 and Section 3.3, Graph Node Sampling Process"
review: draft
---

For a single-layer [[Single-layer graph convolutional network|graph convolutional network]], a training example is the one-hop ego-graph extracted at a node $v$ of a fixed graph $G$: the node together with its neighbors in the graph filter. The nodes are sampled independently and identically from the graph to form the training set, first choosing a node $v$ and then extracting its neighbors from $G$. The number $n$ of training samples therefore depends on the number $N$ of nodes of the fixed graph as $n\le N$.

```quote
Let $m$ is the number of training samples depending on $N$ as $m\leq N$.

[...]

Graph Node Sampling Process: At first it may not be clear on how to describe the sampling procedure of nodes from a graph $G$ in the context of GCNNs for performing semi-supervised learning. For our purpose, we consider ego-graphs formed by the $1-$hops neighbors at each node as a single data point. This ego-graph is necessary and sufficient to compute the single layer GCNN output as shown in Equation (2). We assume node data points are sampled in an i.i.d. fashion by first choosing a node $\mathbf{x}$ and then extracting its neighbors from $G$ to form an ego-graph.
```

> [!notation]
> - $G$ — the input graph.
> - $N$ — the number of nodes of the fixed graph $G$; the source writes it $N$.

## Remarks

The source writes the number of training samples as `$m$`; this note writes it as the wiki's $n$, and the source reserves $N$ for the number of nodes of $G$. The source's node variable is written `$\mathbf{x}$`; this note names the node $v$ to keep $x$ for feature vectors. An ego-graph is a training example only for the single-layer architecture: a deeper network would need a larger computation graph around the node.
