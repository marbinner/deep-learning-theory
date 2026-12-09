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

The training data $(x_i, y_i)$, $i = 1, \dots, n$, are independent and identically distributed. The inputs $x_i \in \mathbb{R}^p$ have mean zero and covariance $\Sigma$, and the labels are

$$y_i = x_i^\top \beta + \varepsilon_i ,$$

where $\beta \in \mathbb{R}^p$ is fixed and the noise $\varepsilon_i$ is independent of $x_i$, with mean zero and variance $\sigma^2$.

> [!notation]
> - $\beta$ — the coefficient vector of the linear model.
> - $\varepsilon$ — the label noise.

## Remarks

The model is *well specified*: the target is linear in the features that the learner uses. A result that needs a particular input distribution, such as [[isotropic features with independent entries]], states it as a further assumption.
