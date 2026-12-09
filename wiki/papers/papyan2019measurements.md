---
type: paper
title: "Measurements of Three-Level Hierarchical Structure in the Outliers in the Spectrum of Deepnet Hessians"
authors: [Vardan Papyan]
year: 2019
venue: "International Conference on Machine Learning (ICML) 2019, PMLR 97:5012-5021"
arxiv: "1901.08244"
doi: 10.48550/arXiv.1901.08244
summary: Shows that the second moment matrix of the logit derivatives is not a covariance but a second moment matrix, whose columns fall into clusters whose means explain the outliers in its spectrum.
review: draft
---

## What it shows

- The term of the Gauss-Newton decomposition that carries the outliers of the Hessian spectrum is a second moment matrix and not a covariance, so it is influenced by the means of the gradients ([[Hessian spectrum]]).
- The columns of the matrix of logit derivatives split into groups, one per pair of class and logit coordinate, which group into clusters, one per class; a t-SNE embedding of them shows the three levels.
- The top outliers in the spectrum of that matrix, one per class, can be approximated by the eigenvalues of the Gram matrix of the cluster centers, across MNIST, Fashion MNIST and CIFAR10, three architectures, and 20 training sample sizes.
- The variation inside a cluster is small compared with the variation between clusters, which is what makes the Gram of the cluster centers responsible for the outliers.
- Throughout SGD the group means first cluster by logit coordinate and only afterwards by the true class: the transition is around epoch 18 for ResNet50 and epoch 10 for VGG16 on ImageNet.
- The measured outliers deviate from the approximation by a small margin, which the paper connects to what random matrix theory predicts for such deviations.

> [!notation]
> - $C$ — the number of classes of the data set the paper measures.
> - $G$ — in the paper's notation, the second term of the [[Generalized Gauss-Newton decomposition]] of the Hessian: a second moment matrix of the derivatives of the logits with respect to the parameters.

## Limits

- The claim that the Gram of the cluster centers gives the top-$C$ outliers is empirical: the paper states it as an observation across its experiments and reports the deviations, without a theorem bounding them.
- The eigenvalues of the components are computed from the Gram matrices of the cluster centers, one of a class count on a side, and the density of the whole matrix from Lanczos quadrature; the number of outliers assumed in the deflation is the class count.
- The decomposition of $G$ assumes balanced classes; with unbalanced classes the leading term is a weighted sum.
- The networks are trained without input randomization and with dropout replaced by batch normalization, because the methods assume a deterministic linear operator.
- The paper's own conclusion notes that deviations between the outliers and the approximation exist, "as might have been predicted by RMT", without computing them.