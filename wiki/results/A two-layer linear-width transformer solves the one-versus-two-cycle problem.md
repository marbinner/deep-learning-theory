---
type: result
summary: A transformer with two self-attention layers and embedding dimension O(N) solves the one-versus-two-cycle problem on N-node graphs under node-adjacency tokenization.
rigor: proved
kind: theorem
provenance: published
source: "[[yehudai2025depth]]"
locator: "Theorem 4.1"
assumes: ["[[One-versus-two-cycle problem]]", "[[Node-adjacency tokenization]]", "[[Arbitrary per-token MLP]]", "[[Logarithmic bit precision of transformer values]]"]
independent-of: [initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Depth-to-width tradeoff in transformers]]"]
review: draft
---

For every $N$, there exists a transformer with $2$ self-attention layers and embedding dimension $O(N)$ that solves the [[One-versus-two-cycle problem|one-versus-two-cycle problem]] on $N$-node graphs, when the graph is given by [[Node-adjacency tokenization]] and the transformer has an [[Arbitrary per-token MLP|arbitrary per-token MLP]] and [[Logarithmic bit precision of transformer values|logarithmic bit precision]].

```quote
There exists a transformer with $2$ layers of self-attention, and embedding dimension $O(n)$ that solves the $1$ vs. $2$ cycle problem.
```

> [!notation]
> - $N$ — the number of nodes of the graph; the source writes it `n`.

## Proof

The source proves Theorem 4.1 in Appendix B.2 (Section 4.1 gives the intuition): because the input graph has only $N$ edges, attention can gather all of them into a single token, and the unrestricted per-token MLP then solves the one-versus-two-cycle problem from that token. The construction is an upper bound: it gives weights that solve the task and does not say that training finds them.

## Remarks

- The result is tight in width against the conjectured lower bound of Sanford et al. (2024a), which states that an embedding dimension below any fixed power of $N$ cannot solve the task unless the number of rounds, and hence the depth, is $\Omega(\log N)$ (Section 4.1).
- The source notes that the same trick does not solve connectivity on general graphs, because such a graph can have $\Omega(N^2)$ edges and cannot be compressed into one token of linear width (Section 4.1).
