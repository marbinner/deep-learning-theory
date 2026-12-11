---
type: definition
kind: procedure
family: schedule
summary: "The rule that sets the learning rate at step $t$ to the starting rate times the exponential of the decay rate times the step, the continuous counterpart of the step-decay schedule."
axis: algorithm
source: "[[ge2019step]]"
locator: "Section 4, Equation 7"
decay: exponential
about: ["[[Learning rate schedules and warmup]]"]
review: draft
---

**Exponential decay** is the rule that sets the learning rate at step $t$ to the starting learning rate times the exponential of the decay rate times the step:

$$\eta_t = \eta_0\,\exp(-\gamma t),$$

[[ge2019step]] call it the continuous counterpart of the step-decay schedule, which cuts the rate by a constant factor every constant number of epochs, and they use it as one of the three schemes of their experiment on a residual network trained on CIFAR-10, where it beats the two polynomial schemes they compare it with. The source writes the decay rate `b`; this note writes it $\gamma$, because `b` is the bias vector in [[Notation for data and models]].

```quote
We present experimental validation on the suitability of the Step-decay schedule (or more precisely, its continuous counterpart, which is the exponentially decaying schedule), and compare its with the polynomially decaying stepsize schedules. In particular, we consider the use of: [...] Where, we perform a systematic grid search on the parameters $\eta_{0}$ and $b$. [...] These results demonstrate that the exponential scheme convicingly outperforms the polynomial step-size schemes.
```

> [!notation]
> - $\eta_0$ — the learning rate at step $0$; the source writes it `η_0`.
> - $\gamma$ — the decay rate of the schedule; the source writes it `b`.

## Remarks

- The step-decay schedule of Algorithm 1 takes the number of iterations as input; the paper's experiment runs the exponential scheme over a 100-epoch horizon like every other schedule, with its decay rate tuned for each end time (Tables 3 and 4, Section 4).
- The source picks the decay rate `b` by grid search on a validation set, together with the starting rate `η_0` (Section 4), and keeps the learning rate from falling below $10^{-4}$ in its cifar-10 experiments (Appendix E.2).
- The hub line that planned this page describes the schedule as multiplying the learning rate by a constant factor at each step; this note reads Equation 7 as that rule in continuous time, where the factor is $\exp(-\gamma)$ per unit of $t$.