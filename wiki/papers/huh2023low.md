---
type: paper
title: "The Low-Rank Simplicity Bias in Deep Networks"
authors: [Minyoung Huh, Hossein Mobahi, Richard Zhang, Brian Cheung, Pulkit Agrawal, Phillip Isola]
year: 2023
venue: "Transactions on Machine Learning Research"
arxiv: "2103.10427"
summary: Reports that deeper networks, linear and non-linear, map data to lower-effective-rank embeddings at initialization and at convergence, under many optimizers, and that linear over-parameterization improves image classification.
review: draft
---

## What it shows

- Deep networks (linear and non-linear) are biased towards low effective rank embeddings: the effective rank of the cosine Gram matrix of the features decreases with the number of layers, at random initialization (Observation 3.1) and after training with gradient descent on least squares (Observation 3.2).
- The bias is not specific to gradient descent: it persists under momentum, ADAM, L-BFGS, CMA-ES and random search (Observation 3.3), and it is not explained by initialization: re-initializing a shallow network with the layer distribution of a deep one still leaves depth in control of the effective rank of the converged solution (Observation 3.4).
- Deep networks trained by gradient descent struggle to fit high-rank linear functions: on least-squares tasks of rank up to 64, deeper ReLU networks reach a higher training loss than shallow ones (Figure 3).
- In the limit of infinite width, the effective rank of a product of i.i.d. Gaussian matrices decreases with the number of factors (Theorem 3.1, from random matrix theory).
- Linear over-parameterization of the layers of a network, which leaves its function class unchanged, improves classification on CIFAR10, CIFAR100 and ImageNet, and beats explicit rank regularizers such as the nuclear norm and effective rank penalties (Tables 1 to 3).
- Conjecture 3.1 states the explanation the authors propose: deeper networks devote a greater proportion of parameter space to low-rank embeddings.

## Limits

The main observations are empirical. Theorem 3.1 is asymptotic in the width and for i.i.d. Gaussian weights, and the paper says its theory "depends on many assumptions, such as infinite width networks and the distribution of the weights". The classification gains are reported for the architectures and expansion factors tried, and the paper reports that beyond ResNet34 linear over-parameterization does not help. The comparisons on non-linear networks are made at zero training error or at equal functional capacity, and the Gram matrix of a non-linear network is not the rank of a map.