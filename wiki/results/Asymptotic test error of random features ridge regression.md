---
type: result
summary: The test error of random features ridge regression has an exact limit when the number of features, the number of samples and the input dimension grow in proportion, and the limit shows double descent.
rigor: proved
kind: theorem
provenance: published
source: "[[mei2022generalization]]"
locator: "Theorem 2"
assumes: ["[[Inputs uniform on the sphere]]", "[[Linear target plus a Gaussian process]]", "[[Random features model (definition)]]", "[[First-layer weights uniform on the sphere]]", "[[Exact minimizer of the training objective]]", "[[Proportional asymptotics]]"]
shows: ["[[Double descent]]"]
explains: ["[[Double descent]]"]
models: ["[[Random features model]]"]
frameworks: ["[[Random matrix theory]]"]
review: draft
---

Fit the [[Random features model (definition)|random features model]] with $m$ features by ridge regression with a fixed penalty $\lambda > 0$, on $n$ samples with [[inputs uniform on the sphere]] of radius $\sqrt{d}$, and let the fitted coefficients be the [[Exact minimizer of the training objective|exact minimizer]] of the ridge objective. Take [[first-layer weights uniform on the sphere|first-layer weights that are uniform on the same sphere]], and assume [[proportional asymptotics]] with $m/d \to \psi_1$ and $n/d \to \psi_2$. Let the labels follow a [[linear target plus a Gaussian process]]: $y = f^\star(x) + \varepsilon$, where the noise $\varepsilon$ has mean zero, variance $\sigma^2$ and a finite fourth moment, and the target $f^\star$, which may change with $d$, is the sum of a constant, a linear function whose coefficient vector has squared norm tending to $F_1^2$, and a non-linear part that is a centred isotropic Gaussian process with variance tending to $F_\star^2$. Let the activation $\varphi$ be weakly differentiable, with $\varphi$ and its weak derivative bounded by an exponential.

Then the test error $R_{\mathrm{RF}}$, the mean squared error of the fitted model against $f^\star$ on a new input, satisfies

$$\mathbb{E} \left| R_{\mathrm{RF}} - \left[ F_1^2 \, \mathcal{B} + (\sigma^2 + F_\star^2) \, \mathcal{V} + F_\star^2 \right] \right| \to 0 ,$$

where the expectation is over the training inputs, the first-layer weights, the noise and the non-linear part of the target. The functions $\mathcal{B}$ and $\mathcal{V}$ are explicit: they depend only on $\psi_1$, $\psi_2$, the ratio $\zeta = \mu_1 / \mu_\star$ and the rescaled penalty $\lambda / \mu_\star^2$, where $\mu_0 = \mathbb{E}[\varphi(G)]$, $\mu_1 = \mathbb{E}[G \varphi(G)]$ and $\mu_\star^2 = \mathbb{E}[\varphi(G)^2] - \mu_0^2 - \mu_1^2$ for a standard normal $G$, with $0 < \mu_0^2, \mu_1^2, \mu_\star^2 < \infty$ (Assumption 1 of the source). Their formulas are Definition 1 of the source.

```quote
Let ${\bm{X}}=({\bm{x}}_{1},\ldots,{\bm{x}}_{n})^{\mathsf{T}}\in\mathbb{R}^{n\times d}$ with $({\bm{x}}_{i})_{i\in[n]}\sim_{iid}{\rm Unif}(\mathbb{S}^{d-1}(\sqrt{d}))$ and ${\bm{\Theta}}=({\bm{\theta}}_{1},\ldots{\bm{\theta}}_{N})^{\mathsf{T}}\in\mathbb{R}^{N\times d}$ with $({\bm{\theta}}_{a})_{a\in[N]}\sim_{iid}{\rm Unif}(\mathbb{S}^{d-1}(\sqrt{d}))$ independently.
Let the activation function $\sigma$ satisfy Assumption 1, and consider proportional asymptotics $N/d\to\psi_{1}$, $n/d\to\psi_{2}$,
as per Assumption 2. Finally, let the regression function $\{f_{d}\}_{d\geq 1}$ and the response variables $(y_{i})_{i\in[n]}$ satisfy
Assumption 3.

Then for any value of the regularization parameter $\lambda>0$, the asymptotic prediction error of random features ridge regression satisfies

$\displaystyle\mathbb{E}_{{\bm{X}},{\bm{\Theta}},{\bm{\varepsilon}},f_{d}^{\mbox{\tiny\rm NL}}}\Big|R_{\rm RF}(f_{d},{\bm{X}},{\bm{\Theta}},\lambda)-\Big[F_{1}^{2}\mathscrsfs{B}({\zeta},\psi_{1},\psi_{2},\lambda/\mu_{\star}^{2})+(\tau^{2}+F_{\star}^{2})\mathscrsfs{V}({\zeta},\psi_{1},\psi_{2},\lambda/\mu_{\star}^{2})+F_{\star}^{2}\Big]\Big|=o_{d}(1)\,,$

(21)

where $\mathbb{E}_{{\bm{X}},{\bm{\Theta}},{\bm{\varepsilon}},f_{d}^{\mbox{\tiny\rm NL}}}$ denotes expectation with respect to data covariates ${\bm{X}}$, feature vectors ${\bm{\Theta}}$, data noise ${\bm{\varepsilon}}$, and $f_{d}^{\mbox{\tiny\rm NL}}$ the nonlinear part of the true regression function (as a Gaussian process), as per Assumption 3.
The functions $\mathscrsfs{B},\mathscrsfs{V}$ are given in Definition 1.
```

> [!notation]
> - $F_1$ — the limit of the norm of the coefficient vector of the linear part of the target.
> - $F_\star$ — the limit of the standard deviation of the non-linear part of the target.
> - $\mu_0$ — the mean of the activation at a standard normal argument.
> - $\mu_1$ — the size of the linear part of the activation at a standard normal argument.
> - $\mu_\star$ — the size of what is left of the activation without its mean and its linear part.
> - $\zeta$ — the ratio $\mu_1 / \mu_\star$ of the linear part of the activation to what is left of it.
> - $\varepsilon$ — the label noise.
> - $G$ — a standard normal random variable.

## Proof

In the source, Section 8, with methods from random matrix theory.

## Remarks

- The penalty in the statement is the source's, which multiplies $\lVert a \rVert^2$ by $m\lambda/d$ for a model without the factor $1/\sqrt{m}$.
- The source writes the target as `f_d`, with the dimension as a subscript, and the number of features as `N`.
- The source gives no name to $\zeta$; the signal strength of its theorems is the signal-to-noise ratio it defines in Assumption 3 as $F_1^2$ over the sum of $F_\star^2$ and the noise variance $\sigma^2$, and it enters the risk of its Theorem 1 and not the two functions above.
- The theorem needs $\lambda > 0$ fixed while the sizes grow. The curve without regularization is obtained by letting $\lambda \to 0$ afterwards, and the authors stress that this need not be the risk of the minimum-norm interpolant at finite size.
- In the ridgeless limit the bias $\mathcal{B}$ and the variance $\mathcal{V}$ of the source both diverge at the interpolation threshold $m = n$ (Proposition 5.1, item 2 of the source), so the limiting error diverges there. For a small fixed $\lambda > 0$ the source shows the peak in the curves it plots from the asymptotic formula and says it becomes less prominent as the regularization grows (Figure 3 and the paragraph after it); it states no theorem that the limiting error of a fixed $\lambda > 0$ peaks there.
