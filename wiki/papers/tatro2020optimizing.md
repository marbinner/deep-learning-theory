---
type: paper
title: "Optimizing Mode Connectivity via Neuron Alignment"
authors: [N. Joseph Tatro, Pin-Yu Chen, Payel Das, Igor Melnyk, Prasanna Sattigeri, Rongjie Lai]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2009.02439"
summary: Aligns the neurons of two networks by correlation before fitting a connecting curve, proves that the aligned permutation gives a tighter loss bound, and measures better curves on three image datasets.
review: draft
---

## What it shows

- Defines neuron alignment as a bipartite matching between the channels of two networks, chosen to minimize a cost such as the distance between their activations, and solves the assignment problem with the Hungarian algorithm (Section 2.2 and Algorithm 1).
- Proves Theorem 3.1: for feed-forward networks with a Lipschitz activation and a Lipschitz loss, or a continuous loss with a bounded input distribution, the optimal curve found after aligning the pre-activations by expected $L_2$ distance has a tighter upper bound on its average loss than the optimal curve found without alignment (Section 3.1 and Appendix C).
- Reports that aligned curves outperform unaligned curves on CIFAR-10, CIFAR-100 and Tiny ImageNet for TinyTen, ResNet32 and GoogLeNet, and that alignment of post-activations by correlation outperforms alignment of pre-activations by $L_2$ distance (Section 4 and Figure 2).
- Applies the same alignment to adversarially trained models and reports that the robust loss barrier between them is greatly reduced, yielding more accurate robust models along the path (Section 5).
- Shows that proximal alternating minimization, started from the aligned permutation, reaches a nearly locally optimal permutation, and that the alignment computed from a subset of the training data is stable across subset sizes (Section 3.1 and Appendix E).

## Limits

The theorem bounds the average loss of the best curve found with and without alignment; it does not show that the bound is tight, and the paper discusses the conditions for tightness separately. The experiments cover three architectures and three image datasets, and the alignment uses a subset of the training data. The method aligns networks of the same architecture; it does not merge models of different sizes.
