---
type: paper
title: "The Full Spectrum of Deepnet Hessians at Scale: Dynamics with SGD Training and Sample Size"
authors: [Vardan Papyan]
year: 2018
venue: "arXiv preprint, arXiv:1811.07062, second version 2019"
arxiv: "1811.07062"
doi: 10.48550/arXiv.1811.07062
summary: Approximates the whole spectrum of the Hessians of VGG11 and ResNet18 trained on real image data, confirming a bulk with a few outliers and attributing the outliers to the second moment matrix G and most of the bulk to H.
review: draft
---

## What it shows

- At the scale of VGG11, an architecture with 28 million parameters, and on MNIST, FashionMNIST, CIFAR10 and CIFAR100, the Hessian of the training and of the test loss has a bulk-and-outliers structure, and the number of outliers is arguably equal to the number of classes ([[Hessian spectrum]]).
- Of the Gauss-Newton decomposition of the Hessian into two terms, the outliers are attributable to the second-moment term $G$ and most of the energy of the bulk to the other term $H$; the spectrum of $H$ itself contains no outliers.
- The spectrum of $H$ does not follow a Marchenko-Pastur distribution but a power law: on a log-log plot it is approximately linear, with a fit of exponent $-2.7$ and $R^2 = 0.99$ on the test $H$ of a VGG11 trained on MNIST.
- The bulk of $G$ and of $H$ move with training and with the sample size: at fixed sample size, more epochs make $G$ rise to a peak and then fall until it is negligible next to $H$, and they separate the two bulks inside $G$; at fixed epoch, more samples draw those two bulks closer.
- Inside $G$ the structure is three-level: outliers from a rank-$C$ part, a right bulk from a second part and a left bulk from a third, a fourth part being negligible.
- Lanczos quadrature with a deflation of the top-$C$ eigenvalues by subspace iteration approximates the spectrum of a Hessian with millions of parameters in a fraction of the cost of training.

> [!notation]
> - $C$ — the number of classes of the data set the paper measures.
> - $G$ — in the paper's notation, the second term of the [[Generalized Gauss-Newton decomposition]] of the Hessian: a second moment matrix of the derivatives of the logits with respect to the parameters.
> - $M$ — the number of Lanczos iterations of the spectrum estimate the paper reports.

## Limits

- The spectra are approximations: the density comes from Lanczos quadrature with $M = 128$ iterations and one starting vector, and the paper notes that some apparent spectral gaps at small sample size are an artifact of too few iterations.
- The number of outliers being the number of classes is described as "arguably", and the outliers are located by a deflation step that assumes how many there are.
- Every network is trained without input randomization, with dropout replaced by batch normalization, because the methods assume a deterministic linear operator.
- The attribution of the outliers to $G$ and of the bulk to $H$ is an empirical reading of the spectra of the three operators at one network and sample size per figure, not a theorem; the paper reports that the term $H$ is never negligible next to $G$, against an assumption used earlier.
- The paper is a preprint. No proceedings record was found for the version read here; the second version is dated 3 June 2019.