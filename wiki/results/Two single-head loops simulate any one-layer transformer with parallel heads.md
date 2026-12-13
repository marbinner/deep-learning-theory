---
type: result
summary: "Under general per-token embeddings, every one-layer transformer with any number of heads is simulated by two single-head loops of one shared block; the inclusion is strict, since two loops compute Parity."
rigor: proved
kind: theorem
provenance: published
source: "[[xie2026expressivity]]"
locator: "Theorem 2, with Corollary 1"
assumes: ["[[Exact-arithmetic transformer layer]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

Let the one-layer transformer have $J$ heads and run under general per-token embeddings, which need not decompose additively into a token part and a position part. Then two single-head loops of one shared block simulate it: every language family that the one-layer transformer computes, two loops of a single-head looped transformer compute, and the inclusion is strict, because two single-head loops compute Parity under purely additive length-independent positional encodings of growth $O(\log i)$, which no one-layer transformer computes ([[xie2026expressivity]], Theorem 3 and Corollary 1, from the one-layer Parity lower bound of Kozachinskiy et al. 2026). The source writes the number of heads `H` and the input length `n`; this note writes them $J$ and $s$, as in [[A looped transformer composes n group elements in logarithmic depth]] and [[A nine-layer looped transformer runs SUBLEQ programs]].

```quote
Theorem 2. Under general per-token embeddings, ${\color[rgb]{0,0.3516,0.6133}\textup{{TF}}}(1,H)\subseteq{\color[rgb]{0,0.3516,0.6133}\textup{{LT}}}(2,1)$ for every $H\geq 1$. [...] Corollary 1. Under general per-token embeddings, ${\color[rgb]{0,0.3516,0.6133}\textup{{TF}}}(1,H)\subsetneq{\color[rgb]{0,0.3516,0.6133}\textup{{LT}}}(2,1)$ for every $H\geq 1$.
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `H`.
> - $s$ — the length of the input sequence, as in [[A nine-layer looped transformer runs SUBLEQ programs]], since the wiki reserves $n$ for the number of training examples.
> - $\mathrm{FLT}$, $\mathrm{LT}$, $\mathrm{TF}$ — the classes of frozen-KV looped, standard-looped and unshared transformers, written `FLT(T,H,d)`, `LT(T,H,d)` and `TF(T,H,d)` in the source; this note writes the letters upright. The width is the wiki's $d$, the input dimension.

## Proof

The source proves Theorem 2 in Appendix E.3. For lengths $s\geq 2J$, the first $2J$ positions specialize to head–bit pairs: in loop 1 each of them simulates one head of the target, assuming its last input bit is the given bit, in parallel and writes its output into the refreshed context state; in loop 2 the last position aggregates the $J$ refreshed states that match its own bit and applies the target MLP. The finitely many short inputs use a fixed lookup branch within the same constant-width weights. Strictness is Corollary 1: the inclusion is Theorem 2, and Theorem 3 puts Parity — which the one-layer Parity lower bound of Kozachinskiy et al. 2026 puts outside every one-layer transformer — inside $\mathrm{LT}(2,1)$.

## Remarks

- The theorem trades loops for parallel heads: the number of heads of the target does not enter the number of loops or of heads, which are always two single-head loops of one shared block; the cost moves to the width, which grows with the number of heads $J$ — the construction's registers have width $O(Jd+2^{2J})$, and the $2J$ worker positions of loop 1 simulate the $J$ heads in parallel — and stays fixed in the input length: the width $O(Jd+2^{2J})$ does not grow with $s$, and the lookup branch that handles the finitely many short inputs fits within the same widths.
- The setting is general per-token embeddings, the least restrictive of the three positional-encoding regimes of the source's Section 2.1; under purely additive length-independent encodings the two-loop Parity construction of Theorem 3 still holds, and under length-dependent ones Parity is computed even by attention-only loops and by loops with uniform attention (Proposition 2 of the source).
- The result is about depth, not about parameters: it says what some parameters compute, not what training finds. The source verifies the construction at $100\%$ exact accuracy in code (Section 5.3).
- The theorem holds in exact real arithmetic without LayerNorm, the condition [[Exact-arithmetic transformer layer]] records, with bidirectional attention; the source's Limitations section says causal masking is not covered.
- The source relates the construction to the clock routing of Section 3.1 and to [[saunshi2025]], which assigns separate heads to each layer; this source folds the heads into two loops of one head instead.