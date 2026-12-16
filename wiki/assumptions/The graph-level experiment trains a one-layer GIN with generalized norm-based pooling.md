---
type: assumption
summary: The graph-level experiment trains a one-layer graph isomorphism network of hidden dimension 32 with a two-layer MLP readout and generalized norm-based pooling.
axis: architecture
source: "[[ko2021learning]]"
locator: "Section 4.1 and Section 4.2"
review: draft
---

For the graph-level tasks the source uses one Graph Isomorphism Network (GIN) layer with a hidden dimension of $32$ and two fully connected layers as the MLP readout, feeding only the outputs of the GIN layer into the readout function. The model with [[Generalized norm-based pooling]] uses GNP as the pooling function; the comparison models use the basic pooling functions sum, max, mean and min, or the further pooling methods SortPooling, Set2Set and SAGPool.

```quote
For graph-level tasks,
we used one GIN (Xu et al., 2019) layer with a hidden dimension of $32$ and two FC layers as MLP, and we fed only the outputs of the GIN layer into the readout function.
```

## Remarks

- The source states this architecture once for all graph-level tasks; the graph-level tasks themselves are maxdegree, harmonic and invnode (Section 4.2).
- The architecture is finite-width and trained by standard optimizers, unlike the one-layer GNN in the NTK regime of [[A one-layer graph neural network with generalized norm-based pooling]].
