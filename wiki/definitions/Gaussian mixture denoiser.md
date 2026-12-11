---
type: definition
kind: object
axis: architecture
summary: A denoiser that is the conditional mean of an equally weighted mixture of Gaussians with one mean and covariance per component, analyzed with one shared isotropic covariance, so that its capacity is the number of components.
source: "[[buchanan2025edge]]"
locator: "Section 2"
review: draft
---

A **Gaussian mixture denoiser** is the denoiser associated with an equally weighted mixture of a finite number of Gaussians, each component with its own mean in $\mathbb{R}^d$ and its own covariance; the analysis of Section 3 restricts all components to one shared covariance, a constant multiple of the identity. Its capacity is the number of components of the mixture: with as many components as the data has modes, and their means and covariances, it is the generalizing denoiser; with one component at each training sample and zero variance it is the memorizing denoiser of the empirical distribution; and with at least as many components as the number of modes, or as the number of training samples, the class can contain the respective denoiser (Section 2).

```quote
Let $M\in\mathbb{N}$ denote the number of equally-weighted mixture components in a generic Gaussian mixture $\pi_{\theta}$, with $\theta=(\bm{\mu}^{1},\bm{\Sigma}^{1},\dots,\bm{\mu}^{M},\bm{\Sigma}^{M})$. Tweedie’s identity (5) links the statistical model $\pi_{\theta}$ and its associated denoiser $\bar{\bm{x}}_{\theta}$ [...] The class of $M$-parameter Gaussian mixture models constitutes a rich framework for investigating memorization and generalization. For at one extreme, where $M=K$, $\bm{\Sigma}^{k}=\bm{\Sigma}_{\star}^{k}$ and $\bm{\mu}^{k}=\bm{\mu}_{\star}^{k}$ for $k\in[K]$ we recover the generalizing denoiser associated to the target distribution (10) [...] and at the other extreme, with $M=N$, $\bm{\Sigma}^{i}=\mathbf{0}$, and $\bm{\mu}^{i}=\bm{x}^{i}$ for $i\in[N]$ we recover the memorizing denoiser $\bar{\bm{x}}_{\mathrm{mem}}$ as in (8). [...] For tractability, we focus on a special case of the general mixture of Gaussians model (10) where each mixture component has identical covariance, equal to a constant multiple of the identity matrix [...] Note that when $M\geq K$, the denoiser $\bar{\bm{x}}_{\theta}$ with $M$ parameters can generalize, and when $M\geq N$, it can memorize.
```

## Remarks

- The source writes the number of components as `M` and calls it the capacity or the number of parameters of the denoiser; this note uses no letter for it.
- The class interpolates between the generalizing denoiser and the memorizing one: at one end the mixture has the modes of the data, at the other one component per training sample with zero variance (Section 2).
- It is an architecture in the sense of this wiki: it fixes the function class from which the denoiser is chosen. It is not a deep network, and the source says that extending the laboratory to more realistic data is future work.
