---
type: assumption
summary: The target is a Lipschitz single-index function of one unit direction with a nonzero linear component, plus independent sub-Gaussian label noise.
axis: target
source: "[[ba2022highdimensional]]"
locator: "Assumption 1 and Assumption 2"
implies: ["[[Label whose mean depends on one hidden direction]]"]
review: draft
---

The labels are $y = q(\beta_\star^\top x) + \varepsilon$, where $\beta_\star \in \mathbb{R}^d$ is a deterministic direction of unit norm, $q$ is a Lipschitz link function with zero constant Hermite coefficient and a nonzero linear Hermite coefficient, and $\varepsilon$ is independent sub-Gaussian label noise with mean zero and variance $\sigma^2$.

```quote
Labels are generated as $y_{i}=f^{*}(\boldsymbol{x}_{i})+\varepsilon_{i}$, where $\boldsymbol{x}_{i}\stackrel{{\scriptstyle\mathrm{\tiny{i.i.d.}}}}{{\sim}}\mathcal{N}(0,\boldsymbol{I})$, $\varepsilon_{i}$ is i.i.d. sub-Gaussian noise with mean $0$ and variance $\sigma_{\varepsilon}^{2}$, and the teacher $f^{*}$ is $\lambda_{\sigma}$-Lipschitz with $\mathopen{}\mathclose{{\left\|{f^{*}}}}\right\|_{L^{2}}=\Theta_{d}(1)$. [...] $f^{*}(\boldsymbol{x})=\sigma^{*}(\langle\boldsymbol{x},\boldsymbol{\beta}_{*}\rangle),$ where $\boldsymbol{\beta}_{*}\in\mathbb{R}^{d}$ is a deterministic signal with $\mathopen{}\mathclose{{\left\|{\boldsymbol{\beta}_{*}}}}\right\|=1$, and $\sigma^{*}$ is Lipschitz with $\mu_{0}^{*}=0$, $\mu_{1}^{*}\neq 0$ defined in (3.4).
```

> [!notation]
> - $\beta_\star$ — the unit direction of the single-index teacher.
> - $q$ — the link function of the single-index teacher.
> - $\varepsilon$ — the additive label noise.
> - $\mu_1^\star$ — the coefficient of the linear Hermite component of the teacher.

## Remarks

- The source writes the link as `\sigma^{*}` and the direction as `\boldsymbol{\beta}_{*}`; this note writes $q$ and $\beta_\star$, because the wiki reserves $\sigma$ for a standard deviation and writes a true or optimal quantity with a star.
- The source defines $\mu_1^\star$ as the coefficient of the linear component of the teacher; the nonzero linear Hermite coefficient of $q$ is this quantity up to normalization.
