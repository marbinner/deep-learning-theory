---
type: assumption
summary: The looped layers of a recursive model are initialized from the pretrained weights by the Stepwise method, and those of a relaxed model by the Average method, with the LoRA modules by SVD.
axis: initialization
source: "[[bae2025]]"
locator: "Section 3.3, caption of Figure 4"
review: draft
---

The looped layers are initialized from the pretrained weights: a recursive model uses the Stepwise method and a relaxed model the Average method for the looped layers, and the layer-wise LoRA modules are initialized by singular value decomposition.

```quote
Recursive models were initialized using the Stepwise method, while relaxed models utilized Average and SVD methods for looped layers and LoRA modules.
```

## Remarks

The condition fixes the initialization of the looped layers and of the LoRA modules; it does not fix the data, the number of loops or the optimizer. The source also describes the Lower method and the details of the three in Section 2.2.
