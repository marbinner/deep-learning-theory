---
type: assumption
summary: The graph-level experiment trains on graphs of 20 to 30 nodes and tests on graphs of 50 to 100 nodes.
axis: regime
source: "[[ko2021learning]]"
locator: "Section 4.2 and Appendix B.1"
review: draft
---

The graph-level experiment trains and validates on Erdős–Rényi graphs with at least $20$ and at most $30$ nodes and tests on graphs with at least $50$ and at most $100$ nodes. The additional test graphs of five structured families — ladder graphs, $4$-regular random graphs, random trees, expanders and Barabási–Albert graphs — also have at least $50$ and at most $100$ nodes.

```quote
We trained and validated our model using such graphs with at least 20 and at most 30 nodes, and we tested on such graphs with at least 50 and at most 100 nodes, following the procedure in Xu et al. (2021).
[...]
They all have at least $50$ and at most $100$ nodes.
```

## Remarks

- The condition is about the graph sizes at which the extrapolation is measured, not about an asymptotic limit: the theorem of the source is in the NTK regime with width tending to infinity, whereas this experiment trains a finite one-layer GIN.
- The condition is paired with the data condition [[The graph-level experiment uses Erdos-Renyi graphs with scalar node feature one]] and the architecture condition [[The graph-level experiment trains a one-layer GIN with generalized norm-based pooling]].
