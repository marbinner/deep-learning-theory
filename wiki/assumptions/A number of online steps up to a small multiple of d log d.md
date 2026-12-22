---
type: assumption
summary: "Online training runs for at most a small constant times the input dimension times its logarithm many steps, and only while the weights stay in a fixed ball."
axis: regime
source: "[[gheissari2025universality]]"
locator: "Theorem 1.4"
review: draft
---

The input dimension goes to infinity. The number of steps is at most $\varepsilon\, d \log d$, and it ends earlier if the weights leave a ball of fixed radius around zero. In the source this also holds for the weights of the run that serves for comparison, on Gaussian inputs from the same start. The constant $\varepsilon > 0$ does not depend on the dimension, but it is small: it depends on the learning rate and on how evenly the weights are spread over the coordinates.

```quote
There exists $\varepsilon(\zeta,c_{\textsc{lr}})>0$ such that the following holds for all $\bm{\mu}\in\mathcal{D}_{\zeta}$, and step-size $\delta=\frac{c_{\textsc{lr}}}{d}$.
```

> [!notation]
> - $\varepsilon$ — a small positive constant that sets how many steps the statement covers.

## Remarks

- With a learning rate of order $1/d$, this is longer by a factor of order $\log d$ than the time in [[A number of online steps of order one over the learning rate]].
- A target of information exponent two needs a constant times $d \log d$ online steps to be found from a random start. A small enough $\varepsilon$ stops before that.
