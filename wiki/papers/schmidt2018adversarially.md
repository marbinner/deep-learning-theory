---
type: paper
title: "Adversarially Robust Generalization Requires More Data"
authors: [Ludwig Schmidt, Shibani Santurkar, Dimitris Tsipras, Kunal Talwar, Aleksander Mądry]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1804.11285"
summary: Proves that in a two-Gaussian model every learning algorithm needs polynomially more samples for robust classification than for standard classification, and reports the same gap on MNIST, CIFAR-10 and SVHN.
review: draft
---

## What it shows

- Defines the Gaussian model of robust classification, a mixture of two spherical Gaussians with one component per class, and the robust classification error, the probability that some point within the allowed perturbation of a fresh input is misclassified (Definitions 1 to 3).
- Proves that a single sample suffices for a linear classifier with classification error at most 1% in that model (Theorem 4), and that the class-weighted mean is robust with 1% error once the number of samples is a large enough multiple of the perturbation radius squared times the square root of the dimension (Theorem 5).
- Proves the matching lower bound for every learning algorithm: for a noise variance of order the square root of the dimension and a class mean drawn from the standard normal, the expected robust error is at least one half, up to a factor $1 - 1/d$, whenever the number of samples is at most of order the perturbation radius squared times the square root of the dimension, divided by the logarithm of the dimension (Theorem 6, proved as Corollary 23). The two bounds leave a factor of at most the logarithm of the dimension.
- Proves that the same gap does not have to occur: in the Bernoulli model on the hypercube a linear classifier needs a number of samples of order the perturbation radius squared times the dimension, divided by the logarithm of the dimension, for robustness, while thresholding each coordinate and then applying the classifier learned from a single sample is robust for every radius below one (Theorems 9 and 10).
- Reports on MNIST, CIFAR-10 and SVHN that, for a fixed robust test accuracy, the number of training samples needed is larger than for the same standard accuracy, and that a fixed thresholding layer reduces the number of samples needed on MNIST (Section 5, Figures 2 and 3).
- Reports on CIFAR-10 that a wide residual network trained against a projected gradient descent adversary still fully fits the training set robustly, but the robust test error is far below it: the model reaches only 47% adversarial test accuracy, about 50% lower than its training accuracy, while its standard test error is about 87%, so the failure of generalization occurs primarily in the robust setting (Section 1.1, Figure 1).

## Limits

The theoretical results are for two specific distributional models, the Gaussian mixture and the Bernoulli model, and the Gaussian lower bound is nearly tight only up to a factor $\log d$; the paper leaves open whether a larger separation than $\sqrt{d}$ is possible. The lower bound applies to $\ell_\infty$ perturbations and to robustness at test time, and the paper says other perturbation sets and other notions of robustness are future work. The Gaussian lower bound is for a parameter $\theta^\star$ drawn from the standard normal, so it is a statement about algorithms that work for most parameters, and the paper says an algorithm could do better on the parameters that correspond to real data by using prior information. The experiments are on MNIST, CIFAR-10 and SVHN with convolutional networks and projected gradient descent training; the paper notes that on CIFAR-10 no method reached more than about 50% robust accuracy at the time.
