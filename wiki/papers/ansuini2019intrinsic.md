---
type: paper
title: "Intrinsic dimension of data representations in deep neural networks"
authors: [Alessio Ansuini, Alessandro Laio, Jakob H. Macke, Davide Zoccolan]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1905.12784"
summary: Measures the intrinsic dimension of hidden representations in convolutional networks with the TwoNN estimator, finding it far below the layer width and following a characteristic rise-then-fall profile with depth.
review: draft
---

## What it shows

- In trained convolutional networks the intrinsic dimension of the representations is orders of magnitude smaller than the number of units in the layer. In the fourth pooling layer of a fine-tuned VGG-16 the intrinsic dimension is about 19 and the embedding dimension about $10^5$ (Section 3.1).
- Across layers the intrinsic dimension first rises in the early layers, reaches a peak or a plateau, and then falls monotonically to low values in the final hidden layers, a profile the authors call hunchback-shaped. It is found in AlexNet, VGG and ResNet models pretrained on ImageNet, and the profiles of the VGG and ResNet families approximately collapse onto a common shape when plotted against relative depth, with AlexNet an exception (Section 3.1, Figure 3).
- The intrinsic dimension of the last hidden layer on the training set correlates with the top-5 accuracy of the network on the test set, with a Pearson correlation of 0.94 across the networks studied (Section 3.2, Figure 4).
- The low intrinsic dimension is not a linear effect: the number of principal components needed for 90 percent of the variance is one or two orders of magnitude larger than the TwoNN estimate, which the authors read as evidence that the representations lie on curved manifolds (Section 3.3).
- Untrained networks and networks trained on randomly permuted labels do not show the falling profile at the last layers (Sections 3.3 and 3.5).

## Limits

- The estimates are obtained with the TwoNN estimator, which for intrinsic dimension above about 20 on finite samples tends to underestimate the true value, so the reported values are lower bounds there (Section 2).
- The correlation between the intrinsic dimension of the last hidden layer and accuracy is across architectures; within one architecture retrained from different random initializations the authors find no correlation, which they attribute to the small variation in accuracy (Appendix A.1.4).
- The paper measures representations and reports associations with generalization; it does not prove that a low intrinsic dimension causes the generalization.
