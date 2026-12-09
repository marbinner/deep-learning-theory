---
type: assumption
summary: The network has twice as many layers as the target network that it is to approximate.
axis: regime
source: "[[malach2020proving]]"
locator: "Section 2 and Theorem 2.1"
review: draft
---

The network has twice as many layers as the target network: depth $2L$ for a target of depth $L$.

```quote
Our main theorem in this section shows that for every target network of depth $l$ with bounded weights, a random network of depth $2l$ and polynomial width contains with high probability a subnetwork that approximates the target network:
```

## Remarks

The factor two comes from the construction: the source approximates one ReLU unit of the target by a pruned network of two layers.
