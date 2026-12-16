---
type: assumption
summary: The labels are a Lipschitz function of Gaussian inputs plus independent mean-zero sub-Gaussian label noise with finite variance.
axis: target
source: "[[ba2022highdimensional]]"
locator: "Assumption 1"
review: draft
---

The inputs $x$ are standard Gaussian, and the labels are $y = f^\star(x) + \varepsilon$, where $f^\star$ is a Lipschitz teacher with $\lVert f^\star \rVert_{L^2} = \Theta_d(1)$ and $\varepsilon$ is independent sub-Gaussian noise with mean zero and variance $\sigma^2$. The teacher need not be single-index; a result that needs a single-index teacher assumes [[Single-index teacher with sub-Gaussian label noise]] in addition.

```quote
Labels are generated as $y_{i}=f^{*}(\boldsymbol{x}_{i})+\varepsilon_{i}$, where $\boldsymbol{x}_{i}\stackrel{{\scriptstyle\mathrm{\tiny{i.i.d.}}}}{{\sim}}\mathcal{N}(0,\boldsymbol{I})$, $\varepsilon_{i}$ is i.i.d. sub-Gaussian noise with mean $0$ and variance $\sigma_{\varepsilon}^{2}$, and the teacher $f^{*}$ is $\lambda_{\sigma}$-Lipschitz with $\mathopen{}\mathclose{{\left\|{f^{*}}}}\right\|_{L^{2}}=\Theta_{d}(1)$.
```

> [!notation]
## Remarks

- The source writes the teacher as `f^{*}` and the noise variance as `\sigma_\varepsilon^2`; this note writes $f^\star$ and $\sigma^2$.
- The source also states the Gaussian input distribution in the same assumption; that is recorded separately as [[Isotropic Gaussian covariates]].
- Assumption 2 of the source adds the single-index restriction, recorded as [[Single-index teacher with sub-Gaussian label noise]].
