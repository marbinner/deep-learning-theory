---
type: paper
title: "Train longer, generalize better: closing the generalization gap in large batch training of neural networks"
authors:
  - Elad Hoffer
  - Itay Hubara
  - Daniel Soudry
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NeurIPS) 2017"
arxiv: "1705.08741"
summary: Shows that the generalization gap of large-batch training comes from the few weight updates rather than the batch size, and closes it by training proportionally longer.
review: draft
---

## What it shows

Training with a large batch reaches the same training loss with far fewer updates but worse test accuracy, the generalization gap (Section 2, Figure 1). The paper attributes the gap to the number of weight updates rather than to the batch size: stretching the large-batch regime so that it takes the same number of updates as the small-batch regime eliminates the gap on MNIST, CIFAR-10, CIFAR-100 and ImageNet (Section 5, Figure 3, Table 1), and keeping the covariance of the update step fixed while the batch size grows means scaling the learning rate with the square root of the batch size (Section 4, Equation 7). Behind the account is a random-walk model of the SGD trajectory on a random potential, in which the mean squared distance of the weights from their initialization grows with the number of updates (Sections 3 and 4). The paper also introduces ghost batch normalization, which computes the batch-norm statistics on small virtual batches and reduces the gap without extra updates (Section 4).

## Limits

The account is empirical: the random-walk model describes measurements on trained networks, the loss surface is treated as a random potential with a power-law gradient correlation, and the number of updates needed to close the gap is measured per architecture and data set rather than given as a law. The experiments are image classification with momentum SGD; the paper does not study what the extra updates do to the solution beyond test accuracy.
