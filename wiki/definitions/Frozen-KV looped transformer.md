---
type: definition
kind: object
summary: "A looped transformer that computes the keys and values of the context once from the input embeddings and then iterates only the query state against them, with attention linear in the input length."
axis: architecture
source: "[[xie2026expressivity]]"
locator: "Definition 3"
architectures: ["[[Transformers]]"]
review: draft
---

A **frozen-KV looped transformer** is a looped transformer that computes the keys and values of the context once, from the initial input embeddings, and caches them; every loop then updates only the state of the query token against that fixed context, and the answer is read from the state of the last position after the last loop. With $T$ loops, $J$ heads and width $d$, the source writes the class $\mathrm{FLT}(T,J,d)$; because the cache is computed once, attention takes $O(s)$ operations per loop and $O(Ts)$ in total, against $O(Ts^{2})$ for [[Looped transformers|standard looping]], which refreshes every context state at every loop. The source writes the query state as `q` in its layer $L_\theta$; this note keeps the source's `q` as code where it quotes it.

```quote
Starting from ${\color[rgb]{0.418,0.2656,0.0664}\mathbf{q}}^{(0)}\mathrel{\mathop{:}}={\color[rgb]{0.418,0.2656,0.0664}\bm{\alpha}}_{n}^{(0)}$, a frozen-KV looped Transformer in ${\color[rgb]{0,0.3516,0.6133}\textup{{FLT}}}(T,H,d)$ fixes the context argument to the initial embeddings ${\color[rgb]{0.418,0.2656,0.0664}\bm{\alpha}}^{(0)}$ and iterates only the query state for $t=1,\dots,T$ [...] are computed and cached once from ${\color[rgb]{0.418,0.2656,0.0664}\bm{\alpha}}^{(0)}$, attention takes $O(n)$ operations per loop ($O(Tn)$ total) using a single KV cache across all $T$ loops.
```

> [!notation]
> - $s$ — the length of the input sequence, as in [[A nine-layer looped transformer runs SUBLEQ programs]], since the wiki reserves $n$ for the number of training examples; the source writes it `n`.
> - $J$ — the number of heads of the layer; the source writes it `H`.
> - $T$ — the number of loops, as in [[A looped transformer composes n group elements in logarithmic depth]].
> - $\mathrm{FLT}$, $\mathrm{LT}$, $\mathrm{TF}$ — the classes of frozen-KV looped, standard-looped and unshared transformers, written `FLT(T,H,d)`, `LT(T,H,d)` and `TF(T,H,d)` in the source; this note writes the letters upright. The width is the wiki's $d$, the input dimension.

## Remarks

- The definition is the source's Definition 3, one of the two weight-shared looped architectures it compares with the standard looped transformer; the two agree at one loop, $\mathrm{LT}(1,J,d)=\mathrm{FLT}(1,J,d)=\mathrm{TF}(1,J,d)$ (Section 2.2, "Model-class notation").
- The cache is the one a deployed transformer keeps: keys and values computed once and reused. What the definition adds is that every loop reads that one cache, so no loop writes a new context state; the source's experiments train exactly this model (Section 5.1).
- The cost claim is in the source's words: $O(s)$ attention operations per loop and $O(Ts)$ total, against $O(Ts^{2})$ for standard looping, which recomputes every context key and value at every loop (Definition 2 and the paragraph after it).
- The source's lower bounds on this class are stated for the finite-precision realizations, the condition [[Finite-precision state with order-independent softmax sums]] records; the class itself is defined in exact real arithmetic like the layer of [[Exact-arithmetic transformer layer]].