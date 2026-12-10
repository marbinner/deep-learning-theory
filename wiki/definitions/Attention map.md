---
type: definition
kind: object
summary: The matrix of attention weights of one attention layer, whose entry is the weight that a query puts on a key and whose rows sum to one.
axis: architecture
source: "[[zhai2023stabilizing]]"
locator: "Section 3.1"
uses: ["[[Scaled dot-product attention]]"]
review: draft
---

The **attention map** of an attention layer is the matrix $A$ of weights that the layer's row-wise softmax assigns to the keys. Row $i$ is the distribution over the $n_{\text{key}}$ keys of query $i$: the entry $A_{ij}$ is the weight that query $i$ puts on key $j$, and every row sums to one. The output of the layer is $AV$.

```quote
A simple attention layer then computes $\text{Att}(X)=AXW_{V}$ where $A=\psi(a),a=XW_{K}W_{Q}^{\top}X^{\top}$ and $\psi$ is the row-wise softmax function.
```

> [!notation]
> - $A$ — the attention map of the layer: the row-stochastic matrix of its attention weights.

## Remarks

- The source writes the input sequence as `X` and the softmax map as `psi`, and omits the $1/\sqrt{d_{\text{key}}}$ factor of [[Scaled dot-product attention]]; the factor only rescales the logits.
- The [[attention entropy]] of the layer is a function of this matrix: the entropy of each of its rows.