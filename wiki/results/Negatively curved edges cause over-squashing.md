---
type: result
summary: An edge whose Balanced Forman curvature is at most minus two plus a small constant forces many nodes two hops away to depend only weakly on the feature at one endpoint, so negatively curved edges cause over-squashing.
rigor: proved
kind: theorem
provenance: published
source: "[[topping2022understanding]]"
locator: "Theorem 4"
assumes: ["[[Message-passing GNN]]", "[[Bounded-derivative message and update functions]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
shows: ["[[Oversquashing (definition)]]"]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $G$ be a simple, undirected, connected graph and let a [[Message-passing GNN|message-passing neural network]] on it of depth $L \ge 2$ have [[Bounded-derivative message and update functions|bounded-derivative]] message and update functions. For an edge $i \sim j$ with $d_i \le d_j$, suppose the [[Bounded-derivative message and update functions|gradient bounds]] $\alpha, \beta$ hold at every layer and there is a constant $\delta$ with $0 < \delta < (\max\{d_i, d_j\})^{-1/2}$, $\delta < \gamma_{\max}^{-1}$ and Balanced Forman curvature $\operatorname{Ric}(i,j) \le -2 + \delta$. Then there is a set $Q_j$ of more than $\delta^{-1}$ nodes at distance exactly $2$ from $i$ such that, at every layer $\ell_0$ from $0$ to $L-2$,

$$\frac{1}{|Q_j|}\sum_{k \in Q_j}\left|\frac{\partial h_k^{(\ell_0+2)}}{\partial h_i^{(\ell_0)}}\right| < (\alpha\beta)^2\,\delta^{1/4}.$$

So an edge that is negatively curved enough makes the representations of many nodes two hops away depend only weakly on the feature at one endpoint: negatively curved edges are where [[Oversquashing (definition)|over-squashing]] is born.

> [!notation]
> - $\operatorname{deg}_i$ — the degree of node $i$ in $G$; the source writes the degree with a letter the wiki reserves for the input dimension, with a subscript, and there it is the degree of a node. The degree of $j$ is written the same way.
> - $\operatorname{Ric}(i,j)$ — the Balanced Forman curvature of the edge $i \sim j$, a combinatorial curvature that is greater than $-2$ and is negative when the edge acts as a bridge between the one-hop neighborhoods of its endpoints.
> - $\gamma_{\max}$ — the maximal number of four-cycles based at the edge $i \sim j$ that traverse a common node, kept small to avoid degenerate cases.
> - $\delta$ — the positive constant measuring how far below $-2$ the curvature of the edge is.
> - $Q_j$ — the set of nodes at distance exactly $2$ from $i$ whose weak dependence the theorem bounds; $S_2(i)$ is that set of all such nodes.

The representations $h_k^{(\ell_0+2)}$ and $h_i^{(\ell_0)}$ of nodes $k$ and $i$ at the given layers use the symbol $h$ that [[Message-passing GNN]], which this note assumes, declares for the feature vector of a node.

```quote
Consider a MPNN as in equation 1. Let $i\sim j$ with $d_{i}\leq d_{j}$ and assume that:
```

## Proof

The source proves it in its Section 3. It bounds the Balanced Forman curvature of the edge below by a quantity that controls how the one-hop neighborhoods of $i$ and $j$ overlap, then uses the sensitivity bound of [[The dependence on a distant feature decays with a power of the adjacency]] to show that a sufficiently negative curvature forces the average sensitivity of the nodes at distance two to be small, of order $(\alpha\beta)^2\delta^{1/4}$.

## Remarks

The theorem is a statement about the input graph and the bounded-derivative functions, not about trained weights: the curvature is a property of $G$ alone, so the result says which edges of a graph are bottlenecks before any network is trained on it. The bound is an average over the set $Q_j$, whose size grows as $\delta$ shrinks, not a per-node statement, and the constant $\delta$ must be small enough relative to the degrees and to $\gamma_{\max}$. The condition $\operatorname{Ric}(i,j) > -2$ always holds, so the theorem is about how far below $-2$ the curvature falls.