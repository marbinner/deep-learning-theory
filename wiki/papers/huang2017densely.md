---
type: paper
title: "Densely Connected Convolutional Networks"
authors: [Gao Huang, Zhuang Liu, Laurens van der Maaten, Kilian Q. Weinberger]
year: 2017
venue: "CVPR 2017"
arxiv: "1608.06993"
summary: Introduces the DenseNet, in which every layer takes the concatenated feature maps of all earlier layers as input, and reports that it trains to hundreds of layers with fewer parameters than a residual network of comparable accuracy.
review: draft
---

## What it shows

- Defines dense connectivity: the $\ell$-th layer receives the feature maps of all preceding layers, concatenated rather than summed, and passes its own feature maps to all subsequent layers (Section 3, Eq. (2)). An $L$-layer network then has $L(L+1)/2$ direct connections instead of $L$.
- Proposes the growth rate $k$, the number of feature maps each layer adds, and the composite function BN-ReLU-Conv for the layer transformation; the bottleneck variant adds a $1\times1$ convolution producing $4k$ feature maps, and the compression variant reduces the feature maps at each transition layer by a factor $\theta$ (Section 3).
- Reports on CIFAR-10, CIFAR-100, SVHN and ImageNet that DenseNets reach error rates at or below the state of the art with fewer parameters and less computation than residual networks of comparable accuracy; a 250-layer DenseNet-BC has 15.3M parameters (Section 4.3).
- Reports that DenseNets require about one third of the parameters of a residual network for the same accuracy on CIFAR-10+, and that a DenseNet-BC with 0.8M parameters reaches an accuracy comparable to a 1001-layer pre-activation ResNet with 10.2M parameters (Section 5, Figure 4).

## Limits

- The paper states no theorem. Its account of the accuracy gains is offered as an explanation, not proved: implicit deep supervision ("One explanation ... may be"), feature reuse, for which the heat map of the average absolute weights is offered in support, and a regularizing effect of the dense connections, which the paper reports as an observation (Sections 1 and 5).
- The experiments are on image classification with convolutional networks only; the paper does not test dense connectivity on other architectures or tasks.
- On ImageNet the DenseNets reuse the hyperparameters tuned for ResNets, which the paper says may understate their performance (Section 4.4).
