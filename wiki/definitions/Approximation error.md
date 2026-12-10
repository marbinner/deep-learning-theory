---
type: definition
kind: quantity
summary: The approximation error of a target by a class of functions is the distance from the target to the closest function in the class, measured in a norm or against a probability measure.
review: draft
---

For a target $f^\star$, a class $\mathcal{F}$ of functions and a probability measure $\mu$, the **squared approximation error** is

$$\inf_{f \in \mathcal{F}} \int \lvert f(x) - f^\star(x) \rvert^2 \, \mathrm{d}\mu(x) .$$

For functions on a compact set the error is also measured in the supremum norm, $\sup_{x \in \mathcal{K}} \lvert f(x) - f^\star(x) \rvert$, and a bound on either quantity is a statement about how well the class approximates the target.

> [!notation]
> - $\mu$ — the probability measure against which the squared error is integrated.
> - $\mathcal{K}$ — the compact set on which the uniform error is measured.

## Remarks

- The error is a property of the target, the class and the measure, not of a training run. A theorem that bounds it chooses the function in the class; it does not say that training finds it.
- [[Universal approximation property]] says that the error can be made arbitrarily small for every target in a class; a rate says how fast it falls as the size of the class grows.
