---
type: assumption
summary: Every node feature vector has Euclidean norm at most a fixed constant.
axis: data
source: "[[garg2020generalization]]"
locator: "Section 5, Eq. (2)"
review: draft
---

Every node feature vector has Euclidean norm at most $C_x$: $\lVert x_v\rVert_2\le C_x$ for every node $v$ of every input graph.

```quote
We consider locally permutation invariant GNNs, where in each layer $\ell$, the embedding $h_{v}^{\ell}\in\mathbb{R}^{r}$ of node $v$ of a given input graph is updated by aggregating the embeddings of its neighbors, $u\in N(v)$, via an aggregation function $\rho:\mathbb{R}^{r}\to\mathbb{R}^{r}$. [...] We assume $\rho(0)=0$, $||x_{v}||_{2}\leq B_{x}$ for all $v$, $||\phi(x)||_{\infty}\leq b<\infty$ for all $x\in\mathbb{R}^{r}$, $\phi(0)=0$, $g(0)=0$. One possible choice of $\phi$ is a squashing function such as tanh.
```

> [!notation]
> - $C_x$ — the bound on the Euclidean norm of every node feature vector; the source writes it `$B_x$`.
> - $v$ — a node of an input graph.

## Remarks

The condition is on the input data: it bounds the norm of each node feature vector, not the number of nodes or the graph degree. The source states it together with the boundedness and Lipschitz conditions on the update maps in [[Mean-field message-passing GNN]].
