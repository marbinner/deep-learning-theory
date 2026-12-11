---
type: paper
title: "Gaussian Error Linear Units (GELUs)"
authors: [Dan Hendrycks, Kevin Gimpel]
year: 2016
venue: arXiv preprint
arxiv: "1606.08415"
summary: Introduces the Gaussian error linear unit, the activation that multiplies its input by the standard normal cumulative distribution function, and compares it with the rectifier and the exponential linear unit on five tasks.
review: draft
---

## What it shows

- Introduces the Gaussian error linear unit, the activation that multiplies its input by the standard normal cumulative distribution function, and writes it with the error function as well (Section 2; [[GELU]]).
- Motivates it as the expectation of multiplying the input by a zero-one mask whose success probability is the standard normal cumulative distribution function of the input, a stochastic regularizer that the paper relates to adaptive dropout (Section 2).
- Gives two approximations, one a hyperbolic tangent of a cubic in the input and one a logistic function of a scaled input, and says it used the first in every experiment (Sections 2 and 4).
- Reports that networks with the GELU match or exceed networks with the rectifier or the exponential linear unit on the tasks it tries: the GELU has lower median test error on Twitter part-of-speech tagging (12.57% against 12.67% and 12.91%), TIMIT frame classification (29.3% against 29.5% and 29.6%), CIFAR-10 (7.89% against 8.16% and 8.41%) and CIFAR-100 (20.74% against 21.77% and 22.98%), and tends to have the lowest median training log loss on MNIST classification, with and without dropout; the MNIST autoencoder results are learning curves (Section 3).
- Describes the activation as non-convex and non-monotonic, and as a smooth approximation to the rectifier that weights its input by how much greater it is than other inputs rather than gating it by its sign (Section 4).

## Limits

The evidence is a set of empirical comparisons: MNIST classification with an 8-layer, 128-neuron network, MNIST autoencoding, Twitter part-of-speech tagging, TIMIT frame classification, and CIFAR-10 and CIFAR-100 with a 9-layer convolutional network and a 40-layer wide residual network. Each result is the median of three or five runs, and the learning rate was chosen in different ways across the experiments: on a validation set for MNIST classification and CIFAR-10, from a grid on a criterion the paper does not name for Twitter part-of-speech tagging and TIMIT, by varying it between $10^{-3}$ and $10^{-4}$ for the MNIST autoencoder, and by the schedule of Loshchilov and Hutter for CIFAR-100. The paper gives no theoretical analysis of approximation or optimization for the activation, and no comparison at the scale of the transformer networks that later adopted it; its Appendix B records that the activation began to be used in BERT and GPT and became the default activation for state-of-the-art transformers.
