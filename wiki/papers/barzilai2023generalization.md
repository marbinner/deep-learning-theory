---
type: paper
aliases: [Barzilai and Shamir 2024]
title: "Generalization in Kernel Regression Under Realistic Assumptions"
authors: [Daniel Barzilai, Ohad Shamir]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024), PMLR 235:3096-3132"
arxiv: "2312.15995"
summary: "Upper bounds on the excess risk of kernel regression with minimal assumptions on the kernel and the inputs, including benign overfitting of dot-product kernels in high dimension."
review: draft
---

> [!notation]
> - $\nu_i$ — the $i$-th largest eigenvalue of the kernel in the order of its Mercer decomposition; the source writes it with a Greek lambda, as this wiki's $\lambda$ is the ridge penalty.
> - $a$ — the exponent of the polynomial eigenvalue decay $\nu_i \approx i^{-1-a}$ of Theorem 4.
> - $\tau$ — the exponent of the input dimension in the high-dimensional regime $d^\tau / n = \Theta(1)$ of Theorem 3, and $\lfloor \tau \rfloor$ its integer part: the highest degree of spherical harmonic the target may carry.
> - $\delta$ — the failure probability of the high-probability bounds.

## What it shows

- Relative perturbation bounds on the eigenvalues of kernel matrices that reveal a self-regularization phenomenon: a heavy tail in the eigendecomposition of the kernel acts as an implicit regularization. The first pair of bounds holds for i.i.d. samples, with the eigenvalues of the covariance in non-increasing order, under the paper's Assumption 1, for every $k \le k'$ in $[n]$, with no Gaussian or sub-Gaussian assumption on the features (Theorem 1); the excess-risk bounds that follow are the ones the paper says hold for any kernel, any amount of regularization, any input dimension and any number of samples. The variance-and-bias bound of Theorem 2 needs the concentration coefficient of equation (13) and the kernel's upper-concentration quantity of Assumption 1, which the paper writes as `\beta_k`, to grow slowly enough that an absolute constant times it and $k \log k$ is at most the sample size.
- In the high-dimensional regime $d^\tau / n = \Theta(1)$ with $\tau \in (0,\infty) \setminus \mathbb{N}$, min-norm regression with a dot-product kernel on the sphere (NTK, Laplace, RBF) has variance tending to zero, and the bias tends to a norm of the target's tail that vanishes whenever the target has no spherical-harmonic components above degree $\lfloor \tau \rfloor$, so benign overfitting (Theorem 3). The non-degeneracy conditions on the eigenvalues of the kernel's spherical-harmonic expansion are made only to avoid degenerate examples; the paper says the argument modifies easily.
- In fixed dimension, a kernel with polynomially decaying eigenvalues $\nu_i \approx i^{-1-a}$, $a > 0$, is nearly tempered: the variance is at most $\sigma^2 \tilde O(n^{2a})$, a bound that holds with probability $1 - \delta - \tilde O(1/\log n)$, and the bias tends to zero at an explicit rate when the target's coefficients decay like a power of the index with an exponent larger than $a$; both need the kernel's concentration quantities of Theorem 1 to be of order one at every index (Theorem 4). Earlier bounds for this setting came from a Gaussian feature assumption or from non-rigorous analysis and gave a variance of order $\sigma^2$; the paper exhibits a Gaussian process kernel of a 3-layer network whose measured variance apparently diverges, which it says suggests those bounds may be overly optimistic (Figure 2).
- For NTKs and the Laplace kernel $\nu_i = \Theta(i^{-1 - 1/(d-1)})$, so the variance bound is $\tilde O(n^{2/(d-1)})$, which is polylogarithmic once $d \gtrsim \log n$.

## Limits

The bounds are upper bounds only: they do not lower-bound the excess risk, so they do not rule out benign or catastrophic behaviour that the bounds do not see. The nearly tempered result is for polynomially decaying spectra with $a > 0$; it does not reach the decay slower than every power law of the benign clause of [[mallinar2022benign]]. The paper's own Figure 1 shows what it does reach: the variance of unregularized kernel regression decays as the input dimension grows, for the polynomial kernel and the 3-layer NTK on the sphere, the multiple descent of Theorem 3. The paper argues that the Gaussian and sub-Gaussian feature assumptions of earlier works, on which the classification of Mallinar et al. (2022) rests, fail for common kernels: for the Gaussian kernel with Gaussian inputs the eigenfunctions are Hermite polynomials whose moments of order three and above diverge, and for dot-product kernels on the sphere the eigenfunctions are spherical harmonics whose third moments diverge even in dimension three.