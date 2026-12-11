---
type: paper
title: "signSGD: Compressed Optimisation for Non-Convex Problems"
authors: [Jeremy Bernstein, Yu-Xiang Wang, Kamyar Azizzadenesheli, Anima Anandkumar]
year: 2018
venue: International Conference on Machine Learning (ICML)
arxiv: "1802.04434"
summary: Introduces signSGD, which transmits only the sign of each minibatch gradient, and proves that it converges for smooth non-convex objectives at the rate of SGD.
review: draft
---

## What it shows

- Introduces [[Sign descent (definition)|signSGD]], the update that takes the sign of each coordinate of the stochastic gradient (Algorithm 1), and its momentum version Signum (Algorithm 2).
- Proves a convergence rate for signSGD on smooth non-convex objectives with coordinate-wise bounded gradient noise and a mini-batch that grows with the number of steps (Assumptions 1 to 3 and Theorem 1).
- Extends the analysis to distributed training, where workers send one bit per coordinate and the server applies majority vote (Section 4, Theorem 2 and Algorithm 3), and to Signum (Section 5 and Theorem 3).
- Reports that Signum matches Adam on ImageNet with ResNet-50 v2, and trails SGD with a well-tuned weight decay by about two per cent test accuracy (Section 5 and Figure 3).

## Limits

The convergence theorem for signSGD uses a mini-batch size that grows with the number of iterations, and the paper says that extending it to the small-batch regime needs an additional assumption on the gradient noise (Section 3). The experiments are for one ImageNet model and one set of hyperparameters, and the paper does not claim that Signum matches Adam in general.
