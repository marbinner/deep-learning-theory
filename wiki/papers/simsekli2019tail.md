---
type: paper
title: "A Tail-Index Analysis of Stochastic Gradient Noise in Deep Neural Networks"
authors: [Umut Simsekli, Levent Sagun, Mert Gurbuzbalaban]
year: 2019
venue: "Proceedings of the 36th International Conference on Machine Learning (ICML), PMLR 97:5827-5837, 2019"
arxiv: "1901.06053"
summary: Measures the tail index of the stochastic gradient noise across architectures, sizes, losses and batch sizes, reports it well below two, and proposes a Levy-driven SDE for SGD.
review: draft
---

> [!notation]
> - $\alpha$ — the tail index of the stable gradient noise: two for a Gaussian, below two for a heavy-tailed one.

## What it shows

- The norm of the stochastic gradient noise of an AlexNet on CIFAR-10 has a visibly heavier-tailed histogram than that of Gaussian random variables (Section 1, Figure 1).
- Invoking the generalized central limit theorem, the paper assumes each coordinate of the gradient noise is a symmetric $\alpha$-stable random variable with a state-dependent scale, and writes SGD as a stochastic differential equation driven by an $\alpha$-stable Levy motion, whose jumps let the process leave a narrow minimum without climbing its walls (Section 2, Eqs. (7)–(9)).
- Existing metastability results then say that for $\alpha < 2$ the exit time from a basin is governed by its width and not its depth, in contrast to the Brownian case where it grows exponentially with the depth; the stationary weights of the valleys grow with the width to the power $\alpha$ (Theorems 1 and 2, Section 2).
- On fully connected networks on MNIST and CIFAR-10 and AlexNets on CIFAR-10 and CIFAR-100, with cross-entropy and hinge losses and three seeds, the estimated tail index is far from two in every configuration (the variance of the estimates around $0.001$ in the fully connected network-size experiments): on MNIST it decreases as the network grows, and on CIFAR-10 it sits in the range $1.1$–$1.2$ for the fully connected networks and $1.0$–$1.1$ for the AlexNets once they perform reasonably well (Section 4, Figures 4 and 5).
- Increasing the batch size from one to full batch has very little effect on the tail index, against the common belief that a large batch makes the noise Gaussian (Section 4, Figure 6).
- In almost every configuration the tail index falls rapidly during the first iterations, reaching a minimum at which the process makes a jump and the accuracy suddenly decreases, after which it recovers and the tail index settles (Section 4, Figure 7).

## Limits

- The tail index is *estimated* from minibatch gradient noises at the current parameters by a consistent estimator of the stability index, not proved to be stable for these distributions; the estimator's own consistency theorem is for samples from a stable law.
- The Lévy-driven analysis and the metastability theorems are for the continuous-time process in one dimension; the paper lists the discretized process, the state-dependent index and minima with zero modes as open problems (Section 5).
- The experiments use plain SGD without momentum or weight decay, trained to full training accuracy or an iteration limit; the tail index is measured at the current point along the run, not at a stationary distribution. The source reports that the choice of the two loss functions and of the three initializations makes no significant difference (Section 4).
