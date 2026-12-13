---
type: assumption
aliases: [Sub-Gaussian design]
summary: The kernel eigenfunctions are replaced by independent sub-Gaussian variables with uniformly bounded sub-Gaussian norm, the design assumption under which, with the source's interpolation assumption, the ridgeless fit's test error is bounded.
axis: data
source: "[[cheng2024characterizing]]"
locator: "Assumption 3.3"
review: draft
---

The kernel has a finite feature dimension, and for every index $k$ the kernel eigenfunction at the input $x$ is replaced by an independent sub-Gaussian variable with a sub-Gaussian norm that does not depend on $k$.

```quote
#### Assumption 3.3 (Sub-Gaussian design) .

Let $M\in\mathbb{N}$. For every $k=1,...,M$, the random variable $\psi_{k}(x)$ is replaced by an independent sub-Gaussian variable with uniformly bounded sub-Gaussian norm.
```

## Remarks

- The source states this as a relaxation of its Gaussian design assumption (Assumption 3.4), which replaces the eigenfunctions by independent standard Gaussian variables instead. The source writes the feature dimension with a capital letter and the eigenfunctions with `psi`.
- The source notes that its own argument needs the features to be independent across the index $k$: with dependent features the lower bound on the smallest singular value of the kernel matrix can vanish, and its experiments exhibit both tempered and catastrophic overfitting for kernels with polynomial eigen-decay. This note states the condition as the source does, with the independence, and the source's Theorem 4.3 is about what happens without it.
- [[barzilai2023generalization]] gives examples of common kernels for which assumptions of this kind fail: for the Gaussian kernel with Gaussian inputs the eigenfunctions are Hermite polynomials, whose moments of order three and above diverge, and for dot-product kernels on the sphere with uniform inputs the eigenfunctions are spherical harmonics, whose third moments already diverge in dimension three.
- Both the Gaussian and the sub-Gaussian design assumption require the feature dimension to be finite, while a kernel's rank is in general infinite; the source shows that an infinite-rank kernel can be approximated by a finite-rank truncation without changing the variance (Proposition A.12).