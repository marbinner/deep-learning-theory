---
type: definition
kind: object
summary: A kernel and a signal on a metric-measure space that generate random weighted graphs with node features by sampling points independently from the space.
axis: data
source: "[[maskey2022generalization]]"
locator: "Definition 2.3 (Section 2.2)"
review: draft
---

Let $(\chi,\delta_\chi,\mu)$ be a metric-measure space, with metric $\delta_\chi$ and probability Borel measure $\mu$. A **random graph model** (RGM) on $(\chi,\delta_\chi,\mu)$ is a pair $(\omega,s)$ of a measurable kernel $\omega:\chi\times\chi\to\mathbb{R}$ and a measurable signal $s:\chi\to\mathbb{R}$. Drawing $N$ points $z_1,\dots,z_N$ independently from $\mu$ produces the random graph $G$ with nodes $z_1,\dots,z_N$, adjacency weights $A_{ij}=\omega(z_i,z_j)$, and node signal values $s(z_i)$; write $(G,s_G)\sim(\omega,s)$.

```quote
#### Definition 2.3 .

A random graph model (RGM) on $(\chi,d,\mu)$ is defined as a pair $(W,f)$ of a kernel $W:\chi\times\chi\to\mathbb{R}$ and a measurable function $f:\chi\to\mathbb{R}$ called a metric-space signal. We define a random graph with corresponding node features $(G,\mathbf{f})$ by sampling $N$ i.i.d. random points $X_{1},\ldots,X_{N}$ from $\chi$, with probability density $\mu$, as the nodes of $G$. The weight matrix $\mathbf{W}=(w_{i,j})_{i,j}$ of $G$ is defined by $w_{i,j}=W(X_{i},X_{j})$ for $i,j=1,\ldots,N$. The graph signal $\mathbf{f}$ is defined by $\mathbf{f}_{i}=f(X_{i})$. We say that $(G,\mathbf{f})$ is drawn from $W$, and denote $(G,\mathbf{f})\sim(W,f)$.
```

> [!notation]
> - $\chi$ — the set of points of the metric-measure space.
> - $\delta_\chi$ — the metric on $\chi$; the source writes it `$d$`, which this wiki reserves for the input dimension.
> - $\mu$ — the probability Borel measure on $\chi$.
> - $\omega$ — the kernel, a measurable function $\chi\times\chi\to\mathbb{R}$; it gives the edge weights of the random graph. The source writes it `$W$`, which this wiki reserves for a weight matrix of a network.
> - $s$ — the graph signal, a measurable function $\chi\to\mathbb{R}$; it gives the node features, and $s_G$ is its restriction to the nodes of $G$. The source writes it `$f$`, which this wiki reserves for the model function.
> - $N$ — the number of nodes of the sampled graph; a positive integer.
> - $z_i$ — the $i$-th sampled point of $\chi$; the source writes it `$X_{i}$`.
> - $G$ — the sampled weighted graph.
> - $A_{ij}$ — the weight of the edge between nodes $z_i$ and $z_j$, equal to $\omega(z_i,z_j)$.

## Remarks

The source draws a probability density with respect to $\mu$ in Definition 2.3; here the sampling is written from $\mu$ itself. The random graph model is the data distribution on graph-and-signal pairs $(G,s_G)$. The source's kernel `W` and signal `f` are renamed $\omega$ and $s$ here because $W$ and $f$ already name a network's weight matrix and model function in the wiki.
