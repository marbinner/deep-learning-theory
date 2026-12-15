---
type: definition
kind: object
summary: "A transformer with L layers, J heads, width m, q-bit finite-precision state, and a shared cache of at most s tokens per layer chosen from the preceding representations."
axis: architecture
source: "[[wang2026cache]]"
locator: "Definition 2.1"
architectures: ["[[Transformers]]"]
review: draft
---

An **$(L,J,m,q,s)$-cache-restricted transformer** is a [[Transformers|transformer]] with $L$ layers, $J$ heads, width $m$, $q$-bit precision and a shared cache of at most $s$ tokens per layer, operating on a finite sequence of tokens. Every weight entry and every intermediate activation entering a later layer — queries, keys, values, attention-output vectors and token representations — lies in a finite set $\mathcal{Q}_{q}$ of at most $2^{q}$ values per coordinate. The softmax attention weights themselves may be computed in continuous arithmetic, but each attention output vector is rounded to $\mathcal{Q}_{q}^{m}$ before the residual connection. At layer $l$, attention is restricted to a subset $\mathcal{S}^{(l)}$ of at most $s$ token positions chosen by a deterministic controller $C_{l}$ from the layer-$(l{-}1)$ representations. Token positions outside $\mathcal{S}^{(l)}$ are inaccessible at layer $l$: their key-value pairs are deleted and contribute exactly zero to attention. A token position $j$ whose query attends to no keys is carried forward unchanged, $u_j^{(l)}=u_j^{(l-1)}$. Element-wise MLPs are unrestricted in computation, but their outputs are quantized to $\mathcal{Q}_{q}$ coordinatewise before the next layer. The source writes the number of heads `H`, the attention dimension `m` (the wiki's width $m$), the precision bits `p` (this note writes $q$, since the wiki reserves $p$ for trainable parameters) and the number of input tokens `N`.

```quote
An $(L,H,m,p,s)$-Cache-Transformer operates on $N$ tokens under $p$-bit arithmetic: every weight entry, every intermediate activation entering a subsequent layer’s input (queries, keys, values, attention-output vectors, and token representations) is drawn from a finite set $\mathcal{Q}_{p}$ of cardinality at most $2^{p}$ per coordinate. [...] At each layer $\ell\geq 1$, attention is restricted to a shared subset $S^{(\ell)}\subseteq[N]$ with $|S^{(\ell)}|\leq s$. Tokens outside $S^{(\ell)}$ are strictly inaccessible at layer $\ell$: their key–value pairs are deleted and contribute exactly zero to attention. The subset $S^{(\ell)}$ is chosen by a deterministic function $C_{\ell}$ of all layer-$(\ell-1)$ representations.
```

> [!notation]
> - $J$ — the number of attention heads; the source writes it `H`.
> - $q$ — the number of bits per coordinate of the finite state; the source writes it `p`, and the wiki reserves $p$ for trainable parameters.
> - $s$ — the maximum number of token positions in the shared cache at each layer; the source writes it `s`.
> - $\mathcal{Q}_{q}$ — the finite set of at most $2^{q}$ values from which each coordinate of the state is drawn.
> - $\mathcal{S}^{(l)}$ — the shared subset of at most $s$ token positions attended to at layer $l$; the source writes it $S^{(\ell)}$.
> - $C_{l}$ — the deterministic cache controller that selects $\mathcal{S}^{(l)}$ from the layer-$(l{-}1)$ representations; the source writes it $C_{\ell}$.
> - $u_j^{(l)}$ — the layer-$l$ representation of token position $j$; the source writes it $X^{(\ell)}_j$.

## Remarks

- The cache is hard: tokens outside $\mathcal{S}^{(l)}$ are deleted and contribute zero, not merely attenuated. The source's Remark 2.2 says the finite-precision model covers standard float formats and that its bounds do not apply to soft compression such as value quantization or token merging.
- The source's Remark 2.3 notes that if each head has its own cache of size at most `s_h`, only the total capacity across the heads matters, because the query sees the union of the head caches; Definition 2.1 states the shared-cache case.
- The definition fixes the architecture in which the cache size $s$ and the precision $q$ are both bounded, which is the setup of the open problem [[Depth and precision in attention]].
