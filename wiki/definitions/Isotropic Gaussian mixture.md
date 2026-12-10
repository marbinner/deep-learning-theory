---
type: definition
kind: object
axis: data
summary: A data distribution that is an equally weighted mixture of a finite number of Gaussians in the input space, each with its own mean and a covariance that is a multiple of the identity.
source: "[[buchanan2025edge]]"
locator: "Section 2, Eq. (10)"
review: draft
---

An **isotropic Gaussian mixture** is a distribution on $\mathbb{R}^d$ that is an equally weighted mixture of a finite number of Gaussians, each with its own mean in $\mathbb{R}^d$ and a covariance that is a non-negative multiple of the identity. The number of components is the complexity of the data in the sources that use this model, and the means and variances are the parameters of the mixture.

```quote
We set $\pi_{\star}$ to be an equally-weighted mixture of $K$ Gaussians in $\mathbb{R}^{d}$ with means $\bm{\mu}_{\star}^{k}\in\mathbb{R}^{d}$ and covariances $\bm{\Sigma}_{\star}^{k}\succeq\mathbf{0}$: $$\displaystyle\pi_{\star}=\frac{1}{K}\sum_{k=1}^{K}\mathcal{N}(\bm{\mu}_{\star}^{k},\bm{\Sigma}_{\star}^{k}\bm{I}).$$
```

## Remarks

- The source uses the mixture as a laboratory in which the Bayes denoiser is a Gaussian mixture too, so a model of a given capacity is a mixture with that many components (Section 2). The data in its experiments have means uniform on the sphere of radius $\sqrt{d}$ and a variance of one (Appendix H.1).
- This is a model of the data, not of a task with labels: the target is the conditional mean of a clean sample given a noisy one, which is [[Gaussian noising of a data distribution]].
