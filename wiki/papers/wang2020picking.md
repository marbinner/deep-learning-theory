---
type: paper
title: "Picking Winning Tickets Before Training by Preserving Gradient Flow"
authors: [Chaoqi Wang, Guodong Zhang, Roger Grosse]
year: 2020
venue: International Conference on Learning Representations (ICLR) 2020
arxiv: "2002.07376"
summary: Prunes at initialization by keeping the connections whose removal least reduces the gradient norm after pruning, and reports better accuracy than SNIP at high sparsity.
review: draft
---

## What it shows

- Argues that pruning at initialization should preserve the training dynamics rather than the loss at initialization, because the loss of a randomly initialized network is no better than chance.
- Introduces Gradient Signal Preservation (GraSP), which scores a weight by `-θ ⊙ Hg`, the first-order change in the squared gradient norm when the weight is removed, computed with a Hessian-vector product on one mini-batch.
- Reports that SNIP with a high pruning ratio tends to eliminate nearly all the weights of a layer, creating a bottleneck.
- On VGG-19 and ResNet-32 for CIFAR-10 and CIFAR-100, and on VGG-16 and ResNet-50 for ImageNet, reports that the two methods are close at the lower pruning ratios and that GraSP is better at the higher ones: at 98% on CIFAR-10 and CIFAR-100, and at 80% and 90% on ImageNet, where at 90% it beats SNIP by 6.2 top-1 points for ResNet-50 and 4.7 for VGG-16. On VGG-19 at 90% and 95% on CIFAR-10 and CIFAR-100, SNIP is slightly ahead.
- Derives from the neural tangent kernel why a larger gradient norm should train faster, and reports a correlation between the gradient norm of the pruned network and its final accuracy.

## Limits

- The criterion is a first-order approximation of the change in gradient flow, and the Hessian-vector product is computed at initialization on a single mini-batch.
- The paper does not report whether the masks it finds are sensitive to reinitialization or to shuffling within a layer; later work reports that they are not.
