---
type: assumption
summary: "Each step takes the gradient of a two-dimensional quadratic with fixed eigenvalues. Its axes turn by an independent symmetric random angle before the next step."
axis: [data, algorithm]
models: ["[[Quadratic models of training]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Linear stability of minima under SGD]]", "[[Stochastic stability during training]]"]
review: draft
---

At step $t$ the loss is $\theta^\top H_t\theta/2$, where $H_t$ is a rotation of the diagonal matrix with entries $\alpha>\delta>0$. All losses have the same minimizer at zero. The update is $\theta_{t+1}=(I-\eta H_t)\theta_t$ for a fixed learning rate $\eta>0$.

Between updates, rotate the two eigenvectors together by a fresh copy of an angle $\omega$. The angles have the same law, symmetric about zero, and each is independent of the preceding angles, initial orientation and starting point.

> [!notation]
> - $\alpha$ — larger eigenvalue of each step's Hessian.
> - $\delta$ — smaller eigenvalue.
> - $\omega$ — signed change in the orientation between successive steps.

## Remarks

The initial orientation can be fixed or random. If it is uniform on a full turn it remains uniform after adding an independent angle. This leaves the distribution at one step fixed while changing the dependence across steps.
