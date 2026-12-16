---
type: result
summary: For an equiprobable one-dimensional mixture of two unit-variance Gaussians at plus and minus one, strong guidance sends almost all guided probability-flow output mass to large positive values.
rigor: proved
kind: theorem
provenance: published
source: "[[chidambaram2024what]]"
locator: "Theorem 5"
assumes: ["[[Equal-variance two-Gaussian mixture in one dimension]]", "[[Variance-preserving Gaussian interpolant]]", "[[Classifier-free guidance of a diffusion flow with exact scores]]", "[[Standard Gaussian initial state of the guided ODE]]"]
independent-of: [target, objective, regime]
architectures: ["[[Diffusion models]]"]
about: ["[[Effect of guidance on diversity]]"]
review: draft
---

For the [[Equal-variance two-Gaussian mixture in one dimension|one-dimensional mixture of two equal-weight unit-variance Gaussians at $\pm1$]], run the guided probability-flow ODE with [[Classifier-free guidance of a diffusion flow with exact scores|exact-score guidance]], [[Variance-preserving Gaussian interpolant|a variance-preserving Gaussian noising process]], and [[Standard Gaussian initial state of the guided ODE|a standard normal initial state]] at guidance strength $\gamma$ with $\gamma-1$ larger than an absolute constant. If $\tilde u(1)$ is the resulting sample, then

$$\mathbb{P}(\tilde u(1)\ge 0)\ge 1-\exp(-\Omega((\gamma-1)^2)), \qquad \mathbb{P}\bigl(\tilde u(1)\ge\sqrt{\gamma}/4\bigr)\ge 1-\exp(-\Omega(\gamma-1)).$$

Most of the output mass lies on the positive side, and most of it lies at distance at least of order $\sqrt{\gamma}$ from the origin.

```quote
For $w$ larger than some absolute constant (see Lemmas 7 and 8), running the guided ODE with parameter $w$ for the mixture $\frac{1}{2}\mathcal{N}(1,1)+\frac{1}{2}\mathcal{N}(-1,1)$ results in a sample $\tilde{x}(1)$ for which

$\displaystyle\mathbb{P}(\tilde{x}(1)\geq 0)$
$\displaystyle\geq 1-e^{-\Omega(w^{2})}$

$\displaystyle\mathbb{P}(\tilde{x}(1)\geq\sqrt{w+1}/4)$
$\displaystyle\geq 1-e^{-\Omega(w)}\,.$
```

> [!notation]
> - $u$ — the one-dimensional sample of the guided probability-flow ODE; $\tilde u(1)$ is the final sample. The source writes `$\tilde x(1)$`.
> - $\gamma$ — the classifier-free guidance strength. The source states the result in its shifted parameter `$w$`, equal to $\gamma-1$.

## Proof

The source proves Theorem 5 in Section 4.2 by analyzing the scalar guided ODE with lemmas on the particle's drift.

## Remarks

The mixture has equal component weights and equal variances, and the conditioning is toward the positive component; the result does not compare two modes inside one conditioning class, nor modes of different widths. It shows that guidance can move essentially all output mass to one side of the mixture.

