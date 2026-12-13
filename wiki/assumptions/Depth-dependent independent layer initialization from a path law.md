---
type: assumption
summary: The layer parameters are initialized independently from laws that may vary with depth, the marginals of one path law on parameter paths with finite second moments that are Lipschitz in depth.
axis: initialization
source: "[[feng2026law]]"
locator: "Assumptions 2.2 (iii) and 2.3"
review: draft
---

For each depth $L$, the initial parameters of the layers of an [[Inverse-depth scaling of residual blocks|inverse-depth residual network]] are independent and satisfy

$$\theta_{\ell,L}(0) \sim \mu^0_{s_\ell}, \qquad \ell = 0, \dots, L-1,$$

where $s_\ell = \ell/L$ is the normalized depth of layer $\ell$ and $\mu^0_s$ is the marginal at depth $s$ of an initial path law $\mu^0$, a probability law on continuous parameter paths $\gamma : [0,1] \to \mathbb{R}^{d_\theta}$, with $\mu^0_s$ the pushforward of $\mu^0$ by the evaluation at $s$. The path law has finite second moments at depth zero and is Lipschitz in depth: for some $C_0 < \infty$,

$$\int \lVert\gamma_s - \gamma_r\rVert^2 \, \mu^0(\mathrm{d}\gamma) \le C_0 |s - r|^2, \qquad s, r \in [0,1].$$

The coupling between the marginals that the path law records is not used to initialize the finite network: the layer parameters are sampled independently from the marginals, not by evaluating one random path.

```quote
For each $L$, the initial parameters are independent and satisfy [...] The path law specifies a coupling among these marginals, but this coupling is not used to initialize the finite network: the finite layer parameters are sampled independently from the corresponding marginals. In particular, their joint law is not obtained by evaluating a single random path drawn from $\mu^{0}$.
```

> [!notation]
> - $\mu^0$ — the initial path law: a probability law on continuous paths of parameter vectors indexed by the normalized depth, a number in $[0,1]$; $\mu^0_s$ its marginal at normalized depth $s$.
> - $\gamma$ — a generic parameter path: a continuous map from the normalized depth to the parameter space $\mathbb{R}^{d_\theta}$.
> - $s$, $r$ — two normalized depths in $[0,1]$: $s$ the depth of a layer (layer $\ell$ has depth $\ell/L$), and $s, r$ the two arguments of the depth-Lipschitz bound.
> - $C_0$ — the constant of the depth-Lipschitz bound on the initial path law.

## Remarks

- The condition is on the initialization only: training couples the layer parameters through the forward and adjoint states, and the source's fluctuation analysis is about how the independent initialization noise propagates through that coupling (Section 4 of the source).
- The depth-Lipschitz condition (11) of the source is what makes the continuum path law stay regular in depth under the training dynamics (Proposition 2.5 of the source).
- The initialization laws may differ from layer to layer: nothing requires them to be identically distributed or to converge as $L$ grows. The source pairs the condition with the rescaled gradient flow ([[Rescaled gradient flow on the least-squares loss]]) so that networks of different depths share one training time scale (Section 2.1 of the source).