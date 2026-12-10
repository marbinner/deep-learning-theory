---
type: result
summary: Under proportional asymptotics and a smooth inner-product kernel, an early-stopped, lazily trained diffusion model generates an approximately Gaussian distribution.
rigor: proved
kind: theorem
provenance: published
source: "[[latourellevigeant2026generalization]]"
locator: "Section 4.2, Theorem 4; Section 4.3, Theorem 5"
assumes: ["[[Data distribution satisfying a log-Sobolev inequality]]", "[[Proportional growth of the sample and the input dimension]]", "[[Inner-product kernel with five continuous derivatives]]", "[[Denoising score matching]]", "[[Gradient flow (definition)]]", "[[Zero initialization]]", "[[Gaussian noising of a data distribution]]"]
independent-of: []
about: ["[[Why diffusion models generalize]]"]
architectures: ["[[Diffusion models]]"]
review: draft
---

Let the training inputs be $n$ examples from a [[data distribution satisfying a log-Sobolev inequality|distribution with mean zero, covariance $\Sigma$ and a log-Sobolev inequality]], under [[proportional growth of the sample and the input dimension|proportional growth]]. At each noise level let the denoiser be fitted by [[denoising score matching]] over the reproducing kernel Hilbert space of an [[inner-product kernel with five continuous derivatives|inner-product kernel whose profile is five times continuously differentiable]], by [[gradient flow (definition)|gradient flow]] from [[zero initialization]], to the target of the [[Gaussian noising of a data distribution|noising process]], for a training time that is a deterministic function of the noise level and is at most a power of the input dimension slightly above one.

Then the reverse process driven by the fitted score, run from the terminal noise level down to a positive stopping time, is such that the Kullback–Leibler divergence from the linearized process to it vanishes as the input dimension grows, with probability tending to one. Conditionally on the training data, the generated samples are therefore approximately Gaussian, and their limiting covariance is an explicit deterministic equivalent that depends on the data only through $\Sigma$, composed with a flow that tracks the training and sampling schedules.

```quote
Theorems 4 and 5 together describe the output distribution for early-stopped gradient flow score estimators. Conditionally on the training data, the generated samples are approximately Gaussian, whose limiting covariance has the deterministic equivalent given by $\bar{\bm{\Sigma}}_{t_{0}}$. Equivalently, every fixed deterministic projection of the generated samples is asymptotically Gaussian with covariance $\bar{\bm{\Sigma}}_{t_{0}}$, where $\bar{\bm{\Sigma}}_{t_{0}}$ is the composition of the Marchenko–Pastur-type map ${\bm{\Sigma}}\mapsto\bm{\Omega}$ with the ODE flow (58).
```

## Proof

In the source, Theorems 4 and 5, proved in Appendices G.3 and G.4: the path measure of the reverse process is compared with a linear surrogate by a martingale argument, and the covariance of the surrogate is identified by a matrix ODE.

## Remarks

- The statement is about the lazy regime, in which the denoiser is a kernel method. It does not say that a trained deep network generates a Gaussian; the source says that escaping the Gaussian law needs feature learning, architectural structure or genuinely low-dimensional data (Section 1.2.2).
- The Gaussian law is the limit of the reverse process, not of the denoiser at a single noise level. The score error can be of constant order while the generated law stays Gaussian, because a reverse trajectory stays nearly orthogonal to every training sample (Section 4.2).
- The covariance depends on the training schedule, so two schedules that differ in the training time at each noise level generate different Gaussians; the source reports that a schedule that is suboptimal for the denoising objective can give a slightly smaller divergence to the target when the sampler is stopped early (Section 4.3).
