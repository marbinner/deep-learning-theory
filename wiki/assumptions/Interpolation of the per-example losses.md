---
type: assumption
summary: At a minimizer of the training objective, every per-example loss is zero.
axis: objective
source: "[[ma2018power]]"
locator: "Assumption 1"
review: draft
---

Let the training objective be $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n} \ell_i(\theta)$, where $\ell_i(\theta) = \ell(f(x_i; \theta), y_i)$ is the loss on training example $i$. For every minimizer $\theta^\star$ of $\mathcal{L}$, every per-example loss vanishes:

$$\ell_i(\theta^\star) = 0 \qquad \text{for all } i = 1, \dots, n.$$

```quote
Next, we state our key assumption in this work. This assumption describes the interpolation setting, which is aligned with what we usually observe in over-parametrized settings in modern machine learning.

#### Assumption 1 (Interpolation) .

Let ${\boldsymbol{w}}^{*}\in\mathop{\mathrm{argmin}}_{{\boldsymbol{w}}\in\mathbb{R}^{d}}\mathcal{L}({\boldsymbol{w}})$. Then, for all $1\leq i\leq n$, $\ell_{i}({\boldsymbol{w}}^{*})=0$.
```

## Remarks

- The source writes the parameters `w`, the minimizer `w^{*}` and the loss `\ell_i`; the wiki writes $\theta$, $\theta^\star$ and $\ell_i$.
- For non-negative losses this says that the common minimizer fits every example with zero loss, which is the sense in which the model interpolates the training data. The assumption is on the objective at its minimizer, while [[Interpolation of the training data]] is about what the trained model fits.
- The source notes that if a common minimizer of the per-example losses exists, subtracting $\ell_i(\theta^\star)$ from each loss gives an equivalent problem whose losses are non-negative and vanish at $\theta^\star$ ([[ma2018power]], Section 3).
