---
type: paper
title: "Group Normalization."
authors:
  - Yuxin Wu
  - Kaiming He
year: 2018
venue: "The European Conference on Computer Vision (ECCV), 2018, pp. 3-19"
arxiv: "1803.08494"
summary: Introduces group normalization, a layer that normalizes groups of channels within each example, whose accuracy stays stable as the batch size shrinks where batch normalization's does not.
review: draft
---

## What it shows

- It defines group normalization: a layer that divides the channels of a feature map into `G` groups and computes the mean and the variance within each group, over the group's channels and the spatial axes, for each example separately (Section 3.1, Eq. (7)); the layer learns a per-channel scale and shift (Eq. (6)). Setting `G = 1` gives layer normalization and `G = C` gives instance normalization (Section 3.1).
- The computation is independent of the batch size: GN does not exploit the batch dimension, and the statistics are computed within each example (Section 1, Section 3.1).
- On ResNet-50 trained on ImageNet, GN has 10.6% lower validation error than its BN counterpart at a batch size of 2 per GPU (24.1% vs. 34.7%), and at a regular batch size of 32 it is 0.5 percentage points higher than BN (24.1% vs. 23.6%) (Section 4.1, Tables 1 and 2).
- The validation error is fairly flat in the number of groups: with `G` from 64 down to 2 the error stays within 0.6% of the best (0.6% at `G = 2`), while `G = 1` (= LN) is 1.2% worse and one channel per group (= IN) is 4.2% worse (Section 4.1, Table 3).
- On Mask R-CNN for COCO object detection and segmentation, fine-tuned with a batch size of 1 per GPU, GN replaces frozen BN and improves over it by up to 2.2 box AP and 1.6 mask AP with the full ResNet-50 FPN model; a model trained from scratch reaches 41.0 box AP and 36.4 mask AP, which the source reports as the best from-scratch COCO results at the time (Section 4.2, Tables 6 and 7).
- On I3D convolutional networks for Kinetics video classification, GN extends the statistics over the temporal axis as well; with 64-frame clips and a batch size of 4 per GPU it reaches 74.5 / 91.7 top-1 / top-5 accuracy, against 73.3 / 90.8 for BN, showing that the gain of the longer clip is veiled by BN's negative effect of the smaller batch size, while GN benefits from the temporal length (+1.7% top-1, +1.1% top-5 at the same batch size) (Section 4.3, Table 8).

## Limits

- The paper gives no theory: the statements it makes are definitions and measurements on ResNets, VGG-16, Mask R-CNN and I3D networks.
- At a regular batch size of 32, GN's validation error on ImageNet is 0.5 percentage points higher than BN's (24.1% vs. 23.6%), which the source reads as GN losing some of BN's regularization from the stochasticity of the batch statistics (Section 4.1).
- The hyper-parameters of the systems it compares with were designed for BN; the source notes that re-designing the systems or searching new hyper-parameters for GN may give better results (Section 5).