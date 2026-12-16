---
type: paper
title: "Normalized Flat Minima: Exploring Scale Invariant Definition of Flat Minima for Neural Networks using PAC-Bayesian Analysis"
authors: [Yusuke Tsuzuku, Issei Sato, Masashi Sugiyama]
year: 2019
venue: "International Conference on Machine Learning (ICML 2020), PMLR 119:9636-9647"
arxiv: "1901.04653"
summary: Derives scale-invariant normalized sharpness measures from a PAC-Bayesian analysis, first per weight matrix and then per row and column, and tests them empirically.
review: draft
---

## What it shows

- Starting from a PAC-Bayesian bound, the paper notes that the trace of the Hessian is the second-order term of the loss under an isotropic Gaussian posterior, and that using one prior variance for all parameters causes the same scale dependence as the flatness measures criticized by Dinh et al. (Section 3).
- Matrix-normalized sharpness (Equation 13) sums over layers the square root of the product of the squared Frobenius norm of a layer's weight matrix and the corresponding Hessian block trace. It is invariant to the layerwise rescaling of Dinh et al. (2017), where one layer is multiplied by a factor and another divided by it (Section 4.2).
- Normalized sharpness (Equation 17) replaces the single variance per matrix with a product of row and column variance parameters and minimizes the second-order loss plus a parameter penalty over them for each weight matrix. The source says this new definition provides improved invariance over matrix-normalized sharpness, and its conclusion says the measure is invariant to transformations from which earlier flatness definitions suffered (Sections 5.1 and 5.2, Conclusion).
- The paper shows that matrix-norm capacity bounds also suffer from a row and column scaling dependence, and introduces the row and column variance parameters in response (Sections 5.1 and 5.2).
- On MLPs and LeNet on MNIST and LeNet and a 16-layer Wide ResNet on CIFAR-10, trained 100 times for each pair with random-label fractions from 0 to 1 and with Adam, normalized sharpness distinguishes models trained on random labels better than the Hessian trace and the weight norm (Section 6, Figures 1, 3 and 4). The source reports correlation coefficients of 70.8 for the trace of the Hessian and 91.1 for normalized sharpness with the accuracy gap (Introduction).
- The computation of normalized sharpness is a convex optimization over the row and column variance parameters after reparametrization, and the paper gives a gradient-descent procedure for it (Section 5.3, Algorithm 1).

## Limits

- The theoretical connection is PAC-Bayesian; the measure is motivated by a bound rather than shown to predict test error for every optimizer or architecture.
- The experiments vary the fraction of random labels on fixed architectures and use Adam with one learning rate; they do not compare across optimizers or across datasets beyond MNIST and CIFAR-10.
- The paper notes that the choice of surrogate loss matters, and uses a normalized-softmax-cross-entropy loss for the sharpness calculation; it says the connection requires Gaussian priors and posteriors.
- The row and column optimization can be numerically unstable, and the source mentions that a practical solution trades away some reparameterization invariance (as noted by Petzka et al., Appendix A, Related Work).
