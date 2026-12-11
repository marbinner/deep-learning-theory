---
type: paper
title: "Early-Learning Regularization Prevents Memorization of Noisy Labels"
authors: [Sheng Liu, Jonathan Niles-Weed, Narges Razavian, Carlos Fernandez-Granda]
year: 2020
venue: "Advances in Neural Information Processing Systems (NeurIPS 2020)"
arxiv: "2007.00151"
summary: Proves that early learning and memorization occur in a two-cluster linear model with label noise, and proposes a regularizer that prevents memorization and improves accuracy on CIFAR-10 and CIFAR-100 with noisy labels.
review: draft
---

## What it shows

- In a two-cluster Gaussian mixture in $\mathbb{R}^p$ with small cluster variance and symmetric label noise, gradient descent on the softmax cross-entropy first learns the direction of the clusters and then memorizes the noisy labels, for $p/n$ just below one (Section 3, Theorem 1, and Appendix A). See [[Early learning and memorization in a two-cluster linear model]].
- Proposes early-learning regularization (ELR), which adds to the cross-entropy a penalty that maximizes the inner product between each prediction and a running average of its earlier values (Section 4.2, Eq. (7)). See [[Early-learning regularization]].
- Reports that a ResNet-34 trained with ELR reaches higher test accuracy than cross-entropy training and than the robust-loss methods it compares with, on CIFAR-10 and CIFAR-100 with symmetric label noise from 20% to 80% and with asymmetric noise (Section 6, Table 1). See [[Early-learning regularization improves accuracy under symmetric label noise]].
- Reports results on Clothing1M and a subset of WebVision, and an ablation study of the components of its ELR+ variant (Sections 6 and Appendix G).

## Limits

The theorem is about a linear classifier on a two-cluster Gaussian mixture, not about deep networks; the paper writes that bridging the linear and nonlinear models is left for future work (Section 7). The empirical results are on image classification with simulated symmetric or asymmetric noise, and on two datasets with real noisy labels, for the architectures and hyperparameters in Appendix G. The paper does not prove that ELR reaches the state of the art or that it prevents memorization in every setting. For Table 1 it reimplements the bootstrap and SL methods and takes the rest of the numbers from one paper (Table 1 caption); the caveat that the other methods may not be fully comparable because they report the best test performance during training while it uses a separate validation set is about Table 2, where sample selection and data augmentation are added (Section 6).
