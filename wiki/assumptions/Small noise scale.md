---
type: assumption
summary: The ratio of the learning rate to the batch size is taken to zero.
axis: algorithm
source: "[[jastrzebski2018three]]"
locator: "Section 2.3"
review: draft
---

The ratio $\eta/B$ of the learning rate to the batch size is taken to zero.

```quote
We will instead take the limit of vanishingly small learning rate to batch size ratio, assume an isotropic covariance matrix, and allow the process to continue for exponentially long times to reach equilibrium.
```

## Remarks

- The source states the condition together with an isotropic gradient covariance ([[Isotropic gradient covariance]]) and equilibration at infinite time ([[Infinite training time]]); each is a condition of its own.
- The paper does not say that the ratio limit is what makes the Euler–Maruyama discretization accurate: it says that the only independent effect of the learning rate is to control the step size of the discretization (Section 2.1), and that discretization errors become important when the learning rate gets large (Section 3.5).
- The condition is on the ratio, not on the learning rate alone: a small learning rate with a small batch can have a large noise scale, and the paper's approximation is about the ratio that sets the noise.
