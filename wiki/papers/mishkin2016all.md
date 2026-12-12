---
type: paper
title: "All you need is a good init"
authors: [Dmytro Mishkin, Jiri Matas]
year: 2016
venue: "International Conference on Learning Representations (ICLR) 2016"
arxiv: "1511.06422"
summary: "Proposes layer-sequential unit-variance (LSUV) initialization: orthonormal weights rescaled layer by layer on a mini-batch so that each layer's output has variance one, and reports that very deep networks train with it."
review: draft
---

## What it shows

- Proposes LSUV initialization, which pre-initializes every convolution or fully connected layer with orthonormal matrices and then, from the first layer to the last, scales each layer's weights by the inverse square root of the variance of its output on a mini-batch, so that every layer's output has unit variance (Abstract, Section 3, Algorithm 1).
- Reports that LSUV trains very deep FitNets and residual networks with maxout, ReLU-family and tanh activations, and trains CaffeNet and GoogLeNet on ImageNet, and gives test accuracies on MNIST, CIFAR-10/100 and ImageNet that are at or near the state of the art of the time (Sections 4 and 5).
- Reports that the method is at least as fast as FitNets and Highway training (Abstract) and that an LSUV-initialized FitNet is about as accurate as a batch-normalized one on CIFAR-10, while cautioning that this does not show that batch normalization can always be replaced by initialization (Section 5.2).

## Limits

- The method is a procedure whose scale is measured on data, not a theorem about trained networks; the paper reports experiments on the architectures of Table 1 and does not derive a guarantee.
- The comparison with batch normalization is on CIFAR-10 with FitNet-4; the paper says it does not claim that batch normalization can always be replaced by proper initialization, especially on large datasets such as ImageNet (Section 5.2).
- On CaffeNet the LSUV-initialized network is overtaken by the standard initialization and ends 1.3% lower in precision, an effect the paper says it has no explanation for (Section 5.3).
