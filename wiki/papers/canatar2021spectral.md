---
type: paper
title: "Spectral Bias and Task-Model Alignment Explain Generalization in Kernel Regression and Infinitely Wide Neural Networks"
authors: [Abdulkadir Canatar, Blake Bordelon, Cengiz Pehlevan]
year: 2021
venue: "Nature Communications 12:3455"
arxiv: "2006.13198"
doi: 10.1038/s41467-021-23103-1
summary: A replica calculation of the typical generalization error of kernel regression for any kernel and data distribution, and the spectral bias, task-model alignment and non-monotonicity it explains.
review: draft
---

## What it shows

- A closed-form expression for the typical generalization error of [[Kernel ridge regression]] for any kernel and data distribution, as a function of the sample size, of the eigenvalues and eigenfunctions of the kernel, and of the alignment of the target with the kernel's eigenfunctions (equation (4)), derived by the replica method with a Gaussian approximation to the average over the dataset and a replica-symmetric ansatz (Methods).
- The error decomposes into modal errors ordered by the kernel's eigenvalues in the noiseless case: a mode with a larger eigenvalue has a smaller error at every sample size (equation (5), proved in Methods), and the target enters the normalized error only through its cumulative power distribution, the proportion of the target's power in the top modes: targets with a higher cumulative power distribution learn faster, a measure the paper names task-model alignment (equation (6), Methods).
- The bias of the estimator approaches the target monotonically, so non-monotonicity of the learning curve comes from the variance alone (Results, first section).
- In the white band-limited model, with $N$ equal nonzero eigenvalues and the sample size and $N$ growing with their ratio held fixed, the generalization error is given explicitly (equation (7)); with noise there is a first-order phase transition at the interpolation point where the sample size equals $N$, the error is non-monotonic exactly when the noise satisfies equation (8), and the optimal ridge parameter equals the noise variance (Results, band-limited section).

> [!notation]
> - $N$ — the number of nonzero eigenvalues of the kernel in the white band-limited model, the dimension of the feature space the kernel spans.
- For rotationally invariant kernels on spherically symmetric data, the spectrum is degenerate in the degree of the spherical harmonics, and the limit of large sample size and large input dimension with the samples per degeneracy held fixed gives one learning stage per degeneracy, each a band-limited problem with effective noise and effective ridge parameter (equation (9)); each stage can show its own peak, and the optimal effective regularization equals the effective noise (equation (10)).
- Applications: the theory predicts learning curves on MNIST and CIFAR-10 with a two-layer neural tangent kernel and with a Gaussian RBF kernel, computed from the kernel's eigendecomposition on the dataset (an uncentered kernel PCA problem), and explains why digit discrimination 0 versus 1 is learned faster than 8 versus 9 through the cumulative power distribution (Results, real datasets).
- The correspondence between training an infinitely wide network by gradient descent on a squared loss and ridgeless kernel regression with the neural tangent kernel (Results, dot-product section) extends the predictions to infinitely wide networks.

## Limits

- The formula describes the typical behavior in a thermodynamic limit in which the sample size grows; the paper reports that it fits average learning curves well at finite sample sizes, from a few samples up (Results, first section).
- The derivation uses a Gaussian approximation to the average over the dataset and a replica-symmetric ansatz, which the paper notes were validated by the fit to experiments but not proved (Discussion).
- Computing the predicted curves needs the eigendecomposition of the kernel on the full dataset, which is computationally costly (Discussion), and the applicability to state-of-the-art networks is limited by the kernel regime (Discussion).
- The solvable models are idealizations: a white band-limited spectrum, and rotationally invariant kernels on spherically symmetric data in the limit of large input dimension.