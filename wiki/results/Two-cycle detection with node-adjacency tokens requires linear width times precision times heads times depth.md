---
type: result
summary: A transformer with model dimension m, depth L, bit precision q and h heads per layer that detects directed 2-cycles with adjacency-row tokens needs mqhL = Omega(N) with residual connections or mqh = Omega(N) without.
rigor: proved
kind: theorem
provenance: published
source: "[[yehudai2025depth]]"
locator: "Theorem 4.2"
assumes: ["[[Two-cycle detection task]]", "[[Node-adjacency tokenization]]", "[[Arbitrary per-token MLP]]"]
independent-of: [initialization, objective, algorithm, regime]
uses: ["[[Residual connection]]"]
architectures: ["[[Transformers]]"]
about: ["[[Depth-to-width tradeoff in transformers]]"]
review: draft
---

Let $T$ be a transformer with model dimension $m$, depth $L$, bit precision $q$, and $h$ attention heads in each layer, whose input graphs are given by [[Node-adjacency tokenization]]: each token is a row of the adjacency matrix. If $T$ solves the [[Two-cycle detection task|directed two-cycle detection task]] on $N$-node graphs, then either $m q h L = \Omega(N)$ if $T$ has [[Residual connection|residual connections]], or $m q h = \Omega(N)$ if it has none.

```quote
Let $T$ be a transformer with embedding dimension $m$ depth $L$, bit-precision $p$ and $H$ attention heads in each layer. Also, assume that the input graphs to $T$ are embedded such that each token is equal to a row of the adjacency matrix. Then, if $T$ can detect $2$-cycles on directed graphs, the following must hold: (1) If $T$ has residual connections then $mpHL=\Omega(n)$; or (2) If $T$ doesn’t have residual connections then $mpH=\Omega(n)$.
```

> [!notation]
> - $N$ — the number of nodes of the input graph; the source writes it `n`.
> - $q$ — the bit precision of the transformer; the source writes it `p`.
> - $h$ — the number of attention heads in each layer; the source writes it `H`.
> - $T$ — the transformer whose two-cycle detection power is bounded.
> - $\varepsilon$ — a positive constant exponent below one.

## Proof

The source proves Theorem 4.2 in Appendix B.3 by a communication-complexity argument, reducing set disjointness to two-cycle detection with adjacency-row tokens. The bound is unconditional and cannot be avoided by logarithmic depth: for example, when $m = O(N^{1-\varepsilon})$ and $q, h = O(\log N)$, a transformer with residual connections needs depth $\Omega(N^{\varepsilon})$, and one without residual connections cannot solve the task at all (Section 4.2).

## Remarks

- The caveat stated by the source is that the lower bound relies on the input graph being embedded specifically as rows of the adjacency matrix (Section 4.2).
- Unlike the lower bounds of Sanford et al. (2024a) cited in Section 4.1, this lower bound does not rest on the one-versus-two-cycle conjecture (Section 4.2).
