---
type: assumption
summary: The transformer self-attention heads have embedding dimension three and no bound is placed on their weight norms.
axis: architecture
source: "[[edelman2022inductive]]"
locator: "Proposition 4.4"
uses: ["[[Transformer self-attention head]]"]
review: draft
---

The embedding dimension is $d=3$, and the hidden dimension of the self-attention head is $m=3$. The class ranges over all value matrices $P\in\mathbb{R}^{3\times 3}$ and all combined query-key matrices $M\in\mathbb{R}^{3\times 3}$, with no bound on their norms.

```quote
When the embedding dimension is $d=3$, the class

$$\mathcal{F}_{{\mathsf{tf}\text{-}\mathsf{head}\text{-}\mathsf{unbounded}}}:=\{X\mapsto f_{\mathsf{tf{\text{-}head}}}(X;W_{V},W_{QK}):W_{V},W_{QK}\in\mathbb{R}^{d\times d}\}$$

of Transformer self-attention heads with unbounded norm has pseudo-dimension $\geq\lfloor\log T\rfloor$.
```

> [!notation]

## Remarks

- The source writes the context length as $T$ and the embedding dimension as $d$; the class uses value and query-key matrices in $\mathbb{R}^{d\times d}$ with $d=3$ and no norm bounds. This note writes those matrices as $P$ and $M$, as in [[Transformer self-attention head]].
- The proof uses an activation with a separating threshold as stated in [[Activation separates values around one half]]; that condition is not printed in the statement of the source's proposition, so this note states the result under the condition its proof uses.
- The class contains a restricted subclass with a fixed query vector and a value matrix of rank one, and that subclass already has the stated pseudo-dimension.
