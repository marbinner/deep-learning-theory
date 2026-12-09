---
type: paper
title: "The Full Spectrum of Deepnet Hessians at Scale: Dynamics with SGD Training and Sample Size"
authors: ["Vardan Papyan"]
year: 2018
venue: arXiv preprint
arxiv: "1811.07062"
summary: Approximates the spectrum of the Hessian of deep networks with tens of millions of parameters trained on real data, and attributes its outliers and bulk to parts of the Gauss-Newton decomposition.
review: draft
---

## What it shows

- Implements Lanczos-based approximations of the spectral density of the Hessian (FastLanczos and LanczosApproxSpec) and of its top eigenspace (SubspaceIteration), which make the spectrum of a network with tens of millions of parameters computable on a single GPU.
- Confirms on VGG11 trained on MNIST, CIFAR10 and other datasets that the Hessian exhibits a bulk-and-outliers structure, with the number of outliers approximately equal to the number of classes.
- Attributes the outliers of the Hessian to its Gauss-Newton component, the positive part of the decomposition, and most of the energy of its bulk to the other component (Figures 2 and 3).
- Documents the dynamics of the spectrum with training epoch and sample size, and of a three-level hierarchical structure in the second component (Figures 6 and 7).
- Reports that the tail of the spectrum of the second component follows a power law rather than a Marchenko-Pastur distribution, and cannot originate from Wigner's semicircle law or other classical random matrix distributions (Figure 4).

## Limits

The findings are numerical: the approximations are estimates of the spectral density, not the spectrum itself, and the ghost eigenvalues of the Lanczos method are removed by reorthogonalization of a kind that the paper's approximation does not perform. The attribution of outliers and bulk is read off comparisons of spectra, not proved. The paper studies trained deep convolutional networks on image datasets; it says nothing about the training dynamics beyond the epochs it measures, and no theorem links the spectrum to generalization.
