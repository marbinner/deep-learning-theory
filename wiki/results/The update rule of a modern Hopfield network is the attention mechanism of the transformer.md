---
type: result
summary: The update rule of a modern Hopfield network, with the stored patterns and the state mapped through key and query matrices and the inverse temperature set to $1/\sqrt{d_{\text{key}}}$, is exactly the attention mechanism of the transformer.
rigor: proved
kind: theorem
provenance: published
source: "[[ramsauer2020hopfield]]"
locator: "Section 2 and Appendix A.4"
assumes: ["[[Modern Hopfield update]]"]
independent-of: [data, target, initialization, objective]
models: ["[[Hopfield network]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Let a modern Hopfield network store $N$ patterns $y_1, \dots, y_N$ that are mapped to a Hopfield space of dimension $d_{\text{key}}$ by the key matrix `W_K`, and let a state pattern $r$ be mapped by the query matrix `W_Q`, with the result multiplied by the value matrix `W_V`. Writing $C = Y\,\texttt{W\_K}$, $Q = U\,\texttt{W\_Q}$ and $V = Y\,\texttt{W\_K}\,\texttt{W\_V}$, and setting $\beta = 1/\sqrt{d_{\text{key}}}$, the update of the modern Hopfield network multiplied by `W_V` is

$$Z = \mathrm{softmax}\!\left( \frac{1}{\sqrt{d_{\text{key}}}} Q C^\top \right) V = \mathrm{softmax}\!\left( \beta\, U\, \texttt{W\_Q}\, \texttt{W\_K}^\top Y^\top \right) Y\, \texttt{W\_K}\, \texttt{W\_V} ,$$

and the left-hand side is the attention of the transformer: the weights are the softmax of the scaled dot products of the queries with the keys, and the output is the weighted sum of the values. In self-attention $U = Y$, and `W_K W_V` is replaced by `W_V`.

> [!notation]
> - $N$ — the number of stored patterns of a modern Hopfield network used as an attention layer: the number of keys and of values.
> - $d_{\text{key}}$ — the dimension of the associative space of a modern Hopfield network used as an attention layer: the dimension to which the stored patterns and the state are mapped by the key and query matrices. The source writes `d_k`.
> - $Y$ — the matrix of the stored patterns of a modern Hopfield network used as an attention layer: row $i$ is the stored pattern $y_i$.
> - $U$ — the matrix of the state patterns of a modern Hopfield network used as an attention layer: row $i$ is the state pattern $r_i$; in self-attention $U = Y$. The source writes `R`.
> - $C$ — the matrix of the keys of the attention layer: $C = Y\,\texttt{W\_K}$, the stored patterns mapped by the key matrix. The source writes `K`.
> - $Q$ — the matrix of the queries of the attention layer: $Q = U\,\texttt{W\_Q}$, the state patterns mapped by the query matrix.
> - $V$ — the matrix of the values of the attention layer: $V = Y\,\texttt{W\_K}\,\texttt{W\_V}$, the stored patterns mapped by the key and value matrices.
> - $Z$ — the output of the attention layer: the update of the modern Hopfield network multiplied by the value matrix.
> - $r$ — a state pattern of a modern Hopfield network used as an attention layer: a continuous vector mapped by the query matrix. The source writes `r_i` for its $i$th.
> - $\xi$ — the state of a modern Hopfield network: the query pattern presented to the network, a continuous vector.
> - $q$ — a query of the attention layer: the state pattern mapped by the query matrix, whose dot products with the keys form the scores.
> - $E$ — the energy of a network: the function that the dynamics of the states decreases. Here $E(\xi) = -\mathrm{lse}(\beta, X^\top \xi) + \frac{1}{2}\xi^\top \xi$, up to the additive constants of the source's energy.

The key matrix `W_K`, the query matrix `W_Q` and the value matrix `W_V` are written as code, as in [[Scaled dot-product attention]], because `W` with a subscript names a layer weight throughout the wiki.

```quote
The Hopfield network update rule is the attention mechanism used in transformer and BERT models [...] We set $\bm{x}_{i}=\bm{W}_{K}^{T}\bm{y}_{i}$, $\bm{\xi}_{i}=\bm{W}_{Q}^{T}\bm{r}_{i}$, and multiply the result of our update rule with $\bm{W}_{V}$. [...] If $\beta=1/\sqrt{d_{k}}$ and $\mathrm{softmax}\in\mathbb{R}^{N}$ is changed to a row vector, we obtain for the update rule Eq. (3) multiplied by $\bm{W}_{V}$: $Z\ =\ \mathrm{softmax}\left(1/\sqrt{d_{k}}\ \bm{Q}\ \bm{K}^{T}\right)\ \bm{V}\ =\ \mathrm{softmax}\left(\beta\ \bm{R}\ \bm{W}_{\bm{Q}}\ \bm{W}_{\bm{K}}^{T}\bm{Y}^{T}\right)\ \bm{Y}\ \bm{W}_{\bm{K}}\bm{W}_{\bm{V}}\ .$ [...] The left part of Eq. (10) is the transformer attention. In the transformer self-attention $\bm{R}=\bm{Y}$, and $\bm{W}_{\bm{K}}\bm{W}_{\bm{V}}$ replaced by just $\bm{W}_{\bm{V}}$.
```

## Proof

By substitution, in [[ramsauer2020hopfield]], Section 2 and Appendix A.4: the update of the modern Hopfield network is a softmax-weighted sum of the stored patterns, and mapping the patterns through `W_K` and `W_Q` and multiplying by `W_V` turns the scores $\xi^\top x_i$ into the scaled dot products of the queries with the keys at $\beta = 1/\sqrt{d_{\text{key}}}$.

## Remarks

- The equivalence is an algebraic identity between the update rule and the attention of the transformer; it says nothing about trained transformers beyond what the identity gives, and the source uses it to characterize the heads of BERT-style models as metastable states of the network ([[The attention heads of BERT models operate in metastable states of the modern Hopfield network]]).
- The source gives the right-hand side of the identity as the starting point of its Hopfield layers, which keep the attention and add further functionality: a memory filled with the training data, a pooling over stored patterns, and a layer for set-to-set association ([[ramsauer2020hopfield]], Section 3).
- The energy that the update descends, $E(\xi) = -\mathrm{lse}(\beta, X^\top \xi) + \frac{1}{2}\xi^\top \xi$, is the log-sum-exp energy of [[ramsauer2020hopfield]] up to its additive constants, which do not change the update; [[krotov2021large]] derive the same energy as the zero-temperature limit of the modern Hopfield network limit of their dense associative memory, up to additive constants.