---
type: paper
aliases: [Mallinar et al. 2022]
title: "Benign, Tempered, or Catastrophic: A Taxonomy of Overfitting"
authors: [Neil Mallinar, James B. Simon, Amirhesam Abedsoltan, Parthe Pandit, Mikhail Belkin, Preetum Nakkiran]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2207.06569"
summary: Names tempered overfitting as the case between benign and catastrophic, defines the three classes and the noise profile, and proves which one kernel regression falls into.
review: draft
---

## What it shows

- Divides every learning procedure into three classes by the limit of its expected test risk as the sample size grows — benign, tempered or catastrophic — and defines the noise profile, the limit of the expected risk as a function of the level of artificial label noise (Section 2).
- Places known methods in the three classes: early-stopped networks and ridge regression are benign, the Laplace kernel and the ReLU neural tangent kernel ridgeless are tempered, and the Gaussian kernel ridgeless and critically parameterized regression are catastrophic (Table 2, Section 3).
- Proves the three-way split of kernel regression (Theorem 3.1): a positive ridge parameter, or a spectrum that decays like $i^{-1}$ times a power of a logarithm that tends to infinity, gives a limit equal to the noise variance; a power-law spectrum with no ridge gives a limit of the exponent of the power law times the noise variance; a decay at least as fast as $i^{-\log i}$ gives an infinite limit.
- Reports the noise profiles of wide ResNets trained to interpolation on CIFAR-10 and of early-stopped ResNets on SVHN, which the authors read as tempered and benign respectively, and the time dynamics of one network, which is benign early in training and tempered late (Section 4).

## Limits

The theorems are about the expected test error under the closed-form risk estimate of kernel regression, which the paper takes from a statistical-physics calculation and calls nonrigorous; the proof rests on a universality assumption that the eigenfunctions may be replaced by Gaussian ones (Appendix A), and the paper's own Limitations section says it ought to be checked for each kernel. The results for deep networks are empirical, on datasets of at most moderate size, and the paper says the theory of shallow networks and of wide networks with NTK or mean-field parameterization is still to be written.
