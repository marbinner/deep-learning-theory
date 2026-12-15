---
type: assumption
summary: "The model is a single-layer multi-head self-attention preceded by a token-wise linear transformation of the input tokens, with no feed-forward block and no readout beyond the attention output."
axis: architecture
source: "[[hu2025universal]]"
locator: "Section 3, Definition 2.1 and Theorem 3.2"
review: draft
---

The model is a single-layer $J$-head self-attention layer, as [[Multi-head attention]] declares the count of a layer's heads, preceded by a token-wise linear transformation $A$ of the input tokens; the composition $\mathrm{Attn}^{J}\circ A$ maps each input token to the attention layer's output, and the approximation is measured token-wise, with no feed-forward block, no classification token and no readout beyond the attention output. The source's Theorem 3.2 states the model with a token-wise $A$ that replaces the sequence-wise $A$ of its Theorem 3.1, "to align with practical Transformer architectures".

```quote
there exists a single-layer, $H$-head self-attention ${\rm Attn}^{H}$ with a linear transformation $A:\mathbb{R}^{d\times n}\to\mathbb{R}^{(d+n)\times n}$, such that $\mathrm{Attn}^{H}\circ A:\mathbb{R}^{d\times n}\to\mathbb{R}^{d_{o}\times n}$ satisfies [...]

#### Corollary 3.2.1 (Approximation Error) .

The approximation error scales as $O(1/(nH))$.
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `H`, which this wiki gives to the Hessian.
> - $N$ — the number of tokens, one per truncated linear model; the source writes it `n`, which this wiki gives to the number of training examples.
> - $\mathrm{Attn}$ — the self-attention map of a layer, here with $J$ heads; the source writes it `{\rm Attn}`.
> - $A$ — the token-wise linear transformation applied to the input tokens before attention; the source writes it `A`.

## Remarks

- The condition restricts the architecture alone. The target class is restricted separately: the source's Theorem 3.2 approximates the truncated linear models of its Definition 3.2, one per token.
- The model has no feed-forward block, unlike the single-layer transformer of [[Single-layer transformer without layer normalization]], and it approximates to a tolerance rather than computing exactly, unlike the exact Boolean models of [[rajaraman2026head]] and [[viswanathan2026formally]].