---
type: result
summary: Under proportional asymptotics the training and test risks of gradient-flow denoising score matching are explicit, and the test risk is smallest at a training time of order the input dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[latourellevigeant2026generalization]]"
locator: "Theorem 1 and Section 3.2"
assumes: ["[[Data distribution satisfying a log-Sobolev inequality]]", "[[Proportional growth of the sample and the input dimension]]", "[[Inner-product kernel with three continuous derivatives]]", "[[Denoising score matching]]", "[[Gradient flow (definition)]]", "[[Zero initialization]]", "[[Gaussian noising of a data distribution]]"]
independent-of: []
about: ["[[Why diffusion models generalize]]"]
architectures: ["[[Diffusion models]]"]
review: draft
---

Let the training inputs be $n$ examples in $\mathbb{R}^d$ from a [[data distribution satisfying a log-Sobolev inequality|distribution with mean zero, covariance $\Sigma$ and a log-Sobolev inequality]], and let the sample size and the input dimension satisfy [[proportional growth of the sample and the input dimension|proportional growth]], so that $n/d$ converges to a positive constant. At each noise level, let the denoiser be fitted by [[denoising score matching]] over the reproducing kernel Hilbert space of an [[inner-product kernel with three continuous derivatives|inner-product kernel whose profile is three times continuously differentiable]], by [[gradient flow (definition)|gradient flow]] from [[zero initialization]], to the target of the [[Gaussian noising of a data distribution|noising process]].

Then for every constant $\beta < 1/6$, at every training time $t \leq d^{1+\beta}$, the training risk and the test risk of the fitted denoiser differ by a term that vanishes as $d$ grows from explicit deterministic functions of the spectrum of the sample covariance, with probability tending to one. The test risk falls as the leading eigendirections of the covariance are learned, is smallest at a training time of order $d$, and then rises toward the risk of the pure-noise score as the fit overshoots and the model forgets the covariance it had learned.

```quote
Theorem 1 (Phase I: deterministic equivalents along gradient flow) .
Suppose that Assumptions 1, 2, and 3 hold. Then, for every $\epsilon,D>0$, there exists a constant $C>0$ such that for every $\mathsf{t}\geq 0$,
$$|{\mathcal{L}}(\widehat{\bm{f}}_{\mathsf{t}};0)-{\mathcal{L}}_{\mathrm{det}}^{(\mathsf{t})}|\lesssim\left(1+\frac{\mathsf{t}}{d}\right)d^{\epsilon-\frac{1}{2}},\qquad|\mathcal{R}(\widehat{\bm{f}}_{\mathsf{t}})-\mathcal{R}_{\mathrm{det}}^{(\mathsf{t})}|\lesssim\left(1+\frac{\mathsf{t}}{d}\right)^{3}d^{\epsilon-\frac{1}{2}}$$
with probability at least $1-Cd^{-D}$. In particular, if $\mathsf{t}\leq d^{1+\alpha}$ for a constant $\alpha<1/6$ and $\varepsilon<1/2-3\alpha$, then the right hand sides are $o_{d}(1)$.
[...]
The optimal early-stopping window is the interval between the covariance-learning descent and this overshoot; its optimum is located at $\mathsf{t}^{\star}\asymp d$, with a constant determined by ${\bm{\Sigma}}$, $\sigma$, and $\delta_{n}$ through (45).
```

> [!notation]
> - $\beta$ — the exponent by which the training time may exceed the input dimension at the end of the regime in which the deterministic equivalents hold.

## Proof

In the source, Appendix E.1, by a deterministic equivalent of the resolvent of the sample covariance and a two-dimensional linear system in each spectral direction.

## Remarks

- The theorem is a statement about the whole trajectory, not only about its minimum. The location of the minimum, at a training time of order $d$, is the source's reading of the deterministic equivalent (Section 3.2, after Theorem 1); the source writes the training time as `\mathsf{t}` and the diffusion time as `t`, and this note keeps the wiki's $t$ for the training time.
- The result is about the estimator at one noise level. It does not say what distribution the reverse process generates; that is [[A lazily trained diffusion model generates a Gaussian distribution]].
- The deterministic equivalents depend on the data only through the spectrum of $\Sigma$, so the statement says nothing about how structure beyond the covariance is learned.
