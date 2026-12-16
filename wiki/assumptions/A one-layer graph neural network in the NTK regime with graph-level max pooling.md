---
type: assumption
summary: The network is a one-layer graph neural network with graph-level max readout, in the NTK regime, trained by gradient flow on the squared loss.
axis: architecture
source: "[[xu2021how]]"
locator: "Appendix B.5, Eq. (64)"
review: draft
---

The network is a [[Message-passing GNN|message-passing]] network with one message-passing layer and a graph-level max readout. It has no edge features, every node carries the input feature $z_u \in \mathbb{R}^d$, and its output on the graph $G$ is

$$h_G = W^{(2)} \max_{u \in G} \sum_{v \in N_G(u)} W^{(1)} z_v ,$$

with $W^{(1)}$ and $W^{(2)}$ the weight matrices of the two-layer MLP of the readout. The network is in the [[NTK parameterization]], infinitely wide with its width growing while the sample size stays fixed, and trained by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss]]; its output converges to the minimum-norm solution in the reproducing kernel Hilbert space of the graph neural tangent kernel (Appendix B.5).

> [!notation]
> - $G$ — the input graph, without edge features.
> - $z_u$ — the feature vector of the node $u$.
> - $N_G(u)$ — the set of nodes adjacent to $u$.
> - $h_G$ — the output of the network on the graph $G$.

```quote
Suppose $G=(V,E)$ is an input graph without edge feature, and $\bm{x}_{u}\in\mathbb{R}^{d}$ is the node feature of any node $u\in V$. Let us consider the simple one-layer GNN whose input is $G$ and output is $h_{G}$ [...] Note that our analysis can be extended to other variants of GNNs, e.g., with non-empty edge features, ReLU activation, different neighbor aggregation and graph-level pooling architectures. We analyze this GNN for simplicity of exposition.
```

## Remarks

- The condition bundles the architecture that [[One-layer max-readout GNNs learn the max degree when the training features span R to the fourth]] is proved for with the NTK regime of the source: the regime is the same one as in [[Two-layer ReLU network trained in the NTK regime]], read on the graph architecture, and the source analyzes it through the graph neural tangent kernel (Appendix B.5).
- The source proves the theorem for this architecture and says the analysis extends to edge features, ReLU activations, other neighbor aggregations and other graph-level pooling; the condition names the architecture the proof goes through, not the most general one.
- The experiments of the source train the one-layer architecture with max or sum pooling but search over hyper-parameters, including MLP widths (Appendix C.5), so they are not inside the NTK regime; the theorem is about the regime.