---
type: result
summary: In CLIP ViT-L and DINOv2 ViT-L, fewer than four hidden-state activations are massive, in fixed feature dimensions but at patch tokens that vary with the image.
rigor: empirical
provenance: published
source: "[[sun2024massive]]"
locator: "Section 5 and Appendices C.1 and C.3"
assumes: []
unreported: [data, target, initialization, objective, algorithm]
shows: ["[[Massive activation]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In the [[CLIP ViT-L-14|CLIP ViT-L]] and DINOv2 ViT-L vision transformers, the hidden state of the penultimate layer holds fewer than four [[massive activation]]s, in a few fixed feature dimensions. Unlike in language models, the token positions of these activations vary from image to image: they fall on patch tokens that change with the input. In DINOv2 ViT-L they are observed in the later stages of the model and are absent in the output of the last layer.

```quote
We find that massive activations exist in CLIP and DINOv2 ViT-L, where we highlight the corresponding sequence dimensions. In these two models, there are extremely few activations (fewer than four) with significantly larger magnitudes than others. In addition, these activations are located in specific feature dimensions and appear in random patch tokens.
```

## Method

The paper takes the penultimate hidden state for one input image and plots the activation magnitudes by token position and feature dimension, for the ViT-L models of CLIP, DINOv2 and MAE, and repeats it on four images in Appendix C.1. The layer-level profile is averaged over 1,000 images (Figure 12).

## Remarks

- The paper reports the same bias behaviour in a vision transformer as in the language models: setting the two largest massive activations of CLIP ViT-L to zero at layer 13 lowers the ImageNet accuracy from 75.5% to 59.8%, while setting them to their means leaves it at 75.5% (Table 4).
- The statement is about two released checkpoints of one size each, not about vision transformers in general.
