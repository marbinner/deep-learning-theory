---
type: paper
title: "An accurate flatness measure to estimate the generalization performance of CNN models"
authors: [Rahman Taleghani, Maryam Mohammadi, Francesco Marchetti]
year: 2026
arxiv: "2603.09016"
summary: Derives an exact Hessian trace for convolutional kernels under global average pooling, specializes relative flatness to convolutional layers, and tests correlations across CNNs.
review: draft
---

## What it shows

- Derives an exact closed-form expression for the trace of the Hessian of the cross-entropy loss with respect to the final convolutional filters in networks ending in global average pooling (Theorem 1 and Corollary 3).
- Defines a convolutional relative flatness measure that weights the filter inner products by the softmax uncertainty and the average patch geometry (Definition 1, Equation 17), and argues it is invariant to neuron-wise reparameterization of the kernels (Section 4).
- States a generalization bound via relative flatness adapted from Petzka et al. (Theorem 4).
- On 84 modified ResNet-18 models trained on CIFAR-10 with SGD with momentum and AdamW, varying learning rates and batch sizes, the measure has a positive correlation with the generalization gap: Pearson correlation 0.5803, Spearman correlation 0.7621, and coefficient of determination 0.3367 (Section 5.2, Table 3). SGD with momentum reaches flatter minima and lower generalization gaps than AdamW across the tested learning rates (Section 5.2.1, Figure 4).
- Across modified VGG-16 and DenseNet-121 models on CIFAR-10, the correlations are weaker: Pearson correlation 0.076, Spearman correlation 0.118, and coefficient of determination 0.006 for VGG-16, and Pearson correlation 0.491, Spearman correlation 0.443, and coefficient of determination 0.242 for DenseNet-121 (Section 5.3, Table 5).
- The correlation remains positive under label noise and data augmentation, and the paper studies the measure as an early-stopping criterion and in transfer learning (Sections 5.4 to 5.7).

## Limits

- The exact trace formula is for the final convolutional layer of a network with global average pooling and a linear or softmax classifier; the paper lists extending the exact trace to internal layers as an open challenge (Section 6.2).
- The correlation varies strongly across architectures, from near zero for VGG-16 to moderate for ResNet-18 and DenseNet-121, and the paper reports no causal link between the measure and generalization.
- The experiments vary optimizer, learning rate and batch size, but only on CIFAR-10 and a small set of modified CNN backbones; the bound of Theorem 4 depends on distributional constants and a feature-space dimension.
