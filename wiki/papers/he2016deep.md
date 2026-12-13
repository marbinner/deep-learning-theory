---
type: paper
title: "Deep Residual Learning for Image Recognition"
authors: [Kaiming He, Xiangyu Zhang, Shaoqing Ren, Jian Sun]
year: 2016
venue: "Proceedings of the IEEE Conference on Computer Vision and Pattern Recognition (CVPR) 2016, pp. 770-778"
arxiv: "1512.03385"
doi: 10.1109/CVPR.2016.90
summary: Introduces the residual building block, a layer added to its input through an identity shortcut, and reports that networks of 110 to 1202 layers of these blocks train while plain networks of the same depth do not.
review: draft
---

## What it shows

- Reformulates a stack of nonlinear layers as learning a residual function with reference to its input, so that the block computes $\mathcal{F}(x) + x$ (Equations 1 and 2 of the paper, Section 3.1). The shortcut adds neither parameter nor computation, so a residual net and its plain counterpart can be compared at the same depth, width and number of parameters.
- Reports the degradation problem on plain convolutional nets: on ImageNet a 34-layer plain net has a higher training error than an 18-layer one throughout training (Table 2 and Figure 4), and on CIFAR-10 the deep plain nets show the same over the nets of 20, 32, 44 and 56 layers (Figure 6 left), with the 110-layer counterpart above 60% and not displayed (Figure 6 caption), and on one pair of them, the 20- and the 56-layer, in Figure 1.
- Reports that residual nets do not show it: on ImageNet the 34-layer residual net has a lower top-1 error than the 18-layer one and 3.5 points lower than the plain 34-layer net (Table 2), on CIFAR-10 accuracy improves with depth up to 110 layers (Table 6), and a 1202-layer network reaches a training error below 0.1% with no optimization difficulty (Figure 6, right).
- Reports that highway networks "have not demonstrated accuracy gains with extremely increased depth (e.g., over 100 layers)" (Section 2), and that when a gated shortcut is closed the layers of a highway network represent non-residual functions, against the identity shortcuts of this paper, which are never closed and always pass all the information through, with the residual functions learned alongside.
- Reports that all three options for the shortcut — zero-padding, projection where the width grows, and all-projection — are considerably better than the plain net, with only small differences among the three (Table 3), and that the identity mapping is sufficient and economical (Section 3.2).
- Reports that a residual function with a single layer shows no advantage, while two or three layers do (Section 3.2).
- Reports that the learned residual functions have smaller responses than the non-residual functions, and smaller responses in deeper nets (Figure 7, Section 4.2).
- Reports a 3.57% top-5 error on the ImageNet test set with an ensemble, and 1st places in ILSVRC 2015 classification, detection, localization and COCO detection and segmentation.

## Limits

- The paper states no theorem. Its account of why the reformulation helps is a hypothesis: that it is easier to push a residual towards zero than to fit an identity mapping with a stack of nonlinear layers (Section 3.1), and that the reformulation "may help to precondition the problem".
- The cause of the degradation problem is left open. The paper argues that it is not vanishing gradients, because its plain nets have batch normalization and its backward gradients have healthy norms, and it conjectures exponentially low convergence rates for deep plain nets, a conjecture it says will be studied in the future (Section 4.1).
- The 1202-layer network has a worse test error than the 110-layer one at a similar training error, which the paper attributes to overfitting; the models of this paper are trained with batch normalization and a weight decay of 0.0001, so the comparison of plain and residual nets is not a comparison at no explicit regularization.
- Everything measured is on image classification, detection and localization with convolutional networks; the paper says the principle is generic and expects it to apply elsewhere, without testing it there.
