---
type: assumption
aliases: [Well-specified linear model]
summary: Labels are a linear function of the input plus independent noise with mean zero and fixed variance.
axis: [data, target]
source: "[[hastie2022surprises]]"
locator: "Eqs. (1) and (2)"
models: ["[[Linear regression]]"]
review: draft
---

The pairs $(x_i, y_i)$, $i = 1, \dots, n$, are independent and identically distributed. The inputs $x_i \in \mathbb{R}^p$ have mean zero and covariance $\Sigma$, and the labels are

$$y_i = x_i^\top \beta + \varepsilon_i ,$$

where $\beta \in \mathbb{R}^p$ is fixed, and the noise $\varepsilon_i$ has mean zero and variance $\sigma^2$. Eq. (1) draws the pair $(x_i, \varepsilon_i)$ from a product measure, so the noise is also independent of the input.

```quote
We assume to be given i.i.d. data $(y_{i},x_{i})$, $i\leq n$, with $x_{i}\in{\mathbb{R}}^{p}$ a feature vector and $y_{i}\in{\mathbb{R}}$ a response variable. These are distributed according to the model (see Section 2 for further definitions)

$$\displaystyle(x_{i},\epsilon_{i})\sim P_{x}\times P_{\epsilon},\quad i=1,\ldots,n,$$ (1)

$$\displaystyle y_{i}=x_{i}^{T}\beta+\epsilon_{i},\quad i=1,\ldots,n,$$ (2)

where, $P_{x}$ is a distribution on $\mathbb{R}^{p}$ such that ${\mathbb{E}}(x_{i})=0$, $\mathrm{Cov}(x_{i})=\Sigma$, and $P_{\epsilon}$ is a distribution on $\mathbb{R}$ such that ${\mathbb{E}}(\epsilon_{i})=0$, ${\rm Var}(\epsilon_{i})=\sigma^{2}$.
```

> [!notation]
> - $\beta$ — the coefficient vector of the linear model.
> - $\varepsilon$ — the label noise.

## Remarks

The model is *well specified*: the target is linear in the features that the learner uses. A result that needs a particular input distribution, such as [[isotropic features with independent entries]], states it as a further assumption.
