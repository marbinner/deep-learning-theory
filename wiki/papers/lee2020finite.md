---
type: paper
title: "Finite Versus Infinite Neural Networks: an Empirical Study"
authors: [Jaehoon Lee, Samuel S. Schoenholz, Jeffrey Pennington, Ben Adlam, Lechao Xiao, Roman Novak, Jascha Sohl-Dickstein]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2007.15801"
summary: A large empirical study on CIFAR-10 of finite-width networks against their infinite-width Gaussian process and tangent kernel limits, finding that the equivariance of a convolutional network is only exploited far from the kernel regime.
review: draft
---

A study of when the performance of finite-width networks and of their infinite-width limits — the [[Neural network Gaussian process|NNGP]] and the [[Neural tangent kernel|NTK]] — agree and when they do not, on CIFAR-10, with FCN, CNN-VEC (convolutional with a vectorized readout, so equivariant but not invariant) and CNN-GAP (convolutional with global average pooling, so invariant) architectures, both standard and NTK parameterizations, and with interventions that break the kernel correspondence (large learning rate, weight decay, underfitting, centering, ensembling).

## What it shows

- Kernel methods outperform finite fully connected networks, but underperform finite convolutional networks (Abstract, §3.1).
- NNGP kernels frequently outperform NTK kernels (§3.2).
- Large learning rates and weight decay break the correspondence between finite networks and kernels; for the equivariant CNN-VEC with the standard parameterization a large learning rate gives a boost of about 5%, the paper's own number for that architecture alone, which it gives in the text of §3.4 rather than in Table S1, the latter carrying the accuracies. Weight decay improves performance by 1-2% for all architectures and parameterizations.
- Equivariance is "only beneficial for narrow networks far from the kernel regime": the authors conjecture that equivariance can only be leveraged far from the kernel regime, and in a controlled test a wide equivariant network degrades under crop and translation perturbations as fast as a fully connected one, while a narrow one with weight decay falls off much slower (§3.11, Figure 10).

## Limits

Most of what it shows is measured on one dataset, CIFAR-10, though a few claims are checked on CIFAR-100 and Fashion-MNIST (§2). The claim about equivariance is a conjecture of the authors plus one controlled experiment (§3.11), not a theorem, and it is about whether equivariance is exploited, not about the mechanism of any gap.
