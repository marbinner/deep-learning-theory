---
type: result
summary: In MAE ViT-L, no massive activation occurs; one feature dimension has uniformly large values at every token instead.
rigor: empirical
provenance: published
source: "[[sun2024massive]]"
locator: "Section 5 and Appendix C.3"
assumes: []
unreported: [data, target, initialization, objective, algorithm]
excludes: ["[[Massive activation]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In the MAE ViT-L vision transformer, the hidden state of the penultimate layer holds no [[massive activation]]: no activation of the state is far larger than the median while being confined to a few token positions. One feature dimension, dimension 927, has uniformly large values at every token instead, which is a single feature of large magnitude rather than an activation at a few positions. The paper's appendix reports the same absence in MAE ViT-B and in DINOv2 ViT-S.

```quote
However, we do not observe massive activations in MAE ViT-L. In this model, a feature dimension (927) exhibits uniformly large values across all tokens.
```

## Method

The paper plots the activation magnitudes of the penultimate hidden state by token position and feature dimension for one input image, and compares the MAE ViT-L model with the CLIP and DINOv2 ViT-L models of the same measurement. The same measurement is repeated on four images in Appendix C.1.

## Remarks

- The contrast with CLIP and DINOv2 is the point of the measurement: in those models the large activations are confined to a few token positions, and in MAE the large values run across all positions of one feature, so the criterion of a massive activation is not met.
- The paper does not say why the MAE model lacks massive activations.
