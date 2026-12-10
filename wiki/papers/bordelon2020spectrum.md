---
type: paper
title: "Spectrum Dependent Learning Curves in Kernel Regression and Wide Neural Networks"
authors: [Blake Bordelon, Abdulkadir Canatar, Cengiz Pehlevan]
year: 2020
venue: "International Conference on Machine Learning, PMLR 119:1024-1034"
arxiv: "2002.02561"
summary: Learning curves of kernel regression and wide neural networks from the kernel spectrum, by a continuous approximation and a replica calculation that give the same implicit per-mode error.
review: draft
---

## What it shows

- An implicit closed-form expression for the generalization error of each kernel eigenmode of [[Kernel ridge regression]] as a function of the sample size, in terms of the eigenvalues of the kernel integral operator and of the target's coefficients in the kernel's feature basis (Proposition 3, equations (21) to (23)), derived from a continuous approximation of the effect of adding one sample (equation (17)) and, independently, from a replica calculation (Section 2.3); the two methods give identical learning curves.
- The spectrum organizes the learning: the marginal sample causes a greater relative reduction of the error of modes with larger eigenvalues (equation (26), proved in SI Section 6), so a monotonically decaying spectrum is an inductive bias that fits low frequencies first (Section 3.1).
- For dot-product kernels on the unit sphere, in the limit $d \to \infty$ with sample size a fixed power of $d$, the per-mode error has three learning stages: modes of degree below the power are perfectly learned, modes of the power decay as the inverse square of the samples per mode, and modes above the power are not yet learned (equation (30), SI Section 9).
- For power-law spectra decaying as $\rho^{-q}$ and target power decaying as $\rho^{-a}$ in the mode index $\rho$, the total error falls as a power law in the sample size, with the exponent the smaller of $a-1$ and $2q$ for ridgeless regression and that smaller quantity divided by $q$ for explicitly regularized regression, beyond the sample size $\lambda^{-1/(q-1)}$ (SI Section 4, equation (SI.43)); the ridgeless scaling agrees with an independent derivation by Spigler, Geiger and Wyart.

> [!notation]
> - $\rho$ — the index of the modes of the kernel, ordered by decreasing eigenvalue; the source writes it as a symbol of its own.
> - $a$ — the exponent of the power-law decay of the target's power in the modes.
> - $q$ — the exponent of the power-law decay of the kernel's eigenvalues.
- The correspondence between gradient flow on an infinitely wide network and ridgeless kernel regression with the neural tangent kernel (equations (31) to (33)) lets the same formulas predict the learning curves of wide networks; the paper compares them with NTK regression and with finite-width network training on synthetic spherical targets, with Gaussian kernel regression, and on MNIST with a discrete measure and kernel PCA (Section 4).

## Limits

- The per-mode error is an approximation: the continuous approximation averages numerator and denominator of a Woodbury update separately (Section 2.2), and the replica calculation uses a finite-size saddle point under a symmetry ansatz (Section 2.3); the paper notes that the independence of the mode errors of the other target modes is an artifact of the approximation scheme (comment after equation (23)).
- The learning stages and the power-law scalings are asymptotic limits: the input dimension growing at fixed power for the stages, and the sample size growing for the power laws, with the sums over modes replaced by integrals (SI Section 4).
- The dot-product and spherical-harmonic analysis needs inputs uniform on the unit sphere and a dot-product kernel (Section 3).