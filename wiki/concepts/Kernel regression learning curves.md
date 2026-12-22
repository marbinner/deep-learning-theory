---
type: concept
summary: "Closed-form predictions of test error from the kernel's spectrum and the target's alignment with it."
home: "[[Generalization]]"
prerequisites: ["[[Kernel ridge regression]]", "[[Ridge estimator]]"]
frameworks: ["[[Statistical mechanics of learning]]"]
models: ["[[Kernel ridge regression]]"]
explains: ["[[Spectral bias]]", "[[Double descent]]"]
status: partial
review: draft
---

> [!claim]
> The test error of kernel ridge regression is, in the limit of a large sample, a sum over the eigenmodes of the kernel: each mode's error is a function of its eigenvalue, the sample size and the ridge penalty alone, and the target enters only through its power in each mode. The spectrum decides the order in which modes are learned, the target's alignment with the spectrum decides how fast the error falls, and noise turns the learning curve non-monotonic.

**Kernel regression learning curves** are the closed-form predictions of the test error of [[Kernel ridge regression]] as a function of the sample size, derived from the spectrum of the kernel and the alignment of the target with it, in [[bordelon2020spectrum]] and [[canatar2021spectral]]. The two papers derive the same per-mode error by two routes — a continuous approximation of the effect of adding one sample, and a replica calculation — and the routes agree. The prediction has three parts. The error of each eigenmode of the kernel depends only on its eigenvalue, the sample size and the penalty, not on the target: modes with larger eigenvalues are learned faster, which is the [[Spectral bias]] of kernel regression. The target enters only through the proportion of its power in the top modes, the **task-model alignment** the source names, and a target with more power in the top modes has a lower error at every sample size. And with label noise the error is non-monotonic in the sample size, a [[Double descent]] peak whose height is set by the noise and whose location is shifted by the penalty. The formulas are heuristic — a replica calculation and a continuous approximation, not a theorem — but they predict learning curves on real datasets with remarkable accuracy, from a few samples up.

## Intuition

The fit of kernel ridge regression lives in the feature space of the kernel, and the kernel's eigenmodes are the natural coordinates of that space: the integral operator of the kernel acts on each eigenfunction by one eigenvalue, and the target decomposes into the same eigenfunctions. Learning is then estimation of one coefficient per mode from the data, and the eigenvalue decides how much data each coefficient needs. A mode with a large eigenvalue carries a lot of the kernel's action, so the data constrain its coefficient quickly; a mode with a small eigenvalue is nearly invisible to the fit, and its coefficient stays near zero until the sample is large. The error of the fit is the sum of the errors of the modes, weighted by the target's power in each, and the ordering of the eigenvalues therefore orders the learning: the top of the spectrum is learned first, the tail last. This is the spectral bias, and it is the same ordering that [[Spectral bias]] describes for the training dynamics of wide networks.

The target does not enter the error through its size but through its alignment with the spectrum. Two targets of the same total power learn at different rates if one puts its power in the top modes and the other in the tail: the first is estimated from few samples, the second waits for the tail modes to be learned. The source measures this alignment by the cumulative power distribution, the proportion of the target's power in the top modes, and shows that the normalized error depends on the target only through it.

The third part is noise. With no noise the error falls monotonically, because the bias of the fit approaches the target monotonically and the variance of the estimator peaks mid-way and does not diverge. With noise the variance grows as the sample grows, diverges at the interpolation point where the number of samples equals the number of modes the kernel spans, and then falls as the fit averages over the noise; between these regimes the error can peak, the peak of [[Double descent]] in kernel regression.

## The smallest model that shows it

The smallest model in which the whole picture can be computed is the white band-limited spectrum: a kernel with $N$ equal nonzero eigenvalues and zero beyond, trained on $n$ samples with the ratio $\alpha = n/N$ held fixed ([[Samples per mode held fixed]]). Linear regression with isotropic inputs is the special case $N = d$. In this model the implicit equation of the general error closes, and the risk is an explicit function of $\alpha$, the penalty $\lambda$ and the noise variance $\sigma^2$ ([[Kernel regression with a white band-limited spectrum has a double descent peak with noise]]). Without noise the risk falls linearly in $\alpha$ to zero at $\alpha = 1$, the interpolation point where the number of samples equals the number of modes; with noise it diverges as $\alpha \to 1$, a first-order phase transition, and falls as $\sigma^2/\alpha$ beyond. The penalty that minimizes the risk at every sample size is $\lambda^\star = \sigma^2$, the noise variance. The model shows the peak, the optimal regularization and the phase transition at the interpolation point, and every rotationally invariant kernel on spherically symmetric data reduces to it, one band-limited problem per learning stage.

> [!notation]
> - $\alpha$ — the ratio $n/N$ of samples to modes in the white band-limited model. In the statement on Gaussian inputs below, $\alpha$ is a multi-index.

## Formal statement

The general error of the fit, for any kernel and any data distribution, is a sum over the eigenmodes of the kernel.

![[The typical generalization error of kernel regression has a closed form]]

The eigenmodes are learned in the order of their eigenvalues: in the noiseless case, a mode with a larger eigenvalue has a smaller error at every sample size.

![[Modes with larger kernel eigenvalues have smaller error in kernel regression]]

The target enters the normalized error only through its cumulative power distribution, and a target with more power in the top modes has a lower error at every sample size.

![[A target with more power in the top kernel modes has lower normalized error]]

The white band-limited model gives the peak, the phase transition at the interpolation point and the optimal penalty in closed form; it says nothing about the target's alignment with the spectrum, because its risk is independent of the target's weights.

![[Kernel regression with a white band-limited spectrum has a double descent peak with noise]]

For a dot-product kernel on the unit sphere, at a sample size that is a fixed power of the input dimension, the learning proceeds degree by degree.

![[Kernel regression learns the modes of a dot-product kernel degree by degree]]

For Gaussian inputs with any covariance, and a kernel whose coefficients fall fast with the degree, the eigenvalues and eigenfunctions can be written down from the covariance.

![[A rotation-invariant kernel with fast-decaying coefficients has Hermite eigenfunctions on Gaussian data]]

For power-law spectra and power-law target power, the total error falls as a power law in the sample size, with the exponent set by the decay of the spectrum and of the target's power.

![[The total error of kernel regression with power-law spectra falls as a power law]]

## Evidence and limits

The sources test the theory against experiments and against exactly solvable models.

- [[canatar2021spectral]] compute the predicted curve from the eigendecomposition of the kernel on the dataset and compare it with kernel regression on MNIST and CIFAR-10, with a two-layer neural tangent kernel and with a Gaussian RBF kernel (Results, real datasets). The agreement is close, from a few samples up; the variance of the curve over datasets is significant at small sample size and decays as the sample grows. The same theory explains why discriminating 0 from 1 is learned faster than 8 from 9: the two kernels have similar spectra, but the cumulative power distribution of the easier task rises faster.
- [[bordelon2020spectrum]] compare the predicted learning curves with NTK regression and with finite-width network training on synthetic spherical targets, with Gaussian kernel regression, and on MNIST with a discrete measure and kernel PCA (Section 4). The two derivations of the per-mode error — the continuous approximation and the replica calculation — give identical curves.
- [[karkada2026predicting]] use the formula for Gaussian inputs in place of the eigendecomposition, on images that are not Gaussian. The kernel matrix is then never built. Two measurements of the data are enough:

![[Learning curves of kernel regression on image data follow from the covariance and a Hermite decomposition of the target]]

- The solvable models are idealizations: a white band-limited spectrum, and rotationally invariant kernels on spherically symmetric data in the limit of large input dimension. The general formula is for the typical behavior in the limit in which the sample size grows.

The derivations are heuristic, and the sources say so. The replica calculation uses a Gaussian approximation to the average over the dataset and a replica-symmetric ansatz, which the paper notes were validated by the fit to experiments but not proved ([[canatar2021spectral]], Discussion). The continuous approximation averages the numerator and the denominator of a Woodbury update separately, and the paper notes that the independence of the mode errors of the other target modes is an artifact of the approximation scheme ([[bordelon2020spectrum]], comment after equation (23)). Computing the predicted curves in this way needs the eigendecomposition of the kernel on the full dataset, which is computationally costly ([[canatar2021spectral]], Discussion). The Hermite formula of [[karkada2026predicting]] avoids this cost for wide kernels on image data. It replaces it with further assumptions, and the source says where they fail: narrow kernels, some inputs of low effective dimension, and data such as MNIST.

## Relation to other ideas

- **[[Kernel ridge regression]]** is the estimator the page is about: the theory predicts its test error as a function of the sample size.
- **[[Spectral bias]]** is the phenomenon the ordering of the modal errors explains: the eigenfunctions of a kernel with large eigenvalues are the ones the fit estimates from few samples.
- **[[Double descent]]** is the phenomenon the band-limited model explains: with noise, the error peaks at the interpolation point, and the peak is a first-order phase transition at zero penalty.
- **[[Neural scaling laws]]** and **[[Theory of neural scaling laws]]** are the broader question the power-law result answers for kernel regression: the exponent of the fall of the test loss is set by the spectrum of the kernel and by the alignment of the target with it.
- **[[Limitations of the kernel regime]]** marks what the theory leaves out: the predictions are for a fit that is linear in its features, a network whose features move during training is outside them.
- **[[Statistical mechanics of learning]]** is the framework behind the replica calculation of [[canatar2021spectral]], which derives the general error from a free energy averaged over datasets.