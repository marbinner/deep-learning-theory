---
type: definition
kind: object
family: dataset
summary: "A 100-class image classification subset of ImageNet with 126,689 training and 5,000 validation images at 224 by 224 resolution."
axis: [data, target]
source: "[[medinamoreira2026hidden]]"
locator: "Appendix H.1"
modality: image
task: image classification
examples: 126689
classes: 100
input-size: "224 × 224"
synthetic: no
review: draft
---

**ImageNet-100** is a 100-class image classification dataset derived from ImageNet. [[medinamoreira2026hidden]] uses 126,689 training images and 5,000 validation images across the 100 classes, with images of resolution $224 \times 224$.

```quote
We use ViT-Base/16 on ImageNet-100, with $126{,}689$ training and $5{,}000$ validation images across $100$ classes. Images have resolution $224\times 224$, yielding $196$ patches.
```
