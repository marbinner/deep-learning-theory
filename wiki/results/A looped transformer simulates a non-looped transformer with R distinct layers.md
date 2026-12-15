---
type: result
summary: "A non-looped transformer with L layers and at most R distinct layers is simulated by a looped transformer looping one layer block L times, with embedding d+R+2, R times the target's MLP width plus O(L), and R times the heads."
rigor: proved
kind: theorem
provenance: published
source: "[[saunshi2025]]"
locator: "Theorem 5.2"
assumes: ["[[Constant-precision state]]", "[[Bounded activation value]]", "[[Causal attention mask]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]", "[[Cost of shared weights across layers]]"]
review: draft
---

Let a non-looped transformer over a finite vocabulary have $L$ layers, embedding size $d$, feed-forward hidden dimension $D_{\mathrm{FF}}$, $J$ attention heads of hidden dimension $D_{\mathrm{ATTN}}$, at most $\rho$ distinct transformer layers and bounded activation values, and run under [[Constant-precision state]] and [[Causal attention mask]]. Then there is a looped transformer that works on the same vocabulary plus a dummy token `#` and loops a one-layer transformer block $L$ times, with embedding size $d + \rho + 2$, feed-forward hidden dimension $\rho D_{\mathrm{FF}} + O(L)$ and $\rho J$ attention heads of hidden dimension $D_{\mathrm{ATTN}}$, such that on the input with the dummy token prepended, the two models give the same probability distribution over tokens for every input string over the vocabulary.

> [!notation]
> - $\rho$ — the number of distinct transformer layers of the non-looped model; the source writes it `R`.
> - $J$ — the number of attention heads of each layer; the source writes it `H`.
> - $D_{\mathrm{FF}}$ — the hidden dimension of the feed-forward network; the source writes it `d_{\mathsf{FF}}` and, in the conclusion of the theorem, `h_{\mathsf{FF}}`.
> - $D_{\mathrm{ATTN}}$ — the hidden dimension of one attention head; the source writes it `d_{\mathsf{ATTN}}`.

```quote
Theorem 5.2. For any transformer $p_{\theta}$ with $L$ layers, $d$ embedding size, $d_{\mathsf{FF}}$ hidden dimension for MLP, $H$ attention heads with $d_{\mathsf{ATTN}}$ hidden dimension, at most $R$ distinct transformer layers and bounded activation value, there is a looped transformer $p_{\theta^{\prime},L}$ working on the same vocabulary $\mathcal{V}$ plus a dummy token $\#$,
which loops a 1-layer transformer block for $L$ times, with $d+R+2$ embedding size, $Rh_{\mathsf{FF}}+O(L)$ hidden dimension for MLP, $RH$ attention heads with $d_{\mathsf{ATTN}}$ hidden dimension, such that for any string $v_{1},\ldots,v_{n}\in\mathcal{V}$, $p_{\theta}(v_{1},\ldots,v_{n})=p_{\theta^{\prime},L}(\#,v_{1},\ldots,v_{n})$.
```

## Proof

The source proves the theorem in Appendix B.2.1 by construction. The looped transformer's state concatenates the original $d$-dimensional embedding with a vector whose zero coordinate marks which of the $\rho$ distinct layer types is active at depth $l$, a depth counter, and an indicator of the dummy token at position $0$. The MLP concatenates the $\rho$ distinct MLP blocks in its hidden dimension and uses a control constant larger than the maximum pre-activation to deactivate the blocks other than the active layer type. Each of the $\rho J$ attention heads of the $l$-th loop is assigned a key and query that deactivate every layer type except the active one; an inactive head attends completely to the dummy token, whose value is zero. Prepending the dummy token with token embedding zero therefore lets the single shared block reproduce each distinct layer in turn, over $L$ loops.

## Remarks

- The source writes the number of heads `H`, the number of distinct layers `R`, the feed-forward hidden dimension `d_{\mathsf{FF}}` (called `h_{\mathsf{FF}}` in the conclusion of the theorem), the attention hidden dimension `d_{\mathsf{ATTN}}` and the input length `n`; this note translates the first four into $\rho$, $J$, $D_{\mathrm{FF}}$ and $D_{\mathrm{ATTN}}$ so that $\mathcal{V}$ and $n$ keep the meanings the wiki gives them.
- The source's sentence before the theorem describes it as simulating a non-looped transformer with repeated layers with fewer parameters and the same depth; the theorem itself states the resource counts above. For an unshared model, $\rho = L$, so the construction has $L$ times the target's MLP width plus $O(L)$, $L$ times the target's heads, and embedding $d + L + 2$.
- The theorem is stated for a transformer of the source's decoder-only formalism, which applies a causal mask to self-attention and rounds every operation to a fixed-point number of constant precision (Section 5.1 and Appendix B.1); the conditions [[Causal attention mask]] and [[Constant-precision state]] record those parts of its setting. It also assumes bounded activation values, recorded as [[Bounded activation value]].
- The construction is explicit weights, not a training procedure: it says what some parameters compute, not what training finds. The source uses it to solve the $p$-hop problem with a constant-layer transformer looped $\lfloor\log_2 p\rfloor + 2$ times (Corollary 5.3).
