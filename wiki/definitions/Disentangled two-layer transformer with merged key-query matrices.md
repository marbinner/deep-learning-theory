---
type: definition
kind: object
axis: architecture
summary: Two causal softmax attention layers with one head each and no value matrices, whose outputs are appended to the residual stream instead of added, followed by a linear readout.
source: "[[musat2025emergence]]"
locator: "Section 3.1.2"
architectures: ["[[Transformers]]"]
review: draft
---

The network has two attention layers with one head each. A layer scores pairs of positions with a single trained matrix, which stands for the product of the query and key matrices, applies the softmax with a causal mask, and copies the attended vectors without a value matrix. The copy is **appended** to the vector at the position as new coordinates, not added to it. A linear map reads the prediction off the last position. For items and labels of dimension $d$ and position vectors of dimension $d$ the three matrices have $28d^2$ entries.

```quote
Our transformer has two single-head attention layers followed by a linear layer. For the attention layers, we use a merged key-query matrix and no value/projection matrix. We disentangle the residual stream by directly concatenating the attention output to the existing residual stream:
```

## Remarks

- Appending keeps the outputs of the layers apart. The source says that the model has the same expressivity as an ordinary transformer with a large residual dimension.
- The network has no feed-forward layers and no normalization.
