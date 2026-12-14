---
type: paper
title: "EfficientNet: Rethinking Model Scaling for Convolutional Neural Networks"
authors: [Mingxing Tan, Quoc V. Le]
year: 2019
venue: "International Conference on Machine Learning, PMLR 97:6105–6114"
arxiv: "1905.11946"
summary: "Scales a ConvNet's depth, width and resolution together by fixed coefficients found on a small baseline, and scales the searched baseline EfficientNet-B0 into the family B1–B7, with B7 at 84.3% top-1 on ImageNet with 66M parameters."
review: draft
---

## What it shows

- A compound scaling method that scales network depth, width and resolution with constant ratios (the paper writes them `d`, `w`, `r` for the coefficients and `φ` for the compound coefficient) under the constraint that the product of the constants is about 2, so that doubling the resources roughly doubles the FLOPS for any coefficient; the coefficients are found by a small grid search on the baseline only (Section 3.3, Equation 3).
- A new baseline network, EfficientNet-B0, found by multi-objective neural architecture search over accuracy and FLOPS in the MnasNet search space, whose main building block is the mobile inverted bottleneck MBConv with squeeze-and-excitation (Section 4, Table 1).
- The EfficientNet family B1 to B7 obtained by scaling the baseline with different compound coefficients: on ImageNet, EfficientNet-B7 reaches 84.3% top-1 accuracy with 66M parameters and 37B FLOPS, which the paper states as state-of-the-art, 8.4x fewer parameters than the previous best GPipe (Table 2, Section 5.2); the paper verifies the test accuracy by submission to image-net.org and reports 84.33% top-1, close to the 84.26% validation accuracy of Table 8 (Appendix).
- Training settings of the family: RMSProp with decay 0.9 and momentum 0.9, batch norm momentum 0.99, weight decay 1e-5, initial learning rate 0.256 decaying by 0.97 every 2.4 epochs, SiLU (Swish-1) activation, AutoAugment, stochastic depth with survival probability 0.8, and dropout increasing linearly from 0.2 for B0 to 0.5 for B7 (Section 5.2).
- Transfer learning: the family reaches state-of-the-art accuracy on CIFAR-100 (91.7%), Flowers (98.8%) and three other transfer datasets with an order of magnitude fewer parameters (Abstract, Section 5.3, Table 6).

## Limits

The paper is empirical: the scaling coefficients come from a small grid search on the baseline, and the paper itself notes that searching the constants directly around a large model could do better but is prohibitively expensive (Section 4). The accuracy claims are single-crop, single-model validation numbers on ImageNet under the paper's own training recipe; ensemble and multi-crop numbers of other models are omitted from the comparisons (Table 2 caption). The paper does not prove anything about why compound scaling beats single-dimension scaling beyond the two observations it states empirically (Section 3.2): that scaling up any dimension improves accuracy with diminishing gains, and that all three dimensions have to be balanced during scaling.