---
type: result
summary: Finetuning ImageNet-pretrained EfficientNet-b7 and EfficientNet-L2 with sharpness-aware minimization lowers the top-1 test error on every downstream dataset of the source, and reaches new state-of-the-art scores on several.
rigor: empirical
provenance: published
source: "[[foret2021sharpness]]"
locator: "Section 3.2 and Table 3"
about: ["[[Sharpness-aware minimization]]"]
assumes: ["[[Sharpness-aware minimization (definition)]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [target, objective, regime]
review: draft
---

EfficientNet-b7, pretrained on ImageNet, and EfficientNet-L2, pretrained on ImageNet and on unlabeled JFT data, are finetuned on each downstream dataset of Table 3 — FGVC Aircraft, Flowers, Oxford IIIT Pets, Stanford Cars, CIFAR-10, CIFAR-100, Birdsnap, Food101 and ImageNet itself — with and without [[Sharpness-aware minimization (definition)|sharpness-aware minimization]], starting from the public checkpoints the source names. Sharpness-aware minimization lowers the top-1 test error relative to finetuning without it on every dataset and with both backbones, and in many cases yields what the paper writes as novel state-of-the-art results, including 0.30% error on CIFAR-10, 3.92% on CIFAR-100 and 11.39% on ImageNet finetuning with EfficientNet-L2.

```quote
As seen in Table 3, SAM uniformly improves performance relative to finetuning without SAM. Furthermore, in many cases, SAM yields novel state-of-the-art performance, including 0.30% error on CIFAR-10, 3.92% error on CIFAR-100, and 11.39% error on ImageNet.
```

## Method

Each number is the mean and the 95% confidence interval of the top-1 test error over five independent runs. The models start from the publicly available EfficientNet checkpoints; the last dense layer changes size to the new number of classes and is randomly initialized, except on ImageNet, where the checkpoint's own last layer is used. All models are trained with weight decay $10^{-5}$, cosine learning-rate decay and stochastic gradient descent with momentum 0.9, with a learning rate of 0.016 for 5,000 steps rather than the 20,000 of the prior work, because the batch size of 1,024 is larger; for EfficientNet-L2 the batch size is 512 to save memory, the number of training steps is adjusted accordingly, and the learning rate is scaled down to 0.008. On CIFAR the augmentation is the [[AutoAugment]] policy of the earlier experiments; on ImageNet the preprocessing of those experiments and no data augmentation on the other datasets. On ImageNet both models are trained for 10 epochs at a learning rate of 0.1 and radius $\rho = 0.05$. The batch-normalization statistics of the checkpoint are frozen and used at training time. The source does not say how the radius of the "+ SAM (optimal)" column of Table 10 was chosen; it reports in Appendix C.3 that the scores at the untuned default $\rho = 0.05$ stay close to them.

## Remarks

- The finding covers the two EfficientNet backbones and the nine downstream datasets of the source; the paper does not test other backbones.
- The comparison changes only the optimizer setting; the paper does not prove that lower loss sharpness causes the improvement.
- On some datasets the previous state of the art is lower than the sharpness-aware score; the paper's claim of a novel state of the art is the best of the numbers it reports, which mix its own runs with scores quoted from prior work.
