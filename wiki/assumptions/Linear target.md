---
type: assumption
summary: The labels are given by a linear function of the input with a fixed coefficient vector.
axis: target
source: "[[dascoli2020double]]"
locator: "Section 2, Eq. (3); Appendix B, Assumption 3"
review: draft
---

The labels are given by a linear function of the input: there is a fixed coefficient vector $\beta$ such that the noiseless value of the label of an input $x$ is $x^\top \beta$.

```quote
The labels are given by a linear ground truth, or teacher function:

$\displaystyle y_{\mu}=$
$\displaystyle f_{d}(\bm{X}_{\mu})+\epsilon_{\mu},\quad f_{d}(\bm{x})=\langle\bm{\beta},\bm{x}\rangle,\quad||\bm{\beta}||=F,\quad\epsilon_{\mu}\sim\mathcal{N}(0,\tau)\,.$
```

> [!notation]
> - $\beta$ — the coefficient vector of the linear model.

## Remarks

The linearity is a condition on the target alone; the distribution of the additive noise is a separate condition.
