---
type: paper
title: "Fixup Initialization: Residual Learning Without Normalization"
authors: ["Hongyi Zhang", "Yann N. Dauphin", "Tengyu Ma"]
year: 2019
venue: "International Conference on Learning Representations (ICLR)"
arxiv: "1901.09321"
summary: Proposes Fixup, an initialization that rescales the standard initialization of the residual branches so that a deep residual network trains without normalization.
review: draft
---

## What it shows

- **The gradient norm of a residual network without normalization is lower bounded at initialization** (Section 2, Theorems 1 and 2): in a network whose blocks are positively homogeneous, the gradient norm of a block's input is at least the cross-entropy loss minus the entropy of the softmax probabilities, divided by the norm of that input; the gradient norm of a positively homogeneous set of parameters is at least the average over the minibatch of that difference, divided by the norm of the parameters; and with weights drawn from a zero-mean symmetric distribution the expectation of the second bound is at least the expected largest logit minus the logarithm of the number of classes, divided by the norm of the parameters. The source uses these bounds to argue that a blowup of the logits at initialization causes a blowup of the gradient, and the logits do blow up in a residual network initialized in the standard way, whose output variance grows with the depth.
- **The variance of the output grows by a factor of about two per block** (Section 2): each residual branch then has about the same output variance as its input, so a residual network initialized in the standard way multiplies the variance by about two at every block, and it grows exponentially with the depth.
- **The update of the network function is what an initialization should fix** (Section 3, Theorems 3 and 4): the update to the network function of one SGD step is a sum of one term per weight layer of the network, and the sum over the residual branches grows with their number, so an SGD step to each branch must change the output by order $\eta$ divided by the number of branches for the whole network to change by order $\eta$; for a scalar branch whose layers are scaled by factors, that holds if and only if the product of the factors except the smallest, times the input, is of order the inverse square root of the number of branches.
- **Fixup trains residual networks without normalization** (Section 4): with the same learning rate as batch normalization, Fixup trains residual networks of up to 10,000 layers on CIFAR-10, reaching at the first epoch a test accuracy that matches batch normalization there; on CIFAR-10 with ResNet-110 it reaches 7.24 per cent test error against 6.61 for batch normalization and 7.78 for Xavier initialization; on ImageNet with ResNet-50 and Mixup it reaches 24.0 per cent, against 23.6 for batch normalization, 23.3 for batch normalization with Mixup and 23.9 for GroupNorm with Mixup; and replacing layer normalization in a Transformer it reaches 34.5 BLEU on IWSLT German-English and 29.3 on WMT English-German, against 34.2 and 29.3 with layer normalization.

## Limits

- The experiments that show training without normalization are image classification on CIFAR-10, SVHN and ImageNet, and machine translation on IWSLT and WMT (Section 4 and Appendix C); the source does not test other architectures or other tasks.
- On ImageNet without additional regularization the Fixup models overfit more than the batch-normalized ones, so the comparison there uses Mixup (Sections 4.2 and C.3), and the paper reports that the learning rate of the scalar multiplier and bias is reduced tenfold for those runs.
- The theorems of Section 2 are lower bounds on the gradient norm at initialization for positively homogeneous blocks; they do not show that the gradient stays of that size during training, and the analysis of Section 3 is a first-order expansion for one SGD step.
- Fixup computes no statistics of the activations or of the weights and so is not a normalization method (Section 5). The paper does not explain where the regularization benefit of normalization comes from: it says that the test-error gap between Fixup and batch normalization on CIFAR-10 is likely due to the regularization effect of batch normalization rather than to a difficulty of optimization (Section 4.2), and it leaves the regularization benefits of the normalization methods to further work (Section 6).