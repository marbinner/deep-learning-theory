---
type: result
summary: The variance of the optimal linear denoiser over training sets is a product of a term for the output direction, a term for the noised input and a factor that falls like one over n at large n.
rigor: heuristic
provenance: published
source: "[[wang2026random]]"
locator: "Section 4.3, Result 4.2, Eq. (7); Appendix C.3"
assumes: ["[[Optimal linear denoiser of a training set]]", "[[Random design with a general covariance]]", "[[Gaussian noising of a data distribution]]", "[[Proportional growth of the sample and the input dimension]]"]
uses: ["[[A finite training set acts on the optimal linear denoiser like a larger noise level]]", "[[Deterministic equivalent of a resolvent]]"]
independent-of: [initialization]
architectures: ["[[Diffusion models]]"]
frameworks: ["[[Deterministic equivalents]]", "[[Random matrix theory]]"]
about: ["[[Why diffusion models generalize]]", "[[Generalization and memorization in diffusion models]]"]
review: draft
---

Let $\hat D$ be the [[optimal linear denoiser of a training set]] of $n$ independent inputs with known mean $\mu$ and covariance $\Sigma$, and let $\bar\sigma^2$ be the renormalized noise variance of [[A finite training set acts on the optimal linear denoiser like a larger noise level]]. For a direction $v$ and a noised input $z$ that are not strongly aligned, as $n$ and $d$ grow in proportion, the variance over training sets is

$$\operatorname{Var}\bigl[v^\top \hat D(z; \sigma)\bigr] \simeq \frac{\bar\sigma^4}{n - \operatorname{tr}\bigl[\Sigma^2 (\Sigma + \bar\sigma^2 I)^{-2}\bigr]}\; g(v)\; g(z - \mu), \qquad g(u) = u^\top \Sigma (\Sigma + \bar\sigma^2 I)^{-2} u .$$

- Along a unit eigenvector of $\Sigma$ with eigenvalue $\nu$ the first term is $g(v) = \nu / (\nu + \bar\sigma^2)^2$. It is largest at $\nu = \bar\sigma^2$. Two training sets therefore disagree most in the directions whose variance equals the renormalized noise variance.
- The second term is larger for noised inputs that are displaced along directions of large variance.
- For large $n$ the variance falls like $1/n$.

```quote
Assuming $\hat{\bm{\mu}}=\bm{\mu}$, across dataset realizations of size $n$, the covariance of the optimal empirical linear denoiser is denoted as $\mathcal{S}_{D}$; at point $\mathbf{x}$, along direction $\mathbf{v}$, the variance is given by $\mathbf{v}^{\top}\mathcal{S}_{D}(\mathbf{x})\mathbf{v}$, which admits the following deterministic equivalence.
$\displaystyle\mathbf{v}^{\top}\mathcal{S}_{D}(\mathbf{x})\mathbf{v}:=\mathrm{Var}_{\hat{\bm{\Sigma}}}[\mathbf{v}^{\top}\mathbf{D}_{\hat{\bm{\Sigma}}}^{*}(\mathbf{x};\sigma)]$
$\displaystyle\asymp{\frac{\kappa(\sigma^{2})^{2}}{n-\df_{2}\bigl(\kappa(\sigma^{2})\bigr)}}\underbrace{\Diamond(\mathbf{v},\kappa(\sigma^{2}),\bm{\Sigma})}_{\text{anisotropy}}\ \underbrace{\Diamond(\mathbf{x}-\bm{\mu},\kappa(\sigma^{2}),\bm{\Sigma})}_{\text{inhomogeneity}}$
where $\Diamond(\mathbf{u},\kappa,\bm{\Sigma}):=\mathbf{u}^{\top}\bigl(\bm{\Sigma}+\kappa I\bigr)^{-2}\bm{\Sigma}\mathbf{u}$. Derivation in App. C.3.
```

> [!notation]
> - $g$ — the quadratic form that enters once for the output direction and once for the displacement of the noised input from the mean.
> - $u$ — the argument of $g$, a vector in $\mathbb{R}^d$.
> - $\nu$ — an eigenvalue of the data covariance $\Sigma$.
> - $\mu$ — the mean of the data distribution.
> - $z$ — a noised input.

## Derivation

The variance of the denoiser needs an equivalent for a product of two resolvents of the sample covariance. The source takes it from earlier work, where it is derived with a diagrammatic moment argument (Appendix C.1, Eq. 23). It then subtracts the product of the means and keeps the part that factorizes (Appendix C.3).

## Remarks

- **What is learned.** The denoiser is linear, so only a readout is fitted and no features. The training sets are fixed and independent. The result is about the minimizer and has no training time.
- When $v$ and $z - \mu$ are strongly aligned, one more term of the same order appears (footnote 3 and Appendix C.3 of the source).
- For the samples generated from a fixed initial noise the variance is a double integral of terms of the same form (Result 5.2). There the disagreement in the directions of small variance starts to fall only at larger $n$ (Figure 4).
- The mean squared difference between two independent training sets is twice this variance.
