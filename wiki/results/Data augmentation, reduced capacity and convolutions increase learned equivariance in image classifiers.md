---
type: result
summary: On CIFAR-10 and ImageNet, random crops or RandAugment, a smaller channel count, and convolutional rather than transformer architectures increase the equivariance learned in intermediate features.
rigor: empirical
provenance: published
source: "[[bruintjes2023affects]]"
locator: "Sections 4.4 to 4.6, Figures 6 and 7"
assumes: ["[[CIFAR-10]]", "[[ImageNet]]", "[[Stochastic gradient descent with momentum]]"]
models: []
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
unreported: [initialization, objective, regime]
quantity: ["[[Learned equivariance of a feature map]]"]
about: ["[[Learned equivariance]]"]
review: draft
---

Measure the [[Learned equivariance of a feature map|learned equivariance]] of the intermediate features of image classifiers, and compare it across training and architecture choices. Three findings, in the source's Sections 4.4 to 4.6. A ResNet-44 on [[CIFAR-10]] trained with random crops or with RandAugment has more translation equivariance in its middle, late and final parts than one trained without augmentation; horizontal flips and CutMix do not help, and CutMix is lower than the baseline in the middle part. Scaling the channel count of a WideResNet-40 up by a factor of $s\in\{1,2,4,8\}$ lowers the translation equivariance learned, while the invariance in the final part stays the same: the smaller model learns more equivariant features. Among the ImageNet-trained models, the convolutional networks show more translation and rotation equivariance in the early and middle layers than the vision transformer and the MLP-Mixer; the invariance score and the equivariance score of the tested models are the same, which the source reads as these networks not learning to represent different translations in different channels.

```quote
Random crops and RandAugment increase the equivariance of learned features in the Middle, Late and Final parts, while the other data augmentation methods do not have any significant effect, with CutMix even having less equivariance than the baseline in the Middle part. [...] We observe that the amount of translation equivariance is lower for the wider models, even though the amount of invariance in the final part is the same, which matches our hypothesis: an efficient representation learns to be equivariant. [...] We can see that ViT and MLP-Mixer have less translation equivariance than CNNs in Early and Middle layers.
```

## Method

Sections 4.4 to 4.6 of [[bruintjes2023affects]] and its Figures 6 and 7. The augmentation experiment trains a ResNet-44 adapted for [[CIFAR-10]] with one of random crops, horizontal flips, CutMix or RandAugment, for $200$ epochs with SGD, batch size $128$, learning rate $0.1$ and momentum $0.9$, $L2$ regularization $0.0001$, weight decay by a factor of $10$ at epochs $100$ and $150$, and repeats each run with three random seeds; the score is the equivariance of the trained model over $2{,}000$ validation images, averaged over diagonal shifts from one to $16$ pixels. The capacity experiment scales the channels of a WideResNet-40 by $s\in\{1,2,4,8\}$ on the same data with the same training. The architecture experiment uses the six ImageNet checkpoints of Section 4.2 — EfficientNet-B6, EfficientNet-B7, ResNeXT-101, Inception-V3, the vision transformer and the MLP-Mixer — measured over $2{,}000$ validation images, with translation equivariance over diagonal shifts of $1$ to $32$ pixels and rotation equivariance for the rotations by $90$, $180$ and $270$ degrees.

## Remarks

- The augmentation experiment measures equivariance, not accuracy: the source notes that random crops are already known to improve translation invariance and accuracy, and adds that they also raise the equivariance of the intermediate features.
- The capacity finding is a single comparison of one architecture family at four widths; the source states the hypothesis — a smaller model benefits from a more efficient representation — but does not test it further.
- The architecture comparison is over six published checkpoints, and the source's own Section 4.2 finds the correlation between learned translation equivariance and ImageNet accuracy weak over these six models.
- The augmentation the source studies is a distribution over random transformations, not the full orbit of the input under a group; the exact-invariance theorems of [[Data augmentation theory]] do not cover it, and this finding is one more measurement on top of them.
- The source does not report the initialization or the loss beyond the optimizers named in the method, so `unreported` names those parts of the setup.