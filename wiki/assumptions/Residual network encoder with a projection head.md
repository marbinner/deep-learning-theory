---
type: assumption
summary: "The encoder is a residual network followed by a two-layer projection head, with ResNet-50 by default and ResNet-18 in the MultiDigits experiment."
axis: architecture
source: "[[chen2021intriguing]]"
locator: "Section 4.2, Section 4.3 and Appendix A.1"
architectures: ["[[Convolutional networks]]"]
review: draft
---

The encoder is a residual network followed by a two-layer projection head after its average pooling layer. The default is ResNet-50; ResNet-18 is used in the MultiDigits pretraining experiments.

```quote
By default, we use ResNet-50 [39] and a 2-layer projection head [13, 14] after the ResNet’s average pooling layer.
[...]
We first pretrain a ResNet-18 with SimCLR or supervised learning with the same augmentation policy (random cropping and resize) and batch size of 1024.
```

## Remarks

The source also compares a supervised ResNet-50 baseline on DigitOnImageNet and supervised ResNet-18 on MultiDigits; the result about feature suppression is for the contrastive (SimCLR) models.
