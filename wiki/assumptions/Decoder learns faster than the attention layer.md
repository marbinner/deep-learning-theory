---
type: assumption
summary: The decoder layer of the one-layer transformer learns much faster than its self-attention layer, which lets the source treat the attention output as constant while it derives the decoder's gradient dynamics.
axis: algorithm
source: "[[tian2023scan]]"
locator: "Assumption 1 and Section 4"
review: draft
---

The decoder layer learns much faster than the self-attention layer: its learning rate is much larger than the learning rate of the attention layer. The source uses this to treat the attention output, which is the decoder's input, as constant while the decoder's logits move. It derives the gradient dynamics of the decoder rather than setting its logits at their optimum, which it notes cannot be reached in finite steps.

```quote
We consider (a) no positional encoding, (b) The input sequence is long ($T\rightarrow+\infty$) and (c) The decoder layer learns much faster than the self-attention layer (i.e., $\eta_{Y}\gg\eta_{Z}$). [...] Note that the critical point $Y^{*}$ of Eqn. should satisfy that for any given $x_{T+1}=n$, we need $\bm{\alpha}={\bm{e}}_{n}$. But such $Y^{*}$ must contain infinity entries due to the property of the exponential function in $\bm{\alpha}$ and we can not achieve $Y^{*}$ in finite steps.
```

## Remarks

- The source derives the dynamics of the decoder first under this assumption (its Section 4), and then feeds the resulting gradient into the dynamics of the attention logits (its Section 5).
- The assumption is about the ratio of the two learning rates, not about their absolute size. The experiments also vary the ratio and find that it controls the final sparsity of the attention map (Section 6 and Figure 4).