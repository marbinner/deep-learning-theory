---
type: result
summary: The test error of kernel ridge regression on CIFAR-5m, SVHN and ImageNet-32 is predicted, for several kernels and targets, from the covariance of the images and the coefficients of the target in Hermite polynomials.
rigor: empirical
provenance: published
source: "[[karkada2026predicting]]"
locator: "Section 5, Fig. 3, and Appendices D.4 and F"
assumes: ["[[Images of CIFAR-5m, SVHN and ImageNet-32 with a high effective dimension]]", "[[Kernel ridge regression (definition)]]"]
uses: ["[[Hermite eigensystem]]"]
models: ["[[Kernel ridge regression]]"]
shows: ["[[Spectral bias]]"]
quantity: ["[[Population risk]]"]
about: ["[[Kernel regression learning curves]]", "[[Predicting scaling exponents from data]]"]
review: draft
---

For kernel ridge regression on [[Images of CIFAR-5m, SVHN and ImageNet-32 with a high effective dimension|images of CIFAR-5m, SVHN and ImageNet-32]], the measured test error as a function of the sample size $n$ agrees with a prediction that uses two measurements of the data: the covariance of the images, and the coefficients of the target in Hermite polynomials of the principal components. The kernel matrix is neither built nor diagonalized for the prediction. The [[Hermite eigensystem]] stands in for the true eigenvalues and eigenfunctions of the kernel, and the known formula for the error of kernel ridge regression does the rest. The agreement is shown for the Gaussian kernel, the Laplace kernel and the ReLU neural tangent kernel, on polynomial targets, on random targets with a power-law spectrum, and on real binary labels such as vehicles against animals. For targets that are one Hermite polynomial, the sample size at which the error falls to one half is predicted as well: polynomials with a larger eigenvalue need fewer samples.

```quote
Using only the empirical data covariance and a polynomial decomposition of the target function, we predict learning curves across a variety of kernels, datasets, and targets. [...] As we show in Figure 3, with this single estimate of the target’s near-Hermite orthonormal decomposition, we can reliably predict learning curves on a variety of tasks and kernels.
```

## Method

The ridge is $10^{-3}$, each curve averages up to 50 trials, and each trial has a fresh test set of 5,000 images. The coefficients of the target are measured on 80,000 labelled images: the Hermite polynomials are evaluated on the images, made orthogonal on the sample one after another in order of degree, and multiplied with the labels. For the Laplace kernel and the neural tangent kernel the images are partly whitened and each is scaled to unit norm. For the Gaussian kernel they are not whitened, and they are scaled to unit norm only in the runs with real labels. For the Laplace kernel and the neural tangent kernel, whose eigenvalues fall slowly, the sum of the eigenvalues beyond a cut-off is added to the ridge. The agreement is judged by eye in the figures.

## Remarks

- The horizontal axis is the number of training examples. Nothing here is a statement about training time or about a network that learns features.
- The prediction is a whole curve and not an exponent. The source does not derive a scaling exponent from the data.
- The source lists the steps that are assumed and not proved: the images are treated as Gaussian, the kernel is replaced by a dot-product kernel, the Hermite eigensystem is taken as exact, the measured coefficients are taken as correct, the features of the kernel are treated as Gaussian, and the error formula for kernel ridge regression is used at a finite sample (Appendix F). It says that the approach "comes with no formal guarantees".
- It reports where the eigensystem fails: kernels that are too narrow, inputs of low effective dimension for the Laplace kernel and the neural tangent kernel, and data whose principal components are far from Gaussian, such as MNIST and a tabular data set (Section 4.2 and Appendix E).
- The coefficients need the labels of 80,000 images. The covariance alone gives the eigenvalues and not the curve of a given target.
