---
type: result
summary: In a cross-model comparison, the lower half of the 60 ResNet layers matches about the lowest quarter of the transformer layers, and the final third of the transformer layers is less similar to all of them than the rest are.
rigor: empirical
provenance: published
source: "[[raghu2021vision]]"
locator: "Section 4, Figure 2"
assumes: ["[[JFT-300M]]"]
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Representational similarity]]"]
quantity: ["[[Centered kernel alignment (definition)]]"]
review: draft
---

Computing the [[Centered kernel alignment (definition)|centered kernel alignment]] between every layer of a vision transformer and every layer of a ResNet, both pretrained on [[JFT-300M]], gives a rectangular heatmap. The lower half of the 60 ResNet layers is similar to about the lowest quarter of the transformer layers, and the top half of the ResNet is similar to about the next third of the transformer layers. The final third of the transformer layers is less similar to all the ResNet layers than the rest are. Many more ResNet layers are therefore needed to compute representations similar to those of a few of the lowest transformer layers.

```quote
We observe (Figure 2) that the lower half of 60 ResNet layers are similar to approximately the lowest quarter of ViT layers. In particular, many more lower layers in the ResNet are needed to compute similar representations to the lower layers of ViT. The top half of the ResNet is approximately similar to the next third of the ViT layers. The final third of ViT layers is less similar to all ResNet layers, likely because this set of layers mainly manipulates the CLS token representation, further studied in Section 6.
```

## Method

The comparison is between all layers of a transformer and all layers of a ResNet, for two transformer models, with the CKA computed on images of JFT-300M that the models did not see during training. The counts are those of the source's own description of its heatmap. The source reports neither the distribution of the initializations, nor the training loss, nor the optimizer of the pretraining, so those parts of the setup are not conditions here.

## Remarks

- The source suggests that the last third of the transformer layers is less similar to the ResNet layers because it mainly manipulates the class token ([[raghu2021vision]], Section 4 and Section 6).
- The comparison is between two model families that also differ in depth and in width, so the heatmap is of the architectures as they were trained.
