---
type: paper
title: "Fine-Tuning can Distort Pretrained Features and Underperform Out-of-Distribution"
authors: [Ananya Kumar, Aditi Raghunathan, Robbie Jones, Tengyu Ma, Percy Liang]
year: 2022
venue: International Conference on Learning Representations (ICLR) 2022, oral
arxiv: "2202.10054"
summary: Shows that fine-tuning a pretrained model can be less accurate than linear probing out of distribution, and proves in an overparameterized linear model that fine-tuning distorts pretrained features.
review: draft
---

## What it shows

- Compares full fine-tuning with linear probing on ten distribution-shift datasets, initializing from MoCo-v2, MoCo-TP or CLIP features: fine-tuning is on average 2% more accurate in distribution and 7% less accurate out of distribution.
- In an overparameterized linear model with a linear feature extractor and a linear head, proves a lower bound on the out-of-distribution error of gradient-flow fine-tuning that grows with the misalignment of the initial head and with the cosine of the largest principal angle between the pretrained feature space and the directions missing from the training data (Theorem 3.3).
- Proves that as the pretrained feature extractor approaches the true one, the ratio of the out-of-distribution errors of linear probing and fine-tuning converges to zero (Theorem A.8, stated informally as Theorem 3.5), and that fine-tuning has the lower in-distribution error when the pretrained features are not perfect (Proposition 3.6).
- Proves that with perfect pretrained features, linear probing has zero out-of-distribution error (Proposition A.20) and that initializing the head by linear probing before fine-tuning keeps that error at zero (Proposition 3.7).
- Reports experiments on ten distribution shifts, including Living-17, Entity-30, DomainNet, CIFAR-to-STL, CIFAR-10.1, FMoW, ImageNetV2, ImageNet-R, ImageNet-A and ImageNet-Sketch, with ResNet-50 and ViT-B/16 backbones.

## Limits

The theory is for a two-layer linear network trained with the squared loss by gradient flow, and the comparison of linear probing with fine-tuning requires a well-specified target and good pretrained features. The paper does not analyze nonlinear activations, layerwise learning rates or explicit regularization, which it lists as open questions.