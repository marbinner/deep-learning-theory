---
type: result
summary: At the polynomial sample scale n of order d^r/r!, the average test error of dot-product kernel regression is an explicit bias plus variance in the Marchenko-Pastur transform of degree r, up to a vanishing term.
rigor: proved
kind: theorem
provenance: published
source: "[[xiao2022precise]]"
locator: "Theorem 2, with Eqs. (13)-(17)"
assumes: ["[[Inputs uniform on the unit sphere in d dimensions]]", "[[Dot-product kernel with nonvanishing low-degree coefficients]]", "[[Target with deterministic low-degree harmonics and isotropic random high-degree harmonics]]", "[[Gaussian label noise]]", "[[Kernel ridge regression (definition)]]", "[[Exact minimizer of the training objective]]", "[[Polynomial sample scale at the spherical-harmonic degeneracy]]"]
independent-of: [initialization]
quantity: ["[[Population risk]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel regression learning curves]]"]
review: draft
---

Let the inputs be uniform on the unit sphere $\mathbb{S}^{d-1}$ ([[Inputs uniform on the unit sphere in d dimensions]]), let the kernel $K$ satisfy [[Dot-product kernel with nonvanishing low-degree coefficients]], and let the labels be $y_i = f^\star(x_i) + \varepsilon_i$ with [[Gaussian label noise]] of variance $\sigma^2$. Let the target satisfy [[Target with deterministic low-degree harmonics and isotropic random high-degree harmonics]] at level $s$ equal to the scaling degree $r$ of [[Polynomial sample scale at the spherical-harmonic degeneracy|the polynomial sample scale]]: $n \to \infty$ and $d \to \infty$ with $N_r/n \to \alpha \in (0, \infty)$ and $r \ge 1$ fixed. Fit by [[Kernel ridge regression (definition)|kernel ridge regression]] with penalty $\lambda \ge 0$ and the [[exact minimizer of the training objective|exact minimizer]].

For $z \in \mathbb{R}$, define the bias and variance transforms

$$\chi_{\mathrm{B}}(\alpha, \xi) = \int (1 + \xi z)^{-2} \, \mathrm{d}\rho_\alpha(z), \qquad \chi_{\mathrm{V}}(\alpha, \xi) = \alpha \xi^2 \int z (1 + \xi z)^{-2} \, \mathrm{d}\rho_\alpha(z),$$

where $\rho_\alpha$ is the Marchenko–Pastur distribution of aspect ratio $\alpha$, and set

$$\xi_r = \frac{\hat h_r^2}{\alpha(\lambda + \hat h_{>r}^2)}, \qquad \mathcal{B}_r = \chi_{\mathrm{B}}(\alpha, \xi_r)\, F_r^2 + F_{>r}^2, \qquad \mathcal{V}_r = \chi_{\mathrm{V}}(\alpha, \xi_r)\left(F_{>r}^2 + \sigma^2\right).$$

Then, conditional on the training inputs, the average squared test error over the random target coefficients, the label noise and a fresh input is

$$\mathrm{Err} = \mathcal{B}_r + \mathcal{V}_r + \Delta_d,$$

where $\Delta_d \to 0$ in probability as $d \to \infty$.

```quote
#### Theorem 2 .

Let $\alpha\in(0,\infty)$ and $r\geq 1$ be fixed. Assume $N(d,r)/m\to\alpha$ as $d\to\infty$. Then the average test error is given by

$\displaystyle \mathrm{Err}({\bm{X}};\lambda,{\bm{F}},\hat{\bm{h}})=\mathrm{B}_{r}(\alpha;\lambda,{\bm{F}},\hat{\bm{h}})+\mathrm{V}_{r}(\alpha;\lambda,{\bm{F}},\hat{\bm{h}})+\Delta_{d},$

(18)

where $\Delta_{d}\to 0$ in probability.
```

> [!notation]
> - $\mathrm{Err}$ — the average squared test error of the kernel ridge regression fit, averaged over the random target coefficients, the noise and a fresh input, conditional on the training inputs.
> - $\varepsilon_i$ — the label noise on the $i$-th training example.
> - $z$ — the integration variable over the support of the Marchenko–Pastur law.
> - $\rho_\alpha$ — the Marchenko–Pastur distribution of aspect ratio $\alpha$; the source writes it `\mu_\alpha`.
> - $\chi_{\mathrm{B}}$ — the bias transform above.
> - $\chi_{\mathrm{V}}$ — the variance transform above.
> - $\xi_r$ — the effective regularization of degree $r$, $\xi_r = \hat h_r^2 / [\alpha(\lambda + \hat h_{>r}^2)]$.
> - $\Delta_d$ — a remainder that tends to zero as $d \to \infty$.

## Proof

In the source, Section 4.2 and Appendix C: the empirical kernel matrix is decomposed into low-, critical- and high-frequency modes, the low and high parts concentrate, and the critical degree is governed by the Marchenko–Pastur law of [[Degree-r spherical harmonics have a Marchenko-Pastur empirical spectrum]]; the random matrix traces reduce to the transforms $\chi_{\mathrm{B}}$ and $\chi_{\mathrm{V}}$, giving the stated bias and variance.

## Remarks

- The source writes the sample size as `m`, the target power constants as `\hat F_k`, the kernel coefficients as `\hat h_k` and the noise flattening as `\sigma_\epsilon`; this note writes $n$, $F_k$, $\hat h_k$ and $\sigma$, because $m$ is the width and $\sigma$ is the noise standard deviation in this wiki's notation.
- The theorem averages over the random high-degree target coefficients; a statement for a deterministic label function is left open by the source (Section 1.1).
- The bias $\mathcal{B}_r$ contains the target power above degree $r$ and a fraction of the power at degree $r$, while the variance $\mathcal{V}_r$ treats the power above degree $r$ and the label noise together; both are functions of the single effective regularization $\xi_r$. The shape of $\mathcal{V}_r$ in $\alpha$ is the source of the sample-wise peak of [[Dot-product kernel regression can have a sample-wise peak near each polynomial scale]].
- The result is conditional on the training inputs; the vanishing remainder is in probability over the draw of those inputs.
