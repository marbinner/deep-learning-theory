---
type: definition
kind: procedure
summary: A training procedure that applies FORCE regression to a recurrent network only during the delay and response intervals where target signals are defined.
axis: algorithm
source: "[[ghazizadeh2021slow]]"
locator: "Section 0.13, Optimization method"
review: draft
---

**Temporally restricted FORCE training** is the training procedure of [[ghazizadeh2021slow]] in which optimization acts on a recurrent network only during the intervals of each trial where target signals are defined: it regresses a low-dimensional latent memory readout during delay periods and an output readout during the response interval, using recursive least squares (FORCE), and leaves the remaining temporal epochs unconstrained. The source calls the loss restricted to those intervals a temporally restricted error kernel (Section 0.13).

```quote
In our framework, optimization occurs only during the relevant temporal intervals in which these target signals are defined (Fig. 1a), which we term a temporally restricted error kernel.
[...]
Within the temporal error kernel, we deploy the FORCE method for parametric regression in RNNs. Here, $\textbf{W}_{o}$ and $\textbf{W}_{d}$ are updated using recursive least squares [33].
```

## Remarks

- In the source, the error kernel promotes an invariant latent linear representation during delay periods and the task output at the response interval, while activity outside those intervals does not enter the error (Section 0.13, Eqs. (4)-(6)).
- The source reports that the indirect fixed-point mechanism arises after using this kernel; the native FORCE method without it gave poor trainability and fragile networks (Section 0.9).
