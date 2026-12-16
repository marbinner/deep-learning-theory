---
type: assumption
summary: The network is a one-layer GNN with sum aggregation and max readout whose output is an MLP applied to the readout.
axis: architecture
source: "[[ko2021learning]]"
locator: "Appendix A.2, proof of Theorem 2"
review: draft
---

The network is a one-layer graph neural network with sum aggregation and max readout of the form

$$r_G=\operatorname{MLP}\left(\max\sum_{v\in V}h_v\right),$$

where $\operatorname{MLP}$ is a multilayer perceptron readout and $h_v$ is the hidden vector of node $v$.

> [!notation]
> - $G$ — the input graph, with node set $V$.
> - $V$ — the set of nodes of $G$.
> - $v$ — a node of $G$.
> - $h_v$ — the hidden vector of node $v$.
> - $r_G$ — the output of the network on graph $G$.
> - $\operatorname{MLP}$ — the multilayer perceptron readout.

```quote
so in order for one-layer GNNs with sum-aggregation and max-readout of the form

$$\mathrm{MLP}\left(\max\sum_{v\in V}h_{v}\right),\quad h_{v}\text{ is the hidden vector for the node }v,$$

to match the target function, $\mathrm{MLP}$ must learn some non-linear transform between $\max$ and the inverse function.
```

## Remarks

- The condition is the architecture of Theorem 2, the negative counterpart of [[A one-layer graph neural network with generalized norm-based pooling]] on the harmonic task.
- The formula above is the form the source gives the network in the proof of Theorem 2; the source does not give the hidden dimension or number of layers of the readout MLP, and the proof only uses that it is an MLP in the NTK regime.
