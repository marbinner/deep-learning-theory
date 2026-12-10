---
type: assumption
summary: The network updates each node by aggregating a permutation-invariant function of its neighbors' features with the node's own features, layer by layer.
axis: architecture
source: "[[xu2018how]]"
locator: "Eq. (2.1)"
review: draft
---

A [[Graph neural networks|graph neural network]] of this kind keeps a feature vector $h_v^{(l)}$ for every node $v$ and updates it in $L$ layers by

$$h_v^{(l)} = \operatorname{COMBINE}^{(l)}\Big(h_v^{(l-1)},\ \operatorname{AGGREGATE}^{(l)}\big(\{h_u^{(l-1)} : u \in N_G(v)\}\big)\Big),$$

where $N_G(v)$ is the set of nodes adjacent to $v$, $h_v^{(0)} = x_v$ is the input feature of $v$, and $\operatorname{AGGREGATE}^{(l)}$ is any permutation-invariant function of the multiset of neighbor features. A graph-level readout $\operatorname{READOUT}$ then maps the multiset of final node features to the embedding of the whole graph.

> [!notation]
> - $G$ — a finite undirected graph with node set and neighbor sets $N_G(v)$.
> - $v$, $u$ — a node of the input graph.
> - $h_v^{(l)}$ — the feature vector of node $v$ after $l$ layers.
> - $N_G(v)$ — the set of nodes adjacent to $v$. The source writes the neighbor set with the calligraphic `N`; this wiki reserves that symbol for the normal distribution.
> - $\operatorname{COMBINE}^{(l)}$, $\operatorname{AGGREGATE}^{(l)}$, $\operatorname{READOUT}$ — the update, aggregation and readout of layer $l$.

```quote
Modern GNNs follow a neighborhood aggregation strategy, where we iteratively update the representation of a node by aggregating representations of its neighbors. After $k$ iterations of aggregation, a node's representation captures the structural information within its $k$-hop network neighborhood. Formally, the $k$-th layer of a GNN is [...] where $h_{v}^{(k)}$ is the feature vector of node $v$ at the $k$-th iteration/layer. We initialize $h_{v}^{(0)}=X_{v}$, and $\mathcal{N}(v)$ is a set of nodes adjacent to $v$. [...] For graph classification, the READOUT function aggregates node features from the final iteration to obtain the entire graph's representation $h_{G}$: [...] READOUT can be a simple permutation invariant function such as summation or a more sophisticated graph-level pooling function.
```

## Remarks

The source writes the layer index as $k$ and the input feature of node $v$ as $X_v$; this wiki uses $l$ for the layer and $x_v$ for the input, because $n$, $d$, $p$ and $m$ of the notation registry belong to training problems. The aggregation acts on a multiset, not a set: the same feature vector can occur several times among the neighbors of $v$.

The paper states the framework as covering "any aggregation-based GNN" ([[xu2018how]]), and names attention-weighted averaging and LSTM pooling as schemes it does not cover (its Section 5.5).
