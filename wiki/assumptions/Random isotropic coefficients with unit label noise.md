---
type: assumption
summary: Labels are a linear function of the input with an arbitrary zero-mean random coefficient vector of isotropic covariance and mutually independent centered noise of variance one.
axis: target
source: "[[dobriban2015high]]"
locator: "Section 2 and Assumption B"
models: ["[[Linear regression]]"]
review: draft
---

The labels are $y_i = x_i^\top \beta + \varepsilon_i$ for $i = 1, \dots, n$, where $x_i$ are the rows of the design matrix $X$, the coefficient vector $\beta \in \mathbb{R}^p$ is random with mean zero and covariance $\mathbb{E}[\beta \beta^\top] = (\varsigma^2 / p) I_p$ for $\varsigma^2 = \mathbb{E}\lVert\beta\rVert^2$, and the label noises $\varepsilon_i$ are mutually independent, independent of the design and the coefficients, centered, and have variance one.

```quote
Suppose that we have data drawn from a $p$-dimensional random-design linear model with $n$ independent observations $y_{i}=x_{i}\cdot w+\varepsilon_{i}$. The noise terms $\varepsilon_{i}$ are independent, centered, with variance one, and are independent of the other random quantities. [...]
We make the following random weights assumption, where $\smash{\alpha^{2}=\mathbb{E}[\left\lVert w\right\rVert_{2}^{2}]}$ is the expected signal strength.

#### Assumption B .

(random regression coefficients)
The true weight vector $w$ is random with $\smash{\mathbb{E}\left[w\right]=0}$, and $\smash{\operatorname{Var}\left[w\right]}$ = $\smash{p^{-1}\alpha^{2}I_{p\times p}}$.
```

> [!notation]
> - $\beta$ — the coefficient vector of the linear model.
> - $\varsigma^2$ — the expected squared norm of the true coefficient vector: the signal strength.
> - $\varepsilon_i$ — the label noise.

## Remarks

- The source calls the coefficient vector `w` and states its covariance as a scalar over the dimension times the identity; this note writes $\beta$ for the true coefficient, as [[linear model with additive noise]] does.
