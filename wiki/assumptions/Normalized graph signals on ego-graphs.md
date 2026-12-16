---
type: assumption
summary: The node features on each training one-hop ego-graph form a normalized graph signal of Euclidean norm one.
axis: data
source: "[[verma2019stability]]"
locator: "Section 3.4, Eq. (9) and Section 4"
review: draft
---

On each one-hop [[One-hop ego-graphs as training examples|training ego-graph]] rooted at a node $v$, the graph signal $h_v$, the vector of node features over the ego-graph, is normalized:

$$\lVert h_v\rVert_2=1.$$

```quote
Then the following holds (assuming the graph signals are normalized, i.e., $\|\mathbf{h}_{\mathbf{x}}\|_{2}=1$), [...] we assume that the graph signals are normalized in order to bound $\mathbf{g}_{\lambda}$ . This can easily be accomplished by normalizing features during data pre-processing phase for a single layer GCNN.
```

> [!notation]
> - $h_v$ — the graph signal, the vector of node features on the one-hop ego-graph at node $v$; the source writes it `$\mathbf{h}_{\mathbf{x}}$`.

## Remarks

The source states this normalization when it bounds the graph-convolution term of the stability proof, and notes that it is the assumption behind Eq. (9). It adds that the normalization is easy to arrange by preprocessing the features of a single-layer GCNN, whereas intermediate features of a deeper network need not remain normalized, which is why the source emphasizes batch normalization for multilayer models.
