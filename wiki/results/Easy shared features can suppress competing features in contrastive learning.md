---
type: result
summary: "On datasets with explicit competing features shared across augmented views, easy-to-learn features suppress and can fully prevent contrastive learning of other shared features."
rigor: empirical
provenance: published
source: "[[chen2021intriguing]]"
locator: "Sections 4.2–4.4, Figures 6–7 and Table 4"
assumes: ["[[Competing shared features across augmented views]]", "[[Residual network encoder with a projection head]]", "[[Contrastive loss on augmented view pairs]]", "[[Stochastic gradient descent with LARS and batch size 1024]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, regime]
about: ["[[Feature discovery under competition]]", "[[Simplicity bias]]"]
shows: []
review: draft
---

On the competing-feature datasets of [[Competing shared features across augmented views]], the residual-network encoder of [[Residual network encoder with a projection head]] trained with the [[Contrastive loss on augmented view pairs]] and [[Stochastic gradient descent with LARS and batch size 1024]] learns an easy-to-learn shared feature and suppresses the other. On DigitOnImageNet, increasing the number of unique MNIST digits raises linear-evaluation MNIST accuracy while ImageNet accuracy falls sharply for SimCLR, whereas supervised ResNet-50 is little affected; on MultiDigits the features of a smaller digit degenerate almost to the level of an untrained network as the other digit grows; and on RandBit a few bits of easy shared features can completely disable contrastive learning of the RGB features.

```quote
We construct datasets with explicit and controllable competing features, and show that, for contrastive learning, a few bits of easy-to-learn shared features can suppress, and even fully prevent, the learning of other sets of competing features.
[...]
The trade-off between digit recognition ability and object recognition ability shows that simple features suppress the learning of difficult features, when both are shared between two augmented views.
```

> [!notation]
> - $\mathtt{S}$ — no symbol is needed here; the quote names the datasets in prose.

## Method

The source trains SimCLR with ResNet-50 or ResNet-18 encoders and a two-layer projection head on DigitOnImageNet, MultiDigits and RandBit, using standard SimCLR augmentations and measuring linear-evaluation accuracy; the RandBit experiments also compare a VAE and several contrastive losses and batch sizes. On DigitOnImageNet the number of unique training MNIST digits is varied; on MultiDigits the size of one digit is varied from $20\times20$ to $80\times80$ while the other is fixed at $20\times20$; on RandBit a controlled number of random bits is added in extra channels shared across views.

## Remarks

The result is empirical and about contrastive learning; the source notes that an analogous effect may exist in supervised learning in a different form but does not demonstrate it. The suppression is measured by linear evaluation on the competing feature's labels, not by a literal certificate that no neuron represents the suppressed feature. The source reports the failure persists across different contrastive losses, batch sizes and momentum-contrast memory, and that it has little effect on a generative VAE objective.
