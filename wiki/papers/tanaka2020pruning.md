---
type: paper
title: "Pruning neural networks without any data by iteratively conserving synaptic flow"
authors: [Hidenori Tanaka, Daniel Kunin, Daniel L. K. Yamins, Surya Ganguli]
year: 2020
venue: Advances in Neural Information Processing Systems 33 (NeurIPS 2020)
arxiv: "2006.05467"
summary: Proves that gradient-based pruning scores are conserved through the network, explains layer collapse by that conservation, and designs a data-free iterative pruning algorithm that avoids it.
review: draft
---

## What it shows

- Defines synaptic saliency, the Hadamard product of the gradient of a scalar with the parameters, a class closely related to the scores of SNIP and GraSP and containing the squared magnitude score.
- Proves neuron-wise and network-wise conservation of synaptic saliency for feedforward networks with continuous homogeneous activations.
- Argues from the conservation law that the average score of a layer is inversely proportional to its size, so that single-shot gradient-based pruning removes the largest layer first, and reports that SNIP, GraSP, magnitude and random pruning all collapse a layer of VGG-19 on ImageNet at high compression.
- Proves that iterative, positive, conservative scoring with global masking reaches maximal critical compression, the largest compression at which no layer is emptied.
- Introduces Iterative Synaptic Flow Pruning (SynFlow), which scores each parameter by its contribution to the $\ell_1$ path norm of the network and uses no data, and reports that it matches or beats SNIP, GraSP, magnitude and random pruning on VGG and ResNet models on CIFAR-10, CIFAR-100 and TinyImageNet at compression ratios up to $10^4$.

## Limits

- The conservation laws are proved for feedforward networks with continuous homogeneous activations; batch normalization is treated separately in an appendix.
- The experiments are image classification; the paper does not test language models or other modalities.
- SynFlow's guarantee is about avoiding layer collapse, not about matching the accuracy of the dense network at every sparsity.
