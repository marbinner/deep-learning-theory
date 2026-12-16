---
type: definition
kind: object
axis: architecture
summary: "A message-passing network whose layer applies pointwise activation to a residual linear map of the node's own feature plus a linear map of the aggregate of its neighbors' features."
source: "[[digiovanni2023oversquashing]]"
locator: "Eq. (2)"
review: draft
---

A **message-passing network with residual and aggregation weights** is a [[Graph neural networks|graph neural network]] on a finite undirected connected graph $G$ with $N$ nodes, node set $V$ and edge set $E$, a graph shift operator $A \in \mathbb{R}^{N \times N}$ that is nonzero exactly on the edges of $G$, and a pointwise activation function $\varphi$. It has width $m$ and depth $L$, and for $l = 0, \ldots, L-1$ updates the feature vector $h_v^{(l)}$ of each node $v$ by

$$h_v^{(l+1)} = \varphi\Big(c_{\mathrm{r}} W_{\mathrm{r}}^{(l)} h_v^{(l)} + c_{\mathrm{a}} W_{\mathrm{a}}^{(l)} \sum_{u \in V} A_{vu} h_u^{(l)}\Big),$$

where $c_{\mathrm{r}}, c_{\mathrm{a}} > 0$ are the weights of the residual and aggregation terms, $W_{\mathrm{r}}^{(l)}, W_{\mathrm{a}}^{(l)} \in \mathbb{R}^{m \times m}$ are the weight matrices of layer $l$, and $h_v^{(0)}$ is the input feature of node $v$. The graph convolutional, GraphSAGE and graph isomorphism networks are instances with different graph shift operators.

> [!notation]
> - $G$ — a finite undirected connected graph with node set $V$ and edge set $E$.
> - $N$ — the number of nodes of $G$; the source writes it `n`.
> - $V$, $E$ — the node set and edge set of $G$.
> - $A$ — the graph shift operator: an $N \times N$ matrix with $A_{vu}$ nonzero exactly when $(v,u) \in E$; the source writes it in bold.
> - $c_{\mathrm{r}}$, $c_{\mathrm{a}}$ — the positive weights of the residual term and of the aggregation term.
> - $W_{\mathrm{r}}^{(l)}$, $W_{\mathrm{a}}^{(l)}$ — the weight matrices of layer $l$ applied to the node's own feature and to the aggregate of its neighbors' features. The source writes them in bold.
> - $v$, $u$ — nodes of $G$.
> - $h_v^{(l)}$ — the feature vector of node $v$ after $l$ layers, in $\mathbb{R}^m$; $h_v^{(0)}$ is the input feature of $v$.

```quote
We consider a class of $\mathsf{MPNN}$s parameterised by neural networks, of the form:
$$\mathbf{h}_{v}^{(t+1)}=\sigma\Big(c_{\mathsf{r}}\mathbf{W}_{\mathsf{r}}^{(t)}\mathbf{h}_{v}^{(t)}+c_{\mathsf{a}}\mathbf{W}_{\mathsf{a}}^{(t)}\sum_{u}\boldsymbol{\mathsf{A}}_{vu}\mathbf{h}^{(t)}_{u}\Big),$$
(2)
where $\sigma$ is a pointwise-nonlinearity, $\mathbf{W}_{\mathsf{r}}^{(t)},\mathbf{W}_{\mathsf{a}}^{(t)}\in\mathbb{R}^{p\times p}$ are learnable weight matrices and $\boldsymbol{\mathsf{A}}$ is a graph shift operator. [...] We also emphasize that the positive scalars $c_{\mathsf{r}},c_{\mathsf{a}}$ represent the weighted contribution of the residual term and of the aggregation term, respectively.
```

## Remarks

The source writes the width as `p` and the depth as `m`; this wiki writes the width as $m$ and the depth as $L$. It writes the layer index `t`, this note writes $l$, and it writes the activation `\sigma`, which this wiki reserves for a standard deviation, so the note writes $\varphi$. The definition includes the degree-normalized adjacency, the row-normalized adjacency and the plain adjacency as choices of $A$.
