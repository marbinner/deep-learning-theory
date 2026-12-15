---
type: result
summary: A log-depth (17,2,1)-universal transformer with fixed model dimension and feedforward width, using causal and unmasked heads, solves graph connectivity on N-vertex graphs when unrolled ceil(log2 N) times.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2025little]]"
locator: "Theorem 2 and Appendix D"
assumes: ["[[Universal transformer (definition)]]", "[[Saturated transformer (definition)]]", "[[Masked pre-norm]]", "[[Beginning-of-sequence token without positional encodings]]", "[[Logarithmic-precision arithmetic]]", "[[Logarithmic depth in the input length]]", "[[Graph connectivity task]]", "[[Padding-token adjacency-matrix encoding]]"]
independent-of: [initialization, objective, algorithm]
uses: ["[[p-precise operation]]"]
architectures: ["[[Transformers]]"]
about: ["[[Depth-to-width tradeoff in transformers]]"]
review: draft
---

There exists a $(17,2,1)$-[[Universal transformer (definition)|universal transformer]] with both causal and unmasked heads, fixed model dimension $m$, and fixed feedforward width $m_{\mathrm{ff}}$ that, when unrolled $\lceil\log_2 N\rceil$ times, solves the [[Graph connectivity task|graph connectivity task]] on directed or undirected graphs over $N$ vertices. The input is given by the [[Padding-token adjacency-matrix encoding]]: the $N\times N$ adjacency matrix as $N^2$ binary tokens, followed by $N^3$ padding tokens, followed by the source and target vertices in unary (Theorem 2). The transformer uses [[Saturated transformer (definition)|averaging-hard attention]], [[Masked pre-norm|masked pre-norm]], no positional encodings except a [[Beginning-of-sequence token without positional encodings|beginning-of-sequence token]], and [[Logarithmic-precision arithmetic|$q$-precise arithmetic]] with $q=c\log N$.

```quote
The input to the transformer is the adjacency matrix $A$ represented using $n^{2}$ tokens from $\{0,1\}$, followed by $n^{3}$ padding tokens $\square$, and finally the source and target nodes $s,t\in\{1,\ldots,n\}$ represented in unary notation using special tokens $a$ and $b$:
[...]
Finally, in layer $2\lceil\log n\rceil+18$, the final token uses a head that attends with query $\langle\phi(s),\phi(t)\rangle$ corresponding to the source and target nodes $s$ and $t$ mentioned in the input; recall that $\phi(s)$ and $\phi(t)$ are available in the residual stream. The keys in the first $n^{2}$ positions $p=in+j$ are, as before, set to $\langle\phi(i),\phi(j)\rangle$, and the values are set to $B_{\lceil\log n\rceil}(i,j)$ retrieved from the residual stream. The head thus attends solely to the position with coordinates $(s,t)$, and retrieves and outputs the value $B_{\lceil\log n\rceil}(s,t)$. This value, as argued earlier, is $1$ if and only if $G$ has a path from $s$ to $t$.
```

> [!notation]
> - $N$ — the number of vertices of the graph; the source writes it `n`.
> - $m_{\mathrm{ff}}$ — the fixed feedforward width; the source writes it `w`.
> - $q$ — the bit precision of the arithmetic; the source writes it `p`.
> - $c$ — the constant such that $q = c\log_2 N$.

## Proof

The source proves Theorem 2 in Appendix D for directed graphs, since an undirected edge is represented by two directed edges. The first $N^2$ tokens store binary predicates for paths of length at most $2^j$ between each pair of vertices, and the $N^3$ padding tokens store ternary predicates for pairs of paths through a middle vertex, with the same doubling index $j$ (Appendix D). A repeated block alternates between updating the ternary and binary predicates for $j=1,\ldots,\lceil\log N\rceil$, using attention over matching coordinate vectors and inequalities computed by the feedforward layers; the final token attends to the position of the source-target pair to read the final binary predicate (Appendix D).

## Remarks

- The depth grows only as $\Theta(\log N)$ while model dimension and feedforward width are fixed constants independent of $N$; this is a uniform construction with parameters shared across repeated layers (Sections 1 and 5).
- Turning the construction around, a fixed-depth transformer of depth $d$ solves connectivity on graphs with at most $2^{(d-20)/2}$ vertices (Corollary 2.1, as stated in the source's Figure 1 discussion and Section 1).
- The theorem uses both causal and unmasked attention heads; the regular-language result of Theorem 1 uses causal masking only (Section 5 and Theorem 1).
