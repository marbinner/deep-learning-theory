---
type: result
summary: Conditional on Conjecture 2.4 of Sanford et al. 2024b, a transformer with adjacency-matrix inputs and width O(N^(2-epsilon)) cannot verify Eulerian cycles unless its depth is Omega(log N).
rigor: proved
kind: theorem
provenance: published
source: "[[yehudai2025depth]]"
locator: "Theorem 5.1"
assumes: ["[[Eulerian cycle verification task]]", "[[Arbitrary per-token MLP]]", "[[Logarithmic bit precision of transformer values]]"]
independent-of: [initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Depth-to-width tradeoff in transformers]]"]
review: draft
---

Conditional on Conjecture 2.4 from Sanford et al. (2024b), the [[Eulerian cycle verification task|Eulerian cycle verification problem]] on multigraphs with self loops cannot be solved by a transformer with adjacency-matrix inputs if its embedding dimension is $m = O(N^{2-\varepsilon})$ for any constant $\varepsilon > 0$, unless its depth is $L = \Omega(\log N)$. The transformer has an [[Arbitrary per-token MLP|arbitrary per-token MLP]] and [[Logarithmic bit precision of transformer values|logarithmic bit precision]].

```quote
Under Conjecture 2.4 from Sanford et al. (2024b), the Eulerian cycle verification problem on multigraphs with self loops cannot be solved by transformers with adjacency matrix inputs if $m=O\left(n^{2-\epsilon}\right)$ for any constant $\epsilon>0$, unless $L=\Omega(\log(n))$.
```

> [!notation]
> - $N$ — the number of nodes of the multigraph; the source writes it `n`.
> - $\varepsilon$ — a positive constant exponent; the source writes it `\epsilon`.

## Proof

The source proves Theorem 5.1 in Appendix C.2 by reduction from the one-versus-two-cycle problem: an instance with $N^2$ nodes is randomly projected to a dense multigraph with $N$ nodes while keeping all edges, and a transformer solving Eulerian cycle verification on that multigraph would solve the original one-versus-two-cycle instance (Section 5.1). The lower bound is conditional on the cited conjecture.

## Remarks

- The source notes that the one-versus-two-cycle instance has only $N$ edges, so the reduction must produce a dense multigraph with $\Omega(N^2)$ edges to obtain a near-quadratic lower bound (Section 5.1).
- This separates Eulerian cycle verification, which needs nearly quadratic width at constant depth, from the linear-width tasks of Section 4 and the sub-quadratic width of subgraph counting in Theorem 5.2.
