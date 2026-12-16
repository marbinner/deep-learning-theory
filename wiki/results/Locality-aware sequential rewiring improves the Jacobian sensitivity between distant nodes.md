---
type: result
summary: On a graph with a single path of length r between v and u, a LASER edge from v to a node at distance l on that path gives a lower bound on the expected Jacobian sensitivity between v and u above that of a GCN.
rigor: proved
kind: proposition
provenance: published
source: "[[barbero2024locality]]"
locator: "Proposition A.1 (Proposition 5.1 in the main text)"
assumes: ["[[Locality-aware sequential rewiring]]", "[[A unique path between two nodes of a graph]]"]
independent-of: [target, initialization, objective, algorithm, regime]
shows: ["[[Oversquashing (definition)]]"]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $G$ be a finite connected undirected graph, let $v$ and $u$ be nodes with $\operatorname{dist}_G(v,u)=r$, and assume there is a single path of length $r$ connecting $v$ and $u$. Assume that a [[Locality-aware sequential rewiring|LASER]] rewiring adds an edge between $v$ and a node $z$ on that path with $\operatorname{dist}_G(v,z)=\iota<r$, and assume, as in the appendix statement, that all products of the weight matrices have unit norm. Let $J^{(k)}(v,u)$ be the Jacobian of the feature of node $v$ after $k$ layers of a GCN on $G$ with respect to the input feature of node $u$, and let $\tilde J^{(k)}(v,u)$ be the corresponding Jacobian for LASER-GCN. The expectation is taken over the Bernoulli variable of the ReLU derivative, which the source assumes has probability of success $\rho$ for every path in the computational graph. Then for every $k \le r$,

$$\lVert \mathbb{E}[\tilde J^{(r-\iota+1)}(v,u)] \rVert \ge \frac{(\delta_{\min})^{\iota}}{\sqrt{\delta_{\iota-1}(v)\,\delta_{\iota-1}(z)}} \, \lVert \mathbb{E}[J^{(k)}(v,u)] \rVert.$$

So a LASER edge to a node on the path raises the lower bound on the Jacobian sensitivity between distant nodes, which the source reads as alleviating [[Oversquashing (definition)|over-squashing]].

> [!notation]
> - $G$ — a finite connected undirected graph with node set and neighbor sets $N_G(v)$.
> - $r$ — the distance between $v$ and $u$ in $G$.
> - $z$ — the node on the single path from $v$ to $u$ to which LASER adds an edge; the source writes it $j$.
> - $\iota$ — the distance from $v$ to $z$ in $G$; the source writes it `\ell`.
> - $J$ — the Jacobian of the node features of a GCN on $G$, so that $J^{(k)}(v,u)$ is the derivative of the feature of $v$ after $k$ layers with respect to the input feature of $u$.
> - $\tilde J$ — the corresponding Jacobian of LASER-GCN.
> - $\operatorname{dist}_G$ — the shortest-path distance in $G$.
> - $\delta_{\min}$ — the smallest degree of a node in $G$.
> - $\delta_{\iota}(x)$ — for a node $x$, the degree of $x$ in the graph whose edges join pairs of nodes at distance $\iota+1$ in $G$; the source writes it `d_{x,\ell}`.

```quote
Let $v,u\in\mathsf{V}$ with $d_{\mathsf{G}}(v,u)=r$, and assume that there exists a single path of length $r$ connecting $v$ and $u$.
Assume that LASER adds an edge between $v$ and some node $j$ belonging to the path of length $r$ connecting $v$ to $u$, with $d_{\mathsf{G}}(v,j)=\ell<r$. Finally, assume for simplicity that all products of weight matrices have unit norm. Then for all $m\leq r$, we have

$$\|\mathbb{E}[\tilde{\mathbf{J}}^{(r-\ell+1)}(v,u)]\|\geq\frac{(d_{\mathrm{min}})^{\ell}}{\sqrt{d_{v,\ell-1}d_{j,\ell-1}}}\|\mathbb{E}[\mathbf{J}^{(m)}(v,u)]\|$$
```

## Proof

The source proves it in Appendix A.1, Proposition A.1. It writes the expected Jacobian of $m$ layers of GCN as a product of the weight matrices, the ReLU-derivative factor and the $(m)$-th power of the symmetrically normalized adjacency, and compares it with the expected Jacobian of LASER-GCN, in which the added edge contributes the relation adjacency of snapshot $\iota-1$; taking the ratio and using the uniqueness of the path gives the stated lower bound. On the source's notation, the main-text Proposition 5.1 states no unit-norm assumption, while Proposition A.1 adds it.

## Remarks

The source writes the node on the path as `j` and the relation degrees as `d_{v,\ell}` and `d_{j,\ell}`; this note writes them $z$ and $\delta_\iota$. The meaning of the expected Jacobian is that of the source's GCN analysis: the expectation is over the Bernoulli variable of the ReLU derivative, with probability of success $\rho$ for every path in the computational graph. The result is a lower bound on the Jacobian sensitivity for LASER-GCN on a graph with a unique path; it is not a statement about a trained network. The main-text Proposition 5.1 states no unit-norm assumption, while Proposition A.1 adds it.
