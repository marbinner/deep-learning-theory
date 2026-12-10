---
type: paper
title: "An Investigation into Neural Net Optimization via Hessian Eigenvalue Density"
authors: [Behrooz Ghorbani, Shankar Krishnan, Ying Xiao]
year: 2019
venue: "International Conference on Machine Learning (ICML) 2019, PMLR 97:2232-2241"
arxiv: "1901.10159"
doi: 10.48550/arXiv.1901.10159
summary: Estimates the whole Hessian spectrum throughout training and reports that large isolated eigenvalues appear in nets without batch normalization, while batch normalization removes them and the gradient concentrates in their eigenspaces.
review: draft
---

## What it shows

- Stochastic Lanczos quadrature estimates the whole Hessian spectrum of an ImageNet-scale network to a multiple of training time, and is validated to $10^{-14}$ on a model with 15,910 parameters.
- At initialization large negative eigenvalues dominate the spectrum of a Resnet-32 on CIFAR-10, and they disappear in fewer than 1% of the training steps; the same is reproducible on ImageNet.
- For the rest of training the spectrum is almost entirely flat, with more than 99.99% of the eigenvalues close to zero.
- In non-batch-normalized networks large isolated eigenvalues appear and stay far from the bulk, measured by the scale-free ratio of the largest eigenvalue to the $K$-th; in batch-normalized networks they are almost absent, and the same holds on VGG on CIFAR-10 and Resnet-18 on ImageNet.
- Almost all of the energy of the mini-batch gradient lies in the outlier subspaces of a Resnet-32 without batch normalization, and 99% of the energy of its outlier Hessian eigenvectors lies in the outlier subspace of the covariance of the gradients.
- Replacing mini-batch normalization statistics by full-batch statistics brings strong outliers back and makes training much slower, while the largest eigenvalue stays about the same in both models.
- Lowering the learning rate contracts the large eigenvalues rather than sharpening the optimum, and adding residual connections contracts all eigenvalues towards zero.
- On a quadratic loss with stochastic gradients, a constant learning rate small enough makes the squared update along an eigenvector of the Hessian grow as the square of the ratio of its eigenvalue to the largest one, times the noise variance in that direction.

## Limits

- The spectral observations are measurements on Resnet and VGG architectures on CIFAR-10 and ImageNet, not theorems; the paper says it cannot conclusively prove or refute even a single hypothesis in the space it has.
- The theorem is about a quadratic loss and a linear iteration, and its constant is not identified: it says the alignment grows as the ratio of eigenvalues squared, for some sufficiently large constant.
- The CIFAR-10 models use label smoothing of 0.1 so that a finite local minimum exists, and the VGG-11 has its final layers reduced to 256 units; the Resnet-32 has $4.6\times10^5$ parameters and is smaller than the models of the other papers on this subject.
- The quadratic analysis is of one gradient step and of the stationary limit of a linear iteration, not of a trained network.
- On ImageNet the paper reports that whether the negative eigenvalues stay small at the end of training is less clear than on CIFAR-10, and attributes the earlier finding to the tiny data sets used.