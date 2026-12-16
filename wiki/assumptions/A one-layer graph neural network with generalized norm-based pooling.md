---
type: assumption
summary: The network is a one-layer GNN that sums neighbor features and applies generalized norm-based pooling over the nodes before a linear output.
axis: architecture
source: "[[ko2021learning]]"
locator: "Appendix A, Eq. (5)"
review: draft
---

The network is a one-layer graph neural network with the form

$$h_G=W^{(2)}\operatorname{GNP}\left(\left\{\sum_{v\in N_G(u)}W^{(1)}z_v\right\}_{u\in V}\right),$$

where $W^{(1)}$ and $W^{(2)}$ are its weight matrices, $z_v$ is the scalar input feature of node $v$, $N_G(u)$ is the neighbor set of node $u$, and $\operatorname{GNP}$ is [[Generalized norm-based pooling]] applied over the nodes of the graph. The network sums the linearly transformed features of each node's neighbors and applies the pooling function to the resulting node representations before the final linear map.

> [!notation]
> - $G$ — the input graph, with node set $V$ and neighbor sets $N_G(u)$.
> - $V$ — the set of nodes of $G$.
> - $u$, $v$ — nodes of $G$.
> - $N_G(u)$ — the set of nodes adjacent to $u$ in $G$; the source writes `N(u)`.
> - $z_v$ — the scalar input feature of node $v$.
> - $h_G$ — the output of the network on graph $G$ with parameters $\theta$; the source writes `f(\theta,G)`.
> - $\operatorname{GNP}$ — generalized norm-based pooling.

```quote
Specifically, we show that a one-layer GNN with the GNP pooling function can extrapolate on the harmonic task. Let $f(\bm{\theta},G)$ be a one-layer GNN defined as follows:

$\displaystyle f(\bm{\theta},G)=W^{(2)}\text{ }\textsc{GNP}\left(\left\{\sum_{v\in N(u)}W^{(1)}\bm{x_{v}}\right\}_{u\in V}\right),$

(5)

where $\bm{\theta}$ is the parameters of the GNN, $G=(V,E)$ is the input graph, $x_{v}$ is the initial feature of node $v\in V$, and $N(u)\subseteq V$ is the set of the neighbors of node $u\in V$.
```

## Remarks

- The condition fixes the architecture of Theorem 1 and Theorem 2's positive counterpart; the node feature value, the target, the initialization, the loss and the width limit are separate conditions.
- The source writes the output as `f(\theta,G)`; this wiki writes $h_G$ for the output on graph $G$. The source's neighbor set `N(u)` is written $N_G(u)$ here.
- The theorem is proved for this one-layer form with sum neighbor aggregation and GNP readout; the experiments also use GNP as an aggregation function in a GIN layer (Section 4.1 and Section 4.2).
