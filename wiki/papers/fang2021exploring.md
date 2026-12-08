---
type: paper
title: "Exploring deep neural networks via layer-peeled model: Minority collapse in imbalanced training"
authors: [Cong Fang, Hangfeng He, Qi Long, Weijie J. Su]
year: 2021
venue: "Proceedings of the National Academy of Sciences 118(43), e2103091118"
arxiv: "2101.12699"
doi: 10.1073/pnas.2103091118
summary: Introduces the layer-peeled model, proves that balanced training ends in a simplex ETF, and predicts and observes that minority classifiers collapse on imbalanced data.
review: draft
---

## What it shows

- Introduces the layer-peeled model: the last-layer features and classifier are the variables, with separate average squared-norm constraints, and the layers below are replaced by free features.
- Proves that on balanced data with the cross-entropy loss, every global minimizer has all features of a class equal to a positive multiple of the class's classifier row, and those rows form a simplex ETF up to scaling (their Theorem 1).
- Proves that on imbalanced data with two class sizes, as the imbalance ratio tends to infinity, the classifiers of the minority classes coincide in the limit (their Theorem 5).
- Reports that in VGG and ResNet training on FashionMNIST and CIFAR10 the angles between minority classifiers go to zero at a finite imbalance ratio, that the minority classifiers have nearly equal norm there, and that minority test accuracy falls (their Section 4.3).
- Reports that oversampling the minority classes enlarges the between-minority angles and improves minority test accuracy for some oversampling rates (their Section 5).

## Limits

The theory is about the layer-peeled model, not about a trained deep network, and the minority-collapse theorem is a limit as the imbalance ratio tends to infinity. The experiments confirm the predicted pattern on the stated architectures and datasets; they do not establish that every imbalanced training run collapses. The model omits the bias term and constrains the average squared norms rather than imposing weight decay directly.
