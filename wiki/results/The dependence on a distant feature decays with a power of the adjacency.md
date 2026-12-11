---
type: result
summary: In a message-passing neural network with bounded-derivative functions, the sensitivity of a node's representation to a feature at distance r+1 is bounded by a power of the normalized augmented adjacency.
rigor: proved
kind: lemma
provenance: published
source: "[[topping2022understanding]]"
locator: "Lemma 1"
assumes: ["[[Message-passing GNN]]", "[[Bounded-derivative message and update functions]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
shows: ["[[Oversquashing (definition)]]"]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $G$ be a simple, undirected, connected graph and let a [[Message-passing GNN|message-passing neural network]] on it have [[Bounded-derivative message and update functions|bounded-derivative]] message and update functions. For any two nodes $i$ and $s$ with $s$ at distance $r+1$ from $i$, the sensitivity of the representation of $i$ after $r+1$ layers to the input feature of $s$ is at most

$$\left|\frac{\partial h_i^{(r+1)}}{\partial x_s}\right| \le (\alpha\beta)^{r+1}\,(\hat{A}^{r+1})_{is},$$

where $\alpha$ and $\beta$ bound the gradients of the update and message functions and $\hat{A}$ is the normalized augmented adjacency matrix of $G$. The bound is a power of the adjacency: on a binary tree the entry $(\hat{A}^{r+1})_{is}$ equals $2^{-1}3^{-r}$, so the dependence of a node on a feature at distance $r$ decays exponentially in $r$, which is [[Oversquashing (definition)|over-squashing]] read off the Jacobian.

> [!notation]
> - $s$ — a node of the graph at distance $r+1$ from $i$; its input feature is written with the letter the wiki reserves for a training input and the node as a subscript, and there it is a node feature.
> - $\hat{A}$ — the normalized augmented adjacency matrix, the degree-normalized adjacency with a self-loop at every node.
> - $A$ — the adjacency matrix of $G$, and $I$ the identity matrix.
> - $\tilde{A}$, $\tilde{D}$ — the adjacency and degree matrices of $G$ with a self-loop added at every node.
> - $\operatorname{dist}_G$ — the shortest-path distance on $G$; $S_{r+1}(i)$ is the set of nodes at distance exactly $r+1$ from $i$.

The representation $h_i^{(r+1)}$ of node $i$ after $r+1$ layers uses the symbol $h$ that [[Message-passing GNN]], which this note assumes, declares for the feature vector of a node.

```quote
Assume an MPNN as in equation 1. Let $i,s\in V$ with $s\in S_{r+1}(i)$. If $\lvert\nabla\phi_{\ell}\rvert\leq\alpha$ and $\lvert\nabla\psi_{\ell}\rvert\leq\beta$ for $0\leq\ell\leq r$, then
```

## Proof

The source proves it in its Section 2.2 by unrolling the message-passing recursion of equation 1 and applying the chain rule: each layer contributes a factor bounded by $\alpha\beta$ from the derivatives of the update and message functions and a factor $\hat{A}$ from the propagation of messages to neighbors, so after $r+1$ layers the Jacobian is bounded by $(\alpha\beta)^{r+1}$ times the $(r+1)$-th power of $\hat{A}$. On a binary tree the entry $(\hat{A}^{r+1})_{is}$ is $2^{-1}3^{-r}$, which gives the exponential decay.

## Remarks

The lemma holds for any simple, unweighted, connected graph and any message-passing neural network whose message and update functions have bounded gradients, which is why the parts of the setup they do not touch are listed as independent of. It bounds the sensitivity of one node's representation to one distant feature; it does not say what a trained network learns, and the bound is an upper bound that may be loose. The exponential decay on a binary tree is the worst case the source names: on a graph with more edges between $i$ and $s$ the entry $(\hat{A}^{r+1})_{is}$ is larger and the decay slower.