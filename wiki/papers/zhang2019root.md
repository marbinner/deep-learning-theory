---
type: paper
title: "Root Mean Square Layer Normalization"
authors:
  - Biao Zhang
  - Rico Sennrich
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1910.07467"
summary: Introduces root mean square layer normalization (RMSNorm), which divides the summed inputs of a layer by their root mean square without subtracting the mean, and its partial variant.
review: draft
---

## What it shows

- It defines root mean square layer normalization, RMSNorm, which regularizes the summed inputs of a layer by their root mean square alone, with a gain and without subtracting the mean (Section 4, Eq. 4); when the mean of the summed inputs is zero it is exactly layer normalization, and the experiments report that removing the mean does not hurt (Section 4; Section 6).
- It derives the re-scaling invariance (Section 4.1, Eqs. 5 to 7): because the root mean square is homogeneous of degree one, the output of a normalized layer is unchanged when the whole weight matrix or the input is scaled by a positive factor. It is not invariant to such a scaling of individual weight vectors, and it is not invariant to shifts, because the mean is not removed.
- It analyses the gradients (Section 4.2, Eqs. 8 to 10): the gradients with respect to the gain and the bias are invariant to scaling the input and the weight matrix, and the gradient with respect to the weight matrix is invariant to input scaling but negatively correlated with weight-matrix scaling, which the paper describes as an implicit learning-rate adaptor.
- It proposes partial RMSNorm, pRMSNorm, which estimates the root mean square from the first `p` per cent of the summed inputs and keeps the same invariances (Section 5); it is a biased estimate of the root mean square, and the paper says that pRMSNorm approximates RMSNorm in theory, but that it observes gradient instability, where the gradient tends to explode with small `m`, while in practice models with pRMSNorm converge at `p` set to 6.25%.
- In experiments it reports quality comparable to layer normalization with speedups of 7% to 64% on WMT14 English-German with a GRU-based RNNSearch and a Transformer, CNN/Daily Mail with an attentive reader, Microsoft COCO with an order-embedding model and CIFAR-10 with ConvPool-CNN-C (Section 6). On CIFAR-10 its test error was 8.83% against 10.49% for layer normalization and 8.25% for batch normalization, and the paper reports that layer normalization generalizes worse than batch normalization and weight normalization on images (Section 6.4).

## Limits

- The speedups are measured with TensorFlow, Theano and PyTorch on a TITAN X, a Tesla V100 and a GeForce RTX 2080 Ti, and the source says that actual speed improvements depend on the framework, the hardware, the architecture and the relative cost of other components (Section 7).
- pRMSNorm is cheaper in theory but was not consistently faster in the implementations the paper tried (Section 7).
- The paper proves no convergence or generalization theorem: the invariances and gradient identities of Sections 4.1 and 4.2 are algebraic, and the rest is the experiments on the tasks above.