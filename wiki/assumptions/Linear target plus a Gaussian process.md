---
type: assumption
summary: Labels are a constant plus a linear function of the input plus a non-linear part drawn as a centred isotropic Gaussian process, with independent noise that has mean zero and a finite fourth moment.
axis: target
source: "[[mei2022generalization]]"
locator: "Assumption 3"
review: draft
---

The labels are $y_i = f^\star(x_i) + \varepsilon_i$. The noise variables $\varepsilon_i$ are independent of the inputs and identically distributed, with mean zero, variance $\sigma^2$ and a finite fourth moment. The target, which may change with the dimension $d$, is

$$f^\star(x) = \beta_0 + \beta_1^\top x + h(x) ,$$

where the constant $\beta_0$ and the vector $\beta_1 \in \mathbb{R}^d$ are deterministic, with $\beta_0^2 \to F_0^2$ and $\lVert \beta_1 \rVert^2 \to F_1^2$ as $d \to \infty$. The non-linear part $h$ is a centred Gaussian process on the sphere $\mathbb{S}^{d-1}(\sqrt{d})$ whose covariance depends on two inputs through their inner product alone,

$$\mathbb{E}\left[ h(x) \, h(x') \right] = \kappa_d\left( x^\top x' / d \right) ,$$

with $\kappa_d(1) \to F_\star^2$. The covariance has no constant part and no linear part: for $x$ uniform on that sphere, with first coordinate $x_1$, both $\mathbb{E}\left[\kappa_d(x_1/\sqrt{d})\right]$ and $\mathbb{E}\left[\kappa_d(x_1/\sqrt{d}) \, x_1\right]$ are zero.

> [!notation]
> - $\varepsilon$ — the label noise.
> - $\beta_0$ — the constant part of the target.
> - $\beta_1$ — the coefficient vector of the linear part of the target.
> - $h$ — the non-linear part of the target.
> - $\kappa_d$ — the covariance of the non-linear part, as a function of the inner product of two inputs divided by $d$.
> - $F_0$ — the limit of the absolute value of the constant part of the target.
> - $F_1$ — the limit of the norm of the coefficient vector of the linear part of the target.
> - $F_\star$ — the limit of the standard deviation of the non-linear part of the target.

```quote
We assume $y_{i}=f_{d}({\bm{x}}_{i})+\varepsilon_{i}$, where $(\varepsilon_{i})_{i\leq n}\sim_{iid}\mathbb{P}_{\varepsilon}$ independent of $({\bm{x}}_{i})_{i\leq n}$, with $\mathbb{E}_{\varepsilon}(\varepsilon_{1})=0$, $\mathbb{E}_{\varepsilon}(\varepsilon_{1}^{2})=\tau^{2}$, $\mathbb{E}_{\varepsilon}(\varepsilon_{1}^{4})<\infty$. [...] The nonlinear component $f_{d}^{\mbox{\tiny\rm NL}}({\bm{x}})$ is a centered Gaussian process indexed by ${\bm{x}}\in\mathbb{S}^{d-1}(\sqrt{d})$
```

## Remarks

- A deterministic linear target is the special case without a non-linear part, as Remark 3 of the source says. The condition is then close to the [[linear model with additive noise]], which asks for no fourth moment of the noise and also restricts the inputs.
- The source writes the target as `f_d`, its non-linear part as `f_d^NL`, the covariance as `Σ_d` and the variance of the noise as `τ^2`.
