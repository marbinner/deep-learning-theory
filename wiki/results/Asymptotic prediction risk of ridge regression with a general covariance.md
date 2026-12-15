---
type: result
summary: The out-of-sample prediction risk of ridge regression with a general population covariance converges almost surely to an explicit function of the companion Stieltjes transform.
rigor: proved
kind: theorem
provenance: published
source: "[[dobriban2015high]]"
locator: "Theorem 2.1"
assumes: ["[[Random design with a general covariance]]", "[[Random isotropic coefficients with unit label noise]]", "[[Proportional asymptotics]]"]
independent-of: [initialization]
uses: ["[[Stieltjes transform of a measure]]", "[[Out-of-sample prediction risk]]"]
about: ["[[Deterministic equivalents]]"]
models: ["[[Linear regression]]"]
frameworks: ["[[Deterministic equivalents]]", "[[Random matrix theory]]"]
review: draft
---

Let the design $X = Z\Sigma^{1/2}$ and the labels $y = X\beta + \varepsilon$ satisfy the [[random design with a general covariance]] and [[random isotropic coefficients with unit label noise]] assumptions, with $p/n \to \gamma$ under [[proportional asymptotics]]. The ridge estimator is

$$\tilde\beta_\lambda = \left(X^\top X + \lambda n I_p\right)^{-1} X^\top y, \qquad \lambda > 0.$$

Let $\widehat{S} = n^{-1}X^\top X$ be the sample covariance, let $s(\zeta)$ be the Stieltjes transform of the limiting spectral distribution $F$ of $\widehat{S}$, and let $\upsilon(\zeta)$ be the companion Stieltjes transform of the limiting spectral distribution of $n^{-1}XX^\top$, related to $s$ by

$$\gamma\left(s(\zeta) + \frac{1}{\zeta}\right) = \upsilon(\zeta) + \frac{1}{\zeta}, \qquad \zeta \in \mathbb{C} \setminus \mathbb{R}_+,$$

with derivative $s'(\zeta) = \int \mathrm{d}F(u)/(u-\zeta)^2$ and $\upsilon'(\zeta) = \gamma(s'(\zeta) - \zeta^{-2}) + \zeta^{-2}$. Write $\varsigma^2 = \mathbb{E}\lVert\beta\rVert^2$ for the signal strength. Then the [[out-of-sample prediction risk|prediction risk]] $R_X(\tilde\beta_\lambda; \beta) = \mathbb{E}[(y - x^\top \tilde\beta_\lambda)^2 \mid X]$ of a fresh example from the same distribution converges almost surely to

$$R_\lambda = \frac{1}{\lambda\, \upsilon(-\lambda)}\left\{1 + \left(\frac{\lambda \varsigma^2}{\gamma} - 1\right)\left(1 - \frac{\lambda\, \upsilon'(-\lambda)}{\upsilon(-\lambda)}\right)\right\}.$$

At the optimal penalty $\lambda^\star = \gamma/\varsigma^2$, the risk converges to $R_{\lambda^\star} = 1/(\lambda^\star \upsilon(-\lambda^\star))$, and $\lambda^\star$ minimizes $R_\lambda$.

```quote
Under Assumptions Assumption A and Assumption B, suppose moreover that the eigenvalues of $\Sigma$ are uniformly bounded above: [...]
$\|\Sigma\|_{op}\leq C$, for all $p$. Also assume $\smash{\mathbb{E}\left[Z_{ij}^{12}\right]<C}$ for all $p$. Then,

- 1.

Writing $\gamma_{p}=p/n$ and $\lambda_{p}^{*}=\gamma_{p}\alpha^{-2}$, the finite sample predictive risk $r_{\lambda^{*}_{p}}(X)$ converges almost surely

$\displaystyle r_{\lambda_{p}^{*}}(X)$
$\displaystyle=1+\frac{\gamma_{p}}{p}\operatorname{tr}\left(\Sigma\left(\widehat{\Sigma}+\frac{\gamma_{p}}{\alpha^{2}}I_{p\times p}\right)^{-1}\right)$

(6)

$\displaystyle\rightarrow_{a.s.}R^{*}(H,\alpha^{2},\gamma):=\frac{1}{\lambda^{*}v(-\lambda^{*})},$

where $\lambda^{*}=\gamma\alpha^{-2}$.

- 2.

Moreover, for any $\lambda>0$, the predictive risk converges almost surely to the limiting predictive risk $R_{\lambda}(H,\alpha^{2},\gamma)$, where

$$R_{\lambda}(H,\alpha^{2},\gamma)=\frac{1}{\lambda v(-\lambda)}\left\{1+\left(\frac{\lambda\alpha^{2}}{\gamma}-1\right)\left(1-\frac{\lambda v^{\prime}(-\lambda)}{v(-\lambda)}\right)\right\}.$$

The choice $\lambda^{*}$ minimizes $R_{\lambda}(H,\alpha^{2},\gamma)$.
```

> [!notation]
> - $Z$ — the $n \times p$ matrix with i.i.d. entries of mean zero and variance one; the design is $X = Z\Sigma^{1/2}$.
> - $\beta$ — the coefficient vector of the linear model.
> - $\varsigma^2$ — the expected squared norm of the true coefficient vector.
> - $\varepsilon$ — the label noise.
> - $\tilde\beta_\lambda$ — the ridge estimator at penalty $\lambda$.
> - $\widehat{S}$ — the sample covariance $n^{-1}X^\top X$.
> - $F$ — the limiting spectral distribution of $\widehat{S}$.
> - $s(\zeta)$ — the Stieltjes transform of the asymptotic eigenvalue density of the model; the source writes it $m(z)$.
> - $\upsilon(\zeta)$ — the companion Stieltjes transform of the limiting spectral distribution of $n^{-1}XX^\top$.
> - $\lambda^\star$ — the optimal ridge penalty $\gamma/\varsigma^2$.
> - $\zeta$ — the complex spectral parameter outside the nonnegative real axis.
> - $\mathbb{R}_+$ — the nonnegative real half line.

## Proof

The source proves the result in Section 2 and its supplement, using the Ledoit–Péché formula for weighted traces of the sample covariance resolvent and the fixed-point equation for the companion Stieltjes transform.

## Remarks

- The theorem describes the predictive risk of ridge regression conditional on the training design, averaged over the random coefficients and the label noise; the limit depends on the population covariance only through the Stieltjes transform of the limiting sample spectrum and its companion.
- The optimal penalty $\lambda^\star = \gamma/\varsigma^2$ does not depend on the population covariance $\Sigma$; the minimal risk does depend on it through $\upsilon(-\lambda^\star)$.
- The source writes the true coefficients as `w`, the sample covariance as `\widehat{\Sigma}`, the aspect ratio as `\gamma_p = p/n`, and the limiting risk as `R_\lambda(H, \alpha^2, \gamma)`; this note writes $\beta$ for the coefficients and drops the arguments from the subscript when no confusion arises.
