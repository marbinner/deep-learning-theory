---
type: paper
title: "Sample Efficiency of Data Augmentation Consistency Regularization"
authors: ["Shuo Yang", "Yijun Dong", "Rachel Ward", "Inderjit S. Dhillon", "Sujay Sanghavi", "Qi Lei"]
year: 2023
venue: "Proceedings of the 26th International Conference on Artificial Intelligence and Statistics (AISTATS), PMLR 206:3825–3853"
arxiv: "2202.12230"
summary: In fixed-design linear regression, data augmentation consistency has smaller excess risk than fitting augmented data under label-invariant and misspecified augmentations, with extensions to two-layer networks and CIFAR-100.
review: draft
---

## What it shows

- In linear regression with a label-invariant augmentation that perturbs $d_{\mathrm{aug}}$ input dimensions and gives each sample $\alpha$ augmented copies, the excess-risk numerators of DAC and DA-ERM differ by a term proportional to $d_{\mathrm{extra}}\sigma^2$, with $d_{\mathrm{extra}}\in[0,d_{\mathrm{aug}}]$ a quantity determined by the augmentation: DAC is never worse and is strictly better whenever $d_{\mathrm{extra}}>0$ (Theorem 1, formal Theorem 5, Example 1).
- With augmentations that break label invariance (misspecified labels), DA-ERM's excess risk keeps a bias term that does not vanish as $n\to\infty$, while DAC with a regularization parameter matching the misspecification has vanishing excess risk (Theorem 2, Example 2).
- With a two-layer neural network and a label-invariant augmentation, DAC's excess risk is bounded by a term that for strong augmentations is dimension-free at order $n^{-1/2}$, while DA-ERM is no better than $\sqrt{d/n}$ (Theorem 3, formal Theorem 6).
- For classification with expansion-based augmentations (each augmentation set stays inside the class of the ground-truth classifier and expands sets by a factor $c_{\mathrm{exp}}$), DAC with a robust-margin constraint decouples the labeled sample complexity from the complexity of the function class, using unlabeled samples (Theorem 4, formal Theorem 8).
- Experiments on CIFAR-100 (10,000 labeled samples, 100 per class) with WideResNet-28-2 and [[RandAugment]], 7 augmentations per sample: DAC with the $l_2$ consistency penalty beats DA-ERM at matched architecture and training settings, over 5 runs (Section 7).

> [!notation]
> - $\alpha$ — the number of augmented copies generated for each original sample.
> - $d_{\mathrm{aug}}$ — the number of input dimensions perturbed by the augmentation.
> - $d_{\mathrm{extra}}$ — the augmentation-dependent term in DA-ERM's fixed-design excess risk, written with a prime in the source.
> - $c_{\mathrm{exp}}$ — the expansion factor of an augmentation set.

## Limits

- The linear results (Theorems 1, 2, 5) are for fixed designs with zero-mean, isotropic label noise (the noise has covariance $\sigma^2$ times the identity, and Theorem 2 adds independence) and label-invariant or mildly misspecified augmentations; the random-design extension is stated but not proved.
- The two-layer and classification results (Theorems 3, 4, 6, 8) rely on conditions — a bounded projected-norm constant, expansion structure of the augmentations, a robust margin — that real networks and datasets need not satisfy.