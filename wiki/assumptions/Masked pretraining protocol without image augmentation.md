---
type: assumption
summary: "The masked pretraining protocol uses AdamW without stochastic cropping or flipping: ViT inputs are resized and center-cropped deterministically, while CIFAR-10 CNN inputs are scaled and standardized at their original resolution."
assumes: ["[[AdamW]]", "[[Masked pretraining without stochastic cropping or flipping]]"]
source: "[[medinamoreira2026hidden]]"
locator: "Section 5, Figure 1 and Appendix H.1"
review: draft
---

The masked pretraining protocol optimizes the masked reconstruction objective with [[AdamW]] and applies no stochastic cropping or horizontal flipping; the ViT inputs are resized and center-cropped deterministically, while the CIFAR-10 CNN inputs are scaled and standardized at their original resolution, as in [[Masked pretraining without stochastic cropping or flipping]].

```quote
Images are scaled to $[0,1]$ and standardized using channel statistics from the pretraining subset. [...] For the main CNN sweeps in Figs. 1, 4, 14 and 15, we use AdamW [39] with batch size $512$, learning rate $10^{-3}$, weight decay $10^{-4}$, and gradient norm clipping at $5$. [...] Without stochastic cropping or flipping, images are resized bicubically to shorter side $256$ and center-cropped to $224\times 224$.
```

## Remarks

- This named set collects two conditions on the training algorithm that the source uses together in the masked comparisons of [[medinamoreira2026hidden]]; it has no axis of its own because it only lists conditions.
- The ViT runs use a different AdamW learning rate and schedule from the CNN runs; both use AdamW and no stochastic geometric augmentation.
