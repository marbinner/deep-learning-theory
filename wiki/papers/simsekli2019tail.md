---
type: paper
title: "A Tail-Index Analysis of Stochastic Gradient Noise in Deep Neural Networks"
authors: [Umut Şimşekli, Levent Sagun, Mert Gürbüzbalaban]
year: 2019
venue: "Proceedings of the 36th International Conference on Machine Learning (ICML 2019), PMLR 97:5827-5837"
arxiv: "1901.06053"
doi: 10.48550/arXiv.1901.06053
summary: Measures the tail index of stochastic gradient noise in deep networks and finds it far below two, the value at which the noise would be Gaussian.
review: draft
---

## What it shows

- Estimates the tail index of the stochastic gradient noise with the estimator of Mohammadi et al. (2015), which is designed for symmetric stable distributions, in fully connected networks of two to ten layers and widths from 2 to 1024 on MNIST and CIFAR-10, and in AlexNet on CIFAR-10 and CIFAR-100, with the cross-entropy and the linear hinge loss.
- In every configuration the estimated tail index is far from two, the value of a Gaussian: for CIFAR-10 it lies in the range 1.1 to 1.2, and for the trained convolutional networks it stabilizes around 1.0 to 1.1. See [[Gradient noise in deep networks is heavy-tailed]].
- Increasing the minibatch size from 1 to the full batch leaves the tail index almost unchanged, which the authors state is the opposite of the belief that a large batch makes the noise Gaussian. See [[The tail index of gradient noise does not rise with the minibatch size]].
- On MNIST the tail index falls as the network grows; on CIFAR-10 the size has no clear effect. The authors report that the architecture, the dataset and the algorithm interact, and that the tail index is not a function of the network size alone.
- In most configurations the tail index falls during the first iterations and reaches its lowest value at a point where the accuracy jumps.

## Limits

- The tail-index estimator is consistent only if the noise is stable; the paper assumes this and does not test it against a Gaussian alternative. [[panigrahi2019non]] object on this ground and report Gaussian noise for large batches.
- The measurements are of the gradient noise at the parameters visited by one training run of each configuration, with three seeds, not of the stationary distribution of the iterates.
- The paper measures the noise for cross-entropy and hinge loss on image classification only; it reports no regression task and no language model.
