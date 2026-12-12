---
type: paper
title: "Deep Ensembles: A Loss Landscape Perspective"
authors: [Stanislav Fort, Huiyi Hu, Balaji Lakshminarayanan]
year: 2019
venue: "arXiv preprint"
arxiv: "1912.02757"
summary: Measures the diversity of functions found by independent training runs and by sampling around one run, and argues that deep ensembles work because independent initializations explore different modes in function space.
review: draft
---

## What it shows

- Checkpoints along one training trajectory are similar to each other in weight space and in prediction, while networks trained from different random initializations are about as dissimilar in prediction as any other pair, and essentially orthogonal in weight space (Section 4.1, Figures 2 and 3).
- Functions sampled from subspaces built around one trained solution — Monte Carlo dropout, diagonal Gaussian, low-rank Gaussian and random subspace sampling — stay in the prediction-space neighbourhood of that solution and do not overlap with the functions of another independently trained run (Section 4.2, Figure 4).
- In the diversity–accuracy plane, independently initialized and optimized networks achieve a better trade-off than the four subspace sampling methods, and the separation grows on the harder dataset and the more powerful network (Section 4.3, Figures 6 and 7).
- Ensembling predictions over independently trained networks and sampling within each trajectory give complementary benefits, and the benefit of ensembling is higher when it averages over more diverse solutions (Section 5, Figure 8).
- On CIFAR-10-C and [[ImageNet-C]] the ensemble and subspace methods also give complementary benefits; on CIFAR-10-C the Jensen–Shannon divergence between samples is highest for independent initializations, and the gap to the subspace methods is larger under dataset shift (Section 5, Figures 9 and 10).
- Cyclic stochastic gradient MCMC, which is designed to explore several modes, produces a statistically significantly less diverse set of functions than independently initialized deep ensembles on CIFAR-10 and CIFAR-100 with ResNet-18 (Appendix C, Figure S5).

## Limits

The paper reports experiments, not a theorem: it does not prove that independent initializations reach different modes, and it measures diversity by disagreement of predictions alongside cosine similarity in weight space. The experiments cover CIFAR-10, CIFAR-100 and ImageNet with several convolutional and residual architectures; the CIFAR experiments use Adam, the ImageNet experiment uses momentum, and a check that the trends hold for SGD is not shown (Section 3). The claim that diversity explains the performance of deep ensembles is the authors' hypothesis, supported by the experiments on their own benchmarks.