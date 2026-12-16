---
type: assumption
summary: "Masked pretraining uses no stochastic cropping or flipping: ViT-Base inputs are resized and center-cropped deterministically, while CIFAR-10 CNN inputs are scaled and standardized at their original resolution."
axis: algorithm
source: "[[medinamoreira2026hidden]]"
locator: "Section 5, Figure 1 and Appendix H.1"
review: draft
---

During masked pretraining of the ViT-Base on ImageNet-100, each image is resized bicubically so that its shorter side is $256$ and center-cropped to $224\times224$; no stochastic cropping or horizontal flipping is applied. For the CIFAR-10 CNN autoencoder, images are scaled to $[0,1]$ and standardized using channel statistics from the pretraining subset, also without stochastic cropping or flipping.

```quote
All CNN conditions use the same $854{,}563$-parameter autoencoder. Images are scaled to $[0,1]$ and standardized using channel statistics from the pretraining subset. [...] Without stochastic cropping or flipping, images are resized bicubically to shorter side $256$ and center-cropped to $224\times 224$.
```

## Remarks

- This is the condition under which [[medinamoreira2026hidden]] isolates the effect of mask resampling from geometric data augmentation. In the paper's separate augmented condition, random resized crops and horizontal flips are applied.
