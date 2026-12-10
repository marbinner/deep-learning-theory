---
type: assumption
summary: Every hidden unit's pre-activation has the same sign on every training input throughout training, so the set of active units does not change.
axis: trajectory
source: "[[shan2021theory]]"
locator: "Section 6"
review: draft
---

For every hidden unit $j$ and every training input $x_i$, the sign of the pre-activation $w_j^\top x_i$ is the same at every time $t > 0$ as it was at initialization. The source assumes that the network is wide enough for this to hold.

```quote
First, we assume that the network is sufficiently wide that the sign of preactivations do not change: $\text{sign}\left(\bm{w_{i}}\cdot\bm{x^{\mu}}\right)$ is static throughout GD dynamics.
```

## Remarks

- This is a condition on the trajectory, not on the setup: the sign pattern is not fixed by the initialization, and the source says it is justified with simulations.
- The condition makes the activation pattern a constant of the dynamics, so the hidden features $\varphi(w_j^\top x_i)$ change only through the magnitude of the pre-activation.
- The source writes `\bm{w_i}\cdot\bm{x^\mu}` for the pre-activation; this note writes $w_j^\top x_i$ in the wiki's notation.
