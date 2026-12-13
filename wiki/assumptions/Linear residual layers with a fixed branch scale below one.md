---
type: assumption
summary: Every layer of a linear network of one width adds to its input a weight matrix times the input, scaled by a constant between zero and one that does not depend on the depth.
axis: architecture
source: "[[daneshmand2020batch]]"
locator: "Section 3.2, Equation 6 and Lemma 3"
review: draft
---

The network is linear, with square $m \times m$ layers of residual form: layer $l$ maps its input $h$ to $(I + \gamma W^{(l)})\, h$. The scale $\gamma$ of the residual branch is a constant in $(0, 1)$, the same at every depth. The network of depth $L$ computes the product $P_L = (I + \gamma W^{(L)}) \cdots (I + \gamma W^{(1)})$.

> [!notation]
> - $\gamma$ — the scale of the residual branch.
> - $P_L$ — the linear map computed by the first $L$ residual layers.
> - $h$ — the input of a layer.

```quote
In the following, we extend this result to products of random matrices with a residual branch that is obtained by adding the identity matrices.
```

## Remarks

- The source writes the width as `d` and the product as `B_ℓ`; this wiki keeps $B$ for the batch size. Its Lemma 3 asks for `γ ∈ (0, 1)`.
- A scale that shrinks with the depth, such as $\gamma$ of order $1/L$, is outside the condition. The source notes that such a down-scaling is the one way for residual connections alone to avoid the collapse of the rank.
