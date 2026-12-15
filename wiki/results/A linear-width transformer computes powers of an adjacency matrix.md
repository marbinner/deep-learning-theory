---
type: result
summary: An O(r)-layer transformer with embedding dimension O(N) outputs the i-th row of the r-th power of the adjacency matrix at token i for a graph given by its adjacency rows.
rigor: proved
kind: theorem
provenance: published
source: "[[yehudai2025depth]]"
locator: "Theorem 4.3"
assumes: ["[[Node-adjacency tokenization]]", "[[Arbitrary per-token MLP]]", "[[Logarithmic bit precision of transformer values]]"]
independent-of: [initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Depth-to-width tradeoff in transformers]]"]
review: draft
---

For a positive integer $r$, there exists an $O(r)$-layer transformer with embedding dimension $m = O(N)$ such that, for any $N$-node graph given by [[Node-adjacency tokenization|adjacency rows]] of its adjacency matrix $A$, the output at token $i$ is the $i$-th row of $A^{r}$. The transformer has an [[Arbitrary per-token MLP|arbitrary per-token MLP]] and [[Logarithmic bit precision of transformer values|logarithmic bit precision]].

```quote
There exists an $O(L)$-layer transformer with embedding dimension $m=O(n)$ such that, for any graph embedded as rows of an adjacency matrix $A$, the output of the transformer in the $i$-th token is the $i$-th row of $A^{L}$.
```

> [!notation]
> - $N$ — the number of nodes of the graph; the source writes it `n`.
> - $r$ — the number of layers and the exponent of the matrix power, which the source writes as $L$ in both places.

## Proof

The source proves Theorem 4.3 in Appendix B.4 by choosing key and query parameters so that the softmax matrix approximates $A$, and then inductively encoding $A^{j}$ in the value matrix of the $j$-th layer to compute $A^{j+1}$ (Section 4.2). With $r = 2$, the result gives a two-layer linear-width transformer that solves the directed [[Two-cycle detection task|two-cycle detection task]] by reading the diagonal of $A^2$. The source also notes that $A^{r}_{i,j}$ counts walks of length $r$ from node $i$ to node $j$, so checking whether $A^{N}$ contains no zero entry solves connectivity with linear width (Section 4.2).

## Remarks

- This is an existence construction: the weights are chosen with access to the softmax matrix approximation, and the result says nothing about whether gradient training finds them.
- The statement fixes $r$ as the depth and exponent; for a fixed target power the transformer depth is $O(r)$ and its width is $O(N)$.
