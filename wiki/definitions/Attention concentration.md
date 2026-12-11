---
type: definition
kind: property
summary: The property of an attention map that puts most of its weight on few positions, measured by a low attention entropy; its pathological extreme is attention entropy collapse.
source: "[[zhai2023stabilizing]]"
locator: "Abstract and Section 3.1"
uses: ["[[Attention entropy]]"]
review: draft
---

The attention of a layer is **concentrated** when its attention map puts most of the weight of each query on few positions, so that the [[attention entropy]] of the layer is low. **Attention entropy collapse** is the pathological case in which the attention entropy falls to near zero, so that a query attends almost entirely to one position; the source calls this collapse and identifies it with highly concentrated attention scores.

```quote
We denote the pathologically low attention entropy, corresponding to highly concentrated attention scores, as entropy collapse.
```

## Remarks

- Concentration is a matter of degree: the entropy falls continuously as the weight moves onto fewer keys, and the source does not give a threshold below which entropy becomes collapse.
- The property says nothing about which positions receive the weight. A head may concentrate on an informative token, or on a fixed token such as the first one of the sequence; the measurements of the [[attention entropy]] alone do not distinguish the two.