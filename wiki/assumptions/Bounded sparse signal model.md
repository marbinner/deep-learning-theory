---
type: assumption
summary: "Beyond sparsity, the coefficients are white and bounded away from zero, the noise is white and bounded, and coefficients and noise are decorrelated: the Basic and Bounded signal model of gribonval2015sparse."
axis: data
source: "[[gribonval2015sparse]]"
locator: "Section II-C 1, Assumptions A and B"
assumes: ["[[Sparse signals from a reference dictionary]]"]
review: draft
---

In addition to the [[Sparse signals from a reference dictionary]], the coefficient vector $\boldsymbol{\alpha}^{o}$ and the noise $\boldsymbol{\varepsilon}$ satisfy, writing $\mathbf{s}^{o} = \mathrm{sign}(\boldsymbol{\alpha}^{o})$ for the signs of the coefficients and conditioning on the support $\mathrm{J}$:

**Assumption A (Basic signal model)** — equations (6)-(10) of the source:

- the coefficients are white, $\mathbb{E}\{\boldsymbol{\alpha}^{o}_{\mathrm{J}}[\boldsymbol{\alpha}^{o}_{\mathrm{J}}]^{\top} \mid \mathrm{J}\} = \mathbb{E}\{\alpha^2\}\,\mathbf{I}$, and their signs too, $\mathbb{E}\{\mathbf{s}^{o}_{\mathrm{J}}[\mathbf{s}^{o}_{\mathrm{J}}]^{\top} \mid \mathrm{J}\} = \mathbf{I}$, with the coefficients and signs decorrelated, $\mathbb{E}\{\boldsymbol{\alpha}^{o}_{\mathrm{J}}[\mathbf{s}^{o}_{\mathrm{J}}]^{\top} \mid \mathrm{J}\} = \mathbb{E}\{|\alpha|\}\,\mathbf{I}$;
- the noise is white and uncorrelated with the coefficients and their signs, $\mathbb{E}\{\boldsymbol{\varepsilon}\boldsymbol{\varepsilon}^{\top}\mid\mathrm{J}\} = \mathbb{E}\{\varepsilon_{\mathrm{noise}}^2\}\,\mathbf{I}$ and $\mathbb{E}\{\boldsymbol{\varepsilon}[\boldsymbol{\alpha}^{o}_{\mathrm{J}}]^{\top} \mid \mathrm{J}\} = \mathbb{E}\{\boldsymbol{\varepsilon}[\mathbf{s}^{o}_{\mathrm{J}}]^{\top} \mid \mathrm{J}\} = 0$.

**Assumption B (Bounded signal model)** — equations (12)-(14), which complete Assumption A for sparse recovery:

- every non-zero coefficient is bounded away from zero, $\mathbb{P}(\min_{j\in\mathrm{J}}|\boldsymbol{\alpha}^{o}_{j}|<\underline{\alpha} \mid \mathrm{J})=0$ for some $\underline{\alpha}>0$, and the coefficient vector and the noise are bounded, $\mathbb{P}(\lVert\boldsymbol{\alpha}^{o}\rVert_2>\bar{\alpha})=0$ and $\mathbb{P}(\lVert\boldsymbol{\varepsilon}\rVert_2>\bar{\varepsilon})=0$ for some $\bar{\alpha}, \bar{\varepsilon}$.

The flatness of the coefficients is measured by $\kappa_{\alpha} = \mathbb{E}|\alpha|/\sqrt{\mathbb{E}\alpha^2} \le 1$. No independence among the entries of $\boldsymbol{\alpha}^{o}$ is required.

```quote
Assumption A (Basic signal model) . [...] In light of these assumptions we define the shorthand $$\kappa_{\alpha}\triangleq\frac{{\mathbb{E}}|\alpha|}{\sqrt{{\mathbb{E}}\alpha^{2}}}.$$ (11) By Jensen's inequality, we have $\kappa_{\alpha}\leqslant 1$ [...] A boundedness assumption will complete Assumption A to handle sparse recovery in our proofs. [...] Assumption B (Bounded signal model) . [...] Remark 1 . Note that neither Assumption A nor Assumption B requires that the entries of ${\boldsymbol{\alpha}}^{o}$ indexed by ${\mathrm{J}}$ be i.i.d.
```

> [!notation]
> - $\mathbf{s}^{o}$ — the sign vector of the coefficients, $\mathrm{sign}(\boldsymbol{\alpha}^{o})$.
> - $\mathrm{sign}$ — the sign of a number, $-1$, $0$ or $1$.
> - $\underline{\alpha}$ — the lower bound on the magnitude of every non-zero coefficient.
> - $\bar{\alpha}$ — the almost-sure upper bound on the norm of the coefficient vector.
> - $\bar{\varepsilon}$ — the almost-sure upper bound on the norm of the noise.
> - $\varepsilon_{\mathrm{noise}}$ — the standard deviation of the noise: its variance is $\varepsilon_{\mathrm{noise}}^2$; the source writes `$\varepsilon^2$` for the variance.
> - $\kappa_{\alpha}$ — the flatness of the coefficients, $\mathbb{E}|\alpha|/\sqrt{\mathbb{E}\alpha^2}$.
> - $\mathbf{I}$ — the identity matrix.

## Remarks

- The source relates the bounded model to a model of Agarwal et al. in which the non-zero coefficients all lie between $1$ and some constant; it notes the assumptions do not assume a Bernoulli-Gaussian or $k$-sparse Gaussian shape.
- The whiteness and decorrelation conditions are stated conditionally on the support, which may itself change the conditional distribution of the coefficients.