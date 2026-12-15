---
type: definition
kind: quantity
summary: "The load at which the volume of weight vectors that fit every training pattern with the required margin vanishes, as a function of that margin."
source: "[[malatesta2023high]]"
locator: "Section 2.6"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **critical storage capacity** $\omega_{\mathrm{c}}(\kappa)$ is the largest load $\omega = n/d$, the number of training patterns per input dimension, at which the Gardner volume of weight vectors that fit every pattern with margin at least $\kappa$ is non-zero, in the limit $d \to \infty$ with $\omega$ fixed. The Gardner volume is the measure of the weight vectors that satisfy the margin constraints: the integral over the weight space of the product over patterns of the indicator that the pattern is classified with the required margin. Above the critical load the set of consistent weight vectors is empty; at it the volume vanishes.

```quote
It is interesting to notice that in both models, for a fixed value of $\kappa$, there is a critical value of $\alpha$ such that the typical distance between solutions goes to zero, i.e. the solution space shrinks to a point as we approach it. The corresponding entropy diverges to $-\infty$ at this value of $\alpha$. This defines what we have called SAT/UNSAT transition $\alpha_{c}(\kappa)$ in the spherical case.
```

> [!notation]
> - $\omega$ — the load: the number of training patterns per input dimension, $\omega = n/d$. The source writes it `\alpha`.
> - $\omega_{\mathrm{c}}$ — the critical load at which the volume of consistent weight vectors vanishes; $\omega_{\mathrm{c}}(\kappa)$ is its value at margin $\kappa$.
> - $\kappa$ — the margin required of every training pattern in the constraints; the source writes it `\kappa`.

## Remarks

- For a non-negative margin the solution space of the spherical perceptron is convex, and the replica-symmetric calculation gives the critical capacity (source, Section 2.6). For a negative margin the space is non-convex and the replica-symmetric value is only an upper bound and is not correct (source, Section 2.6).
- In the binary perceptron the calculation is not correct in the same way: the entropy cannot be negative, and a one-step replica-symmetry-breaking ansatz is needed for the transition (source, Section 2.6).