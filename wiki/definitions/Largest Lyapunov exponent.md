---
type: definition
kind: quantity
summary: The exponential rate at which an infinitesimal perturbation of the state of a dynamical system grows, which is positive in a chaotic state.
source: "[[kadmon2015transition]]"
locator: "Section IV, Eq. (27)"
review: draft
---

The **largest Lyapunov exponent** $\Lambda$ of a dynamical system is the exponential rate at which an infinitesimal perturbation of its state grows,

$$
\Lambda = \lim_{t \to \infty} \frac{1}{t}\log\frac{\lVert \delta u(t)\rVert}{\lVert \delta u(0)\rVert},
$$

where $u(t)$ is the state of the system at time $t$ and $\delta u(t)$ is a small perturbation of it. A negative exponent means that the perturbation decays and the trajectory is stable; a positive exponent means that nearby trajectories separate exponentially.

> [!notation]
> - $\Lambda$ — the largest Lyapunov exponent.
> - $u(t)$ — the state of the dynamical system at time $t$; for a network, the vector of local fields.
> - $\delta u(t)$ — an infinitesimal perturbation of the state at time $t$.

```quote
In the chaotic state, we expect the squared susceptibility to show an exponential divergence with time with a rate constant given by the largest Lyapunov exponent (LE). LE is defined as

$$\lambda_{L}=\lim_{\tau\to\infty}\frac{1}{2\tau}\ln\sum_{kl}\left(G_{kl}(\tau)\right),$$

(27)

where

$$G_{kl}(\tau)=\lim_{t\to\infty}\frac{1}{N}\sum_{i,j}^{N}\left(\frac{\partial h_{k}^{i}(t+\tau)}{\partial h_{l}^{0j}(t)}\right)^{2}.$$
```

## Remarks

- The source defines the exponent through the growth of the squared susceptibility, which is the square of the growth of a perturbation; its factor of one over twice the time lag and this page's factor of one over the time are the same rate.
- The source writes the exponent as `\lambda_L`; this page writes $\Lambda$, because $\lambda$ is the strength of a penalty throughout the wiki.
- The source uses `\tau` for the time lag of the autocorrelation and `t` for the time of the trajectory; this page states the standard form of the exponent.
