---
type: paper
title: "Diffusion Approximations for Online Principal Component Estimation and Global Convergence"
authors: [Chris Junchi Li, Mengdi Wang, Han Liu, Tong Zhang]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1808.09645"
summary: "Describes Oja's iteration for the leading principal component by differential equations with and without noise, in three phases: escape from a saddle point, fast passage, and fluctuation around the solution."
review: draft
---

## What it shows

- Studies Oja's iteration, which is projected online SGD for the leading principal component, with a constant learning rate `β` and bounded samples in a fixed dimension (Assumption 2.1).
- Theorem 3.1: as `β` goes to zero, the iteration with time counted in units of $1/\beta$ converges to an ordinary differential equation that has the coordinate vectors as its rest points.
- Theorem 3.2: near a rest point the deviations, divided by $\sqrt\beta$, converge to an Ornstein-Uhlenbeck process. It is unstable at every rest point but the leading principal component.
- Section 4 puts the pieces together. In the first phase, from a saddle point, the first coordinate grows like $\sqrt\beta$ times a normal variable times an exponential (Eq. (4.4)). So the time to cross a level is a logarithm of $1/\beta$ plus the logarithm of the inverse of the absolute value of this variable (Eq. (4.5)). The authors note that the noise helps the iteration to leave the saddle.

## Limits

- The two theorems hold over bounded times. The times in Section 4 are of the order of a logarithm, and the authors call the analysis heuristic (Section 1).
- The dimension is fixed, and the start in the first phase is the saddle itself, so the random start of high dimension is not in the formula.

> [!notation]
> - $\beta$ — the learning rate of the iteration.
