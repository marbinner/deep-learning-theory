---
type: result
summary: For every L of at least 3 there is a transformer with L layers and width linear in the number of vertices that tests before each depth-first move whether a child can reach the goal in at most 2 to the power L-3 steps.
rigor: proved
kind: theorem
provenance: published
source: "[[ma2026transformers]]"
locator: "Theorem 3.8 and Lemma B.2, proof in Appendix B.6"
assumes: ["[[Depth-first search on a directed graph as a token sequence]]"]
independent-of: [initialization, objective, algorithm, regime]
uses: ["[[Depth-first search with bounded look-ahead]]"]
architectures: ["[[Transformers]]"]
about: ["[[Depth versus breadth of reasoning]]", "[[Depth-to-width tradeoff in transformers]]", "[[Expressivity of transformers]]"]
review: draft
---

For every number of layers $L\ge3$ there is a transformer with $L$ layers, without a causal mask, that carries out [[Depth-first search with bounded look-ahead|depth-first search with look-ahead]] of radius

$$r=2^{L-3}$$

on every directed graph with $N$ vertices. The number of heads in each layer does not depend on $N$, the embedding dimension is $O(N)$, and the numbers have $O(\log N)$ bits, with constants that may depend on $L$.

```quote
For every integer $k\geq 3$, there exists a $k$-layer transformer with unmasked attention, $O(1)$ heads per layer, embedding dimension $O(N)$, and $O_{k}(\log(N+1))$-bit fixed-point precision [...] that implements $L$-look-ahead DFS with $L=1+2^{k-3}$.
```

> [!notation]
> - $N$ — the number of vertices of the graph.
> - $r$ — the radius of the look-ahead, in edges counted from the child.

## Proof

Appendix B.6, by construction. The token vectors also carry their position and marks for the first token and for every third position, by which the layers find the edges in the list. The first two layers store at each edge of the list which vertices its two ends can reach in at most one step. Each further layer joins two such sets: what can be reached in $2\rho$ steps is what can be reached in $\rho$ steps from what can be reached in $\rho$ steps. So the radius doubles. The last layer checks for each unvisited child whether the goal is in its set, and otherwise falls back on the ordinary rule.

> [!notation]
> - $\rho$ — a number of steps along edges.

## Remarks

- **An upper bound only.** The source has no lower bound that shows that fewer layers could not look as far.
- **The number of bits grows with depth.** The construction uses $O(2^{L-3}\log N)$ bits, in proportion to the radius (Appendix B.6).
- **Longer look-ahead is not proved to make the search shorter.** The rule takes the first child that passes the test and not the nearest to the goal. The source bounds the number of moves in the worst case only for a stronger rule, which takes the child nearest to the goal. It says that its network is not claimed to follow that rule (Appendix B.6, Lemma B.4 and Corollary B.5).
- **Built and not trained.** The weights are written down. The training result of the same paper, [[Two attention heads trained on one relabelled search learn depth-first search on every graph of that size]], has two layers and no look-ahead.
