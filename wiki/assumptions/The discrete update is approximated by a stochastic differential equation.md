---
type: assumption
summary: The discrete update is approximated by a stochastic differential equation, with the discretization error negligible when the gradients or the learning rates are small enough.
axis: algorithm
source: "[[mandt2017stochastic]]"
locator: "Section 3.2, Assumption 3"
review: draft
---

The finite-difference equation of the discrete update is approximated by a stochastic differential equation, and the discretization error is negligible because either the gradients or the learning rates are small enough.

```quote
We assume that we can approximate the finite-difference equation (8) by the stochastic differential equation (9). This assumption is justified if either the gradients or the learning rates are small enough that the discretization error becomes negligible.
```

## Remarks

- The source's Assumption 3 is the approximation itself; a small learning rate is one of the two justifications it gives, the other being small gradients (Section 3.2).
- The approximation turns the discrete iteration into the continuous-time Ornstein–Uhlenbeck process whose stationary distribution the result computes.
