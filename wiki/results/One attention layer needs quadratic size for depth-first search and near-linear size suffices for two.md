---
type: result
summary: A transformer with one attention layer that picks correct depth-first moves on all graphs with N vertices needs a representation size of order N squared, while two layers can do it with size of order N log N per layer.
rigor: proved
kind: theorem
provenance: published
source: "[[ma2026transformers]]"
locator: "Theorem 3.3, Corollary 3.4 and Theorem 3.6; proofs in Appendix B"
assumes: ["[[Depth-first search on a directed graph as a token sequence]]", "[[One attention layer with element-wise weights and finite precision]]"]
independent-of: [initialization, objective, algorithm, regime]
quantity: ["[[Representation size of an attention layer]]"]
architectures: ["[[Transformers]]"]
about: ["[[Depth-to-width tradeoff in transformers]]", "[[Expressivity of transformers]]"]
review: draft
---

Consider the task of giving a correct next move of a [[Depth-first search on a directed graph as a token sequence|depth-first search]] on every directed graph with $N$ vertices.

- **One layer.** Every transformer with [[One attention layer with element-wise weights and finite precision|one attention layer with element-wise weights and finite precision]] that solves the task has a [[Representation size of an attention layer|representation size]] of at least order $N^2$.
- **Two layers.** There is a transformer with two such layers that solves it: after every correct search that is not finished, each of its most probable next vertices is a correct move. It has a number of heads that does not depend on $N$, embedding dimension $O(N)$ and $O(\log N)$ bits, so representation size $O(N\log N)$ in each layer.

```quote
Consequently, any one-layer transformer in this architecture that solves the full DFS next-step task on all $N$-vertex directed graphs requires $\Omega(N^{2})$ representation size in the worst case, already on a family with $\Theta(N^{2})$ distinct edges. [...] Then the resulting two-layer transformer has $O(1)$ heads per layer, embedding dimension $O(N)$, and $O(\log N)$-bit precision, hence representation size $O(N\log N)$, and for any graph ${\mathcal{G}}=({\mathcal{V}}=[N],{\mathcal{E}})$ and any valid nonterminated DFS trace $\tau$ on ${\mathcal{G}}$, every token in $\argmax_{v\in{\mathcal{V}}}p_{\theta}(v;\tau_{\text{Prompt}},\tau)$ is a valid DFS move.
```

> [!notation]
> - $N$ — the number of vertices of the graph.

## Proof

- **One layer** (Appendix B.1 and B.2). Take prompts with $M$ edges of which exactly one leaves the current vertex, so that the next move has to be the end of this edge. The ends of the $M$ edges can store $M$ bits. Which edge starts at the current vertex decides which bit the move reveals. In one layer, each head adds up what the ends of the edges contribute into a summary with a bounded number of bits, whichever edge is asked for. A lower bound from communication complexity then gives a size of at least order $M$. On $N$ vertices $M$ can be of order $N^2$.
- **Two layers** (Appendix B.3 to B.5). The first layer copies to each token what the token before it holds. After that every edge sits in one token, and so does every step of the search. In the second layer one head votes for the ends of edges that leave the current vertex and against visited vertices. A weaker head votes for the way back.

> [!notation]
> - $M$ — the number of edges in the list.

## Remarks

- **The second part is a construction.** The source proves no lower bound for two layers. It only counts that a record of the visited vertices alone takes of order $N$ bits, so the construction is within a logarithmic factor of that count (Section 3.1, Appendix B.3).
- **Not a statement on parameters or time.** The source says that it claims no separation in parameter count or running time. The weight matrices have of order $N^2$ entries in both cases.
- The lower bound holds already for prompts with a query and no search, so it is a bound on looking up an edge in a list. The input is an edge list. With one token for each row of the adjacency matrix the count is different, as in [[Two-cycle detection with node-adjacency tokens requires linear width times precision times heads times depth]].
- Both parts are about what weights can do. That training finds the second layer of the construction is proved in one symmetric setting, in [[Two attention heads trained on one relabelled search learn depth-first search on every graph of that size]].
