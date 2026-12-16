---
type: paper
title: "A Fine-Grained Spectral Perspective on Neural Networks"
authors: [Greg Yang, Hadi Salman]
year: 2019
venue: "arXiv preprint"
arxiv: "1907.10599"
summary: Studies the spectra of the conjugate kernel and the neural tangent kernel of infinitely wide multilayer perceptrons on the Boolean cube, the sphere and the Gaussian, relating them to simplicity bias and the depth that best learns a target.
review: draft
---

## What it shows

- Defines the conjugate kernel (CK) of a multilayer perceptron in the NTK parameterization by the recursion `\Sigma^1 = \sigma_w^2 (n^0)^{-1} <x,x'> + \sigma_b^2`, `\Sigma^l = \sigma_w^2 V_\phi(\Sigma^{l-1}) + \sigma_b^2`, where `V_\phi` takes a kernel to the kernel of the activation applied to a Gaussian process with that kernel (Section 2, Eq. (CK)); `\Sigma^L` is the conjugate kernel, also called the neural network Gaussian process kernel, and is the kernel of a linear model trained on the embedding of the last hidden layer at random initialization.
- Proves that for the CK or the NTK of a multilayer perceptron with a polynomially bounded activation, the `k`th largest unique eigenvalue `\kappa_{d,k}` over the uniform Boolean cube, the uniform sphere or the standard Gaussian corresponds, for sufficiently large `d`, to an eigenspace of dimension `d^k/k! + o(d^k)` and satisfies `lim_{d\to\infty} d^k \kappa_{d,k} = \Phi^{(k)}(0,1,1)` (Theorem 3.1).
- Proves that on the `d`-dimensional Boolean cube every Fourier monomial `\chi_S` is an eigenfunction of a neural kernel, with an eigenvalue `\mu_{|S|}` that depends only on the degree `|S|` (Theorem 3.2).
- Proves the weak spectral simplicity bias: for the CK or the NTK of a multilayer perceptron on the Boolean cube the eigenvalues `\mu_k` are nonincreasing across the even degrees and across the odd degrees separately (Theorem 4.1).
- Explains the simplicity bias of random networks found by Valle-Pérez et al. (2018) through the CK spectrum: for ReLU with `\sigma_w^2 = \sigma_b^2 = 2` the degree-0 eigenspace accounts for more than 80% of the variance of a two-layer network, while for erf with `\sigma_b = 0` the even-degree eigenvalues vanish and a 32-layer erf network with `\sigma_w^2 = 4` has all its nonzero eigenvalues — those associated to odd degrees — equal, a white noise on odd functions (Section 4, Figure 1(b)).
- Predicts and verifies by experiments on polynomials of degree up to 6 on `{±1}^{128}` that the depth minimizing the validation loss grows with the degree of the target, and that the best validation loss correlates inversely with the fractional variance of the kernel's degree-`k` eigenspace (Section 5, Figures 2 and 3).
- Predicts a maximal nondiverging learning rate for SGD of about `1/\Phi(0)` from the spectrum of the NTK, and verifies it on MNIST and CIFAR-10 (Section 7).

## Limits

- The spectral theorems are proved for the Boolean cube with the uniform measure and carried to the sphere and the Gaussian by high-dimensional approximation; the results on real data and on the growth of the optimal depth with the degree are numerical experiments, not theorems.
- The paper works in the infinite-width limit of the NTK parameterization, where the CK is the covariance of the Gaussian process limit; it does not give finite-width guarantees.
- The venue of the paper as of the version read is an arXiv preprint; no journal or proceedings version was found.