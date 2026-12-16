---
type: assumption
summary: The guided velocity is the conditional velocity plus a guidance weight times the difference between conditional and unconditional velocities, using exact scores.
axis: algorithm
source: "[[pfrommer2026understanding]]"
locator: "Definition 2.4"
review: draft
---

Given conditional velocity $v_\tau(\cdot\mid c)$ and unconditional velocity $v_\tau(\cdot)$ at diffusion time $\tau$, classifier-free guidance with strength $\gamma$ uses
$$v_{\gamma,\tau}(u\mid c) = \gamma v_\tau(u\mid c) + (1-\gamma) v_\tau(u).$$
The velocities are the exact conditional and unconditional velocities of the noised distributions; a guidance strength $\gamma>1$ extrapolates beyond the conditional flow.

```quote
Given conditional flow $v_{t}(\cdot|c)$ and unconditional flow $v_{t}(\cdot)$, define, for
guidance strength $\gamma\in\mathbb{R}$ the guided flow,

$$v_{\gamma,t}(x|c)=\gamma v_{t}(x|c)+(1-\gamma)v_{t}(x).$$

(2.9)

The choice $\gamma=1$ recovers the original conditional flow, while $\gamma>1$
extrapolates beyond it.
```

> [!notation]
> - $v$ — the velocity field of the noised distribution: conditional $v_\tau(\cdot\mid c)$, unconditional $v_\tau(\cdot)$, or guided $v_{\gamma,\tau}(\cdot\mid c)$.
> - $u$ — a state in the data space at diffusion time $\tau$.
> - $\tau$ — the diffusion time. The source writes `$t$`.
> - $c$ — a conditioning value.
> - $\gamma$ — the classifier-free guidance strength.
