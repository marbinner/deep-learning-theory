---
type: result
summary: With a fixed compute budget and no other constraint, the fitted learning curves give an optimal allocation in which model size grows as the 0.73 power of compute, the number of steps hardly grows, and training stops well before convergence.
rigor: empirical
provenance: published
source: "[[kaplan2020scaling]]"
locator: "Section 6 and Table 6"
uses: ["[[Power-law scaling of the loss with parameters, data and compute]]", "[[Joint dependence of the loss on model size and dataset size]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

With a fixed training compute budget $C$ and no constraint on the model size or the available data, the allocation that minimises the loss fitted in [[Power-law scaling of the loss with parameters, data and compute]] and [[Joint dependence of the loss on model size and dataset size]] is

$$p \propto C^{0.73}, \qquad B \propto C^{0.24}, \qquad t \propto C^{0.03}, \qquad n = B t \propto C^{0.27},$$

where $p$ is the number of non-embedding parameters, $B$ the batch size, $t$ the number of parameter updates and $n$ the number of training tokens. The loss at the optimum follows $R(C) \asymp C^{-0.050}$. The allocation spends most of a growing budget on larger models, increases the data only slowly, and stops training well before convergence: the fitted optimum is about ten per cent above the converged loss.

## Method

The exponents are obtained by substituting $t = C/(6 p B)$ into the fitted learning curve $R(p,t)$ and minimising over $p$ at fixed $C$, which gives $R(C)$ and the allocation as power laws; the paper then checks them against the empirical optimum at each budget. The empirical fits are $p \propto C^{0.73}$, $B \propto C^{0.24}$ and $t \propto C^{0.03}$, and the prediction from the learning-curve fit is $p \propto C^{0.71}$. The paper notes that a model between $0.6$ and $2.2$ times the optimal size costs at most about twenty per cent more compute.

## Remarks

- The paper states that the measured exponent for the number of steps is small enough that the results "may even be consistent with an exponent of zero".
- The batch size in the allocation is scaled as the critical batch size of their Section 5.1, at which the time and compute costs of data parallelism are balanced.
- The paper compares this allocation with training to convergence: compute-efficient training uses about $7.7$ times fewer parameter updates, $2.7$ times more parameters and $65$ per cent less compute to reach the same loss (Appendix B.3).
- [[hoffmann2022training]] estimate different exponents for the same question from a larger set of models and a matched learning-rate schedule; see [[Compute-optimal allocation scales parameters and data equally]].
