---
type: definition
kind: object
summary: A one-layer graph convolutional network whose node output applies a graph filter to node features, a shared linear map, and a pointwise activation.
axis: architecture
source: "[[verma2019stability]]"
locator: "Section 3.1, Eqs. (1)--(2)"
review: draft
---

A **single-layer graph convolutional network** (GCNN) computes node outputs from node features through a graph filter $g(Q)$ of the graph Laplacian $Q$ (or a normalized version of it). In the full-graph view its node feature matrix is mapped to outputs by

$$f(Z_G,\theta)=\varphi\big(g(Q)\, Z_G\, \theta\big),$$

where $\varphi$ is the activation function, $Z_G$ is the matrix of node features and $\theta$ the parameter vector. In the ego-graph view at node $v$, with at most one-hop neighbors in $N_G(v)$ (including $v$ itself) and filter entries $e_{vu}=[g(Q)]_{vu}$,

$$f(x_v,\theta)=\varphi\Big(\sum_{u\in N_G(v)} e_{vu}\, x_u^\top \theta\Big),$$

where $x_u$ is the feature vector of neighbor $u$. The **largest absolute eigenvalue** of the graph filter is

$$\mu_G^{\max}=\max_i \lvert \mu_i^{(g)}\rvert,$$

where $\mu_i^{(g)}$ are the eigenvalues of $g(Q)$; when $g(Q)$ is neither symmetric nor normal, the source defines $\mu_G^{\max}$ as its largest singular value.

```quote
Single Layer GCNN (Full Graph View): Output function of a single layer GCNN model – on all graph nodes together – can be written in a compact matrix form as follows,

(1)

$$\begin{split}f(\mathbf{X},\bm{\uptheta})&=\sigma\Big(g(\mathbf{L})\mathbf{X}\bm{\uptheta}\Big)\\
\end{split}$$

where $g(\mathbf{L})$ is a graph filter. Some commonly used graph filters are
a linear function of $\mathbf{A}$ as $g(\mathbf{L})=\mathbf{A}+\mathbf{I}$ (Xu
et al., 2018) (here $\mathbf{I}$ is the identity matrix) or a Chebyshev polynomial of $\mathbf{L}$ (Defferrard et al., 2016).

Single Layer GCNN (Ego-Graph View): We will work with the notion of ego-graph for each node (extracted from $G$) as it contains the complete information needed for computing the output of a single layer GCNN model. We can re-write the Equation (1) for a single node prediction as,

(2)

$$\begin{split}f(\mathbf{x},\bm{\uptheta})&=\sigma\Big(\sum_{\mathclap{\begin{subarray}{c}j\in\\
\pazocal{N}(\mathbf{x})\end{subarray}}}e_{\cdot j}\mathbf{x}^{T}_{j}\bm{\uptheta}\Big)\\
\end{split}$$

where $e_{\cdot j}\in\mathbb{R}=[g(\mathbf{L})]_{\cdot j}$ is the weighted edge (value) between node $\mathbf{x}$ and its neighbor $\mathbf{x}_{j}$, $j\in\pazocal{N}(\mathbf{x})$ if and only $e_{\cdot j}\neq 0$. The size of an ego-graph depends upon $g(\mathbf{L})$. We assume that the filters are localized to the $1-$hop neighbors, but our analysis is applicable to $k-$hop neighbors. For further notational clarity, we will consider the case $D=1$, and thus $f(\mathbf{x},\bm{\uptheta}_{S})=\sigma\Big(\sum_{j\in\\
\pazocal{N}(\mathbf{x})}e_{\cdot j}\mathbf{x}_{j}\bm{\uptheta}_{S}\Big)$. Our analysis holds for the general $D-$dimensional case.
```

> [!notation]
> - $g(Q)$ — the graph filter, a matrix function of the graph Laplacian; the source writes the Laplacian `$\mathbf{L}$`, which this wiki cannot use because $L$ is the depth.
> - $Q$ — the graph Laplacian, or a normalized version of it, of the input graph.
> - $G$ — the input graph.
> - $v$, $u$ — nodes of $G$; $u$ is used for a one-hop neighbor of $v$.
> - $N_G(v)$ — the set of nodes at most one hop from node $v$, including $v$ itself; the graph has $N$ nodes.
> - $Z_G$ — the matrix of node features of the graph; the source writes it `$\mathbf{X}$`.
> - $e_{vu}$ — the filter weight between node $v$ and node $u$, an entry of $g(Q)$.
> - $\mu_G^{\max}$ — the largest absolute eigenvalue of the graph filter, or its largest singular value when the filter is neither symmetric nor normal; $\mu_i^{(g)}$ are the eigenvalues of $g(Q)$. The source writes them `$\lambda_G^{\max}$` and `$\lambda_i^{(g)}$`.

## Remarks

The source writes the graph size as `$N$` and the feature dimension as `$D$`; this note keeps $N$ for the graph size and uses the wiki's input dimension $d$ where a dimension is needed. The source's eigenvalue symbols are written here with $\mu$ because $\lambda$ is reserved for the penalty strength. The source defines the neighbor index set as the nodes at most one hop away, including the node itself, with one-hop neighbors determined by the graph filter; its neighbor set therefore includes the self term. The single-layer model can be written in the ego-graph view because one layer of graph convolution needs only the node and its one-hop neighbors, and the source's analysis assumes filters localized to one hop, although it says the analysis applies to $k$-hop neighbors as well.
