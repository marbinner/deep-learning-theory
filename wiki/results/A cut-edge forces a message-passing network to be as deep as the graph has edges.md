---
type: result
summary: "The commute time of two nodes joined by a cut-edge is twice the number of edges, so the source reads its depth lower bound as saying an MPNN may need a number of layers of the order of the number of edges to mix their features."
rigor: heuristic
provenance: published
source: "[[digiovanni2024power]]"
locator: "Section 4.2"
assumes: ["[[Message-passing network with residual and aggregation weights]]", "[[Bounded weights and twice differentiable message function]]", "[[Simple non-bipartite graph]]"]
independent-of: [initialization, algorithm]
shows: ["[[Oversquashing (definition)]]"]
architectures: ["[[Graph neural networks]]"]
uses: ["[[A message-passing network mixing distant nodes is at least a constant times their commute time deep]]", "[[Cut-edge]]"]
about: ["[[Information flow across graph bottlenecks]]"]
review: draft
---

Let $G$ be a connected graph with a [[Cut-edge|cut-edge]] $(v,u)$, and let a [[Message-passing network with residual and aggregation weights|message-passing network with residual and aggregation weights]] satisfy [[Bounded weights and twice differentiable message function]] with the weight condition of [[A message-passing network mixing distant nodes is at least a constant times their commute time deep]], whose graph shift operator is the symmetrically normalized adjacency. Theorem 4.4 bounds the number of layers $L$ of such a network that generates the mixing a task requires between the features of $v$ and $u$ from below by inequality (9) of that note. On a cut-edge the [[commute time of a random walk]] between the two adjacent endpoints is $\tau(v,u) = 2 \lvert E \rvert$, with $\lvert E \rvert$ the number of edges of $G$, which the source reads as MPNNs needing $L = \Omega(\lvert E \rvert)$ layers to generate enough mixing along a cut-edge, even though $v$ and $u$ are at distance one.

```quote
Since the commute time of two adjacent nodes $v,u$ equals $2\lvert\mathsf{E}\rvert$ if $(v,u)$ is a cut-edge (Aleliunas et al., 1979), our result shows that MPNNs may require $m=\Omega(\lvert\mathsf{E}\rvert)$ to generate enough mixing along a cut-edge, drawing a connection with Zhang et al. (2023), where it was shown that most GNNs fail to identify cut-edges on unattributed graphs.
```

## Proof

The source asserts this consequence in one sentence of Section 4.2, after the proof discussion of Corollary 4.5: it substitutes the commute time $2\lvert E \rvert$ of the endpoints of a cut-edge into its depth lower bound and reads the result as MPNNs needing $m=\Omega(\lvert E \rvert)$ layers. It does not prove a separate theorem for it, and it attributes the value of the commute time to Aleliunas et al. (1979), where it is standard for a graph whose two nodes are joined by a bridge. The sentence is hedged: it says MPNNs *may* require that depth.

## Remarks

The source writes the number of layers as `m` and the edge set as upright `\mathsf{E}`; this note writes the depth $L$ and the edge count $\lvert E \rvert$. This is what the source's lower bound forces on a network that mixes the two features: it does not say that a network of that depth does mix them, it holds only under the weight condition and the mixing hypothesis of Theorem 4.4, and it is not a statement about cut-edge identification on unattributed graphs, which the source mentions as related work. The result bears on the conjecture of [[A topology-dependent distance threshold for message-passing networks]] without resolving it.