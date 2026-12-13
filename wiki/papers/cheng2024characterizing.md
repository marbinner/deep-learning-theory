---
type: paper
aliases: [Cheng et al. 2024]
title: "Characterizing Overfitting in Kernel Ridgeless Regression Through the Eigenspectrum"
authors: [Tin Sum Cheng, Aurelien Lucchi, Anastasis Kratsios, David Belius]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024), PMLR 235:8141-8162"
arxiv: "2402.01297"
summary: "Bounds the test error of the norm-minimizing kernel interpolant under a sub-Gaussian design: polynomial spectral decay gives tempered overfitting, exponential decay catastrophic overfitting, and dependent features can break the tempering."
review: draft
---

> [!notation]
> - $N$ — the number of training examples; the source writes it with a capital letter.
> - $M$ — the finite feature dimension of the kernel; the source writes it with a capital letter.
> - $\nu_k$ — the $k$-th largest eigenvalue of the kernel, indexed in decreasing order; the source writes it with a Greek lambda, as this wiki's $\lambda$ is the ridge penalty.
> - $\mathcal{R}$ — the test error: the mean squared error between the target function and the norm-minimizing interpolant at a random test point, averaging out the noise in the dataset.

## What it shows

- Bounds on the condition number of the kernel matrix under an interpolation assumption and a sub-Gaussian design assumption (Theorem 4.1): with a feature dimension of at least a constant times the sample size, it is at most of order $\nu_1/\nu_N$ for polynomially decaying eigenvalues, and of order $N\nu_1/\nu_N$ for exponentially decaying ones when the design matrix is Gaussian with the feature dimension exactly a constant times the sample size. For both clauses the polynomial upper bound assumes the design rows are i.i.d., isotropic, with independent sub-Gaussian entries; the matching lower bound assumes the Gaussian design assumption (Assumption 3.4) with the same i.i.d. isotropic independent sub-Gaussian entries.
- A kernel whose eigenvalues decay polynomially exhibits tempered overfitting and one whose eigenvalues decay exponentially exhibits catastrophic overfitting (Theorem 4.2): the test error is between two constants independent of the feature dimension and the sample size in the first case, under the sub-Gaussian design assumption, and at least a constant times the sample size in the second, stated under the sub-Gaussian design but proved in the appendix under the Gaussian design assumption (Assumption 3.4, Theorem A.10); the qualitative results recover what earlier work obtained under the stronger Gaussian design assumption.
- With sub-Gaussian but possibly dependent features the random variable in the source's lower bound on the smallest singular value of the kernel matrix can vanish, and the paper's experiments exhibit both tempered and catastrophic overfitting for kernels with polynomial eigen-decay, among them the ReLU neural tangent kernel of a one-hidden-layer network on the unit 2-disk (Theorem 4.3, Figure 2): the source concludes that dependent sub-Gaussian features can escalate overfitting to catastrophic levels, while independent ones imply tempered overfitting, and that the Gaussian design assumption implicitly requires the independence of features, which is crucial to the phenomenon of tempered overfitting with a polynomially decaying spectrum.

## Limits

The analysis needs a finite feature dimension at least a constant times the sample size, independent features under the main theorem, and the sub-Gaussian design assumption, which the paper's own Limitations section says is distant from the realistic kernel setting; the authors show that for each fixed sample of size $N$ a truncation level $M$ large enough makes the decay of the variance of the truncated kernel of the same magnitude as the original one, so the finite-rank kernel has the same overfitting behaviour (Proposition A.12). Benign overfitting, which needs a decay slower than every power law, is out of the paper's scope because no natural kernel is known to have such a spectrum.