---
type: paper
title: "DropBlock: A regularization method for convolutional networks"
authors: [Golnaz Ghiasi, Tsung-Yi Lin, Quoc V. Le]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1810.12890"
summary: "Introduces DropBlock, a structured form of dropout in which units in a contiguous region of a feature map are dropped together during training, and reports that it regularizes convolutional networks better than dropout."
review: draft
---

## What it shows

- DropBlock drops contiguous regions of a feature map instead of independent random units (Section 3, Algorithm 1): during training a binary mask is sampled with each entry a Bernoulli variable of parameter $\gamma$, every zero entry is expanded to a `block\_size` $\times$ `block\_size` square of zeros fully contained in the feature map, the mask is applied to the activations of the layer, and the result is divided by the fraction of the mask that is one. Nothing is dropped at inference, which the paper reads as evaluating an averaged prediction across an exponentially-sized ensemble of sub-networks (Section 3).
- The two parameters are `block\_size`, the side of the dropped square, and $\gamma$, which controls how many activation units are dropped; the paper computes $\gamma$ from a target `keep\_prob` by Equation (1), an approximation because the dropped blocks overlap (Section 3, "Setting the value of $\gamma$"). The paper decreases `keep\_prob` linearly from $1$ to its target during training, which it finds more robust than a fixed value (Section 3, "Scheduled DropBlock").
- On ImageNet with ResNet-50, DropBlock with `block\_size` $= 7$ and `keep\_prob` $= 0.9$ reaches 78.13% top-1 accuracy against 76.51% for the plain model and 76.80% for dropout, and 78.35% when combined with label smoothing (Section 4.1.1, Table 1). The best configuration applies it with `block\_size` $= 7$ to the last two feature groups, in the convolution branches and in the skip connections, with the scheduled `keep\_prob` (Section 4.1.1, Figures 3 and 4).
- On AmoebaNet-B the same recipe raises top-1 accuracy from 82.25% to 82.52% (Section 4.1.2, Table 2).
- On COCO, training RetinaNet from random initialization with DropBlock raises the average precision from 36.8 to 38.4 (Section 4.3, Table 3), and on PASCAL VOC semantic segmentation it raises the mIOU of a model trained from scratch from 47.2 to 53.4 (Section 4.4, Table 4).
- Analyses: applied to a model trained without regularization, dropping removes accuracy more quickly with `block\_size` $= 1$ than with `block\_size` $= 7$; a model trained with `block\_size` $= 7$ is more robust than one trained with `block\_size` $= 1$; and class activation maps show that the DropBlock-trained model attends to several spatially distributed regions rather than one (Section 4.2, Figures 5 and 6).

> [!notation]
> - $\gamma$ — the parameter of the seed mask of DropBlock: the probability that a seed entry of the mask is zero, computed from a target `keep\_prob` by Equation (1) of the paper.

## Limits

The paper is empirical: it reports validation numbers on ImageNet and COCO and test numbers on PASCAL VOC, for ResNet-50, AmoebaNet-B, RetinaNet and the ResNet-101 FPN segmentation model, and proves nothing about why DropBlock regularizes; its accounts of the mechanism are stated by the paper as hypotheses (Sections 4.1, 4.2, 4.4, 5). The $\gamma$ of Equation (1) is an approximation because the expanded blocks overlap (Section 3). On ImageNet the `keep\_prob` values of the compared regularizers were swept and the best result reported (Section 4.1.1); for COCO and PASCAL VOC the paper uses the ImageNet `keep\_prob` and the default hyperparameters of its open-source code (Sections 4.3, 4.4).