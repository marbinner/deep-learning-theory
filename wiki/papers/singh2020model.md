---
type: paper
title: "Model Fusion via Optimal Transport"
authors: [Sidak Pal Singh, Martin Jaggi]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "1910.05653"
summary: Fuses several trained networks into one by aligning their neurons layer by layer with optimal transport and averaging the aligned weights, without retraining.
review: draft
---

## What it shows

- Proposes a layer-wise fusion algorithm that treats the neurons of a layer as the support of a probability measure, computes an optimal transport map between the measures of two models using activations or incoming weights as the ground metric, and averages the aligned weights (Section 4).
- Interprets the fused weights as a Wasserstein barycenter of the layer-wise measures of the parent models (Section 3 and Section 4).
- Reports one-shot fusion of networks trained on heterogeneous non-i.i.d. data, significantly outperforming vanilla averaging, for VGG11, ResNet18 and multilayer perceptrons on CIFAR-10, CIFAR-100 and MNIST (Section 5).
- Extends the procedure to more than two models, to models of different widths, and to structured pruning, and reports that moderate fine-tuning after fusion can serve as a replacement for an ensemble (Section 4 and Section 5).

## Limits

The alignment is soft rather than a permutation, and the layer-wise procedure is greedy: each layer is matched after the previous ones, with no joint optimization over all layers. The presentation ignores bias parameters, which are set to zero in all experiments and left for future work, and the ResNet18 experiments skip batch normalization (Appendix S1.1); fusion without fine-tuning does not match an ensemble. The evidence is empirical on the listed architectures and datasets.
