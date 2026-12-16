---
type: assumption
summary: The guided reverse flow starts at diffusion time one from a centered Gaussian with covariance Gamma, so the guided density has that boundary condition.
axis: initialization
source: "[[pfrommer2026understanding]]"
locator: "Theorem 3.4"
review: draft
---

The guided reverse flow starts at diffusion time $\tau=1$ from $u_1\sim\mathcal{N}(0,\Gamma)$, and the guided density has the boundary condition $q_{\gamma,1}=\mathcal{N}(0,\Gamma)$ at that time.

```quote
Then the unique family of probability densities $p_{\gamma,t}$ satisfying both the transport equation for the guided velocity $v_{\gamma,t}$ in (C.4) and the boundary condition $p_{\gamma,1}=\mathcal{N}(0,\Sigma)$ is,

$\displaystyle p_{\gamma,t}(x|c)$ $\displaystyle=\underbrace{\gamma^{n/2}\exp\!\left(-\frac{\gamma-1}{2\gamma}\|y_{\gamma,t}^{-1}(x)\|_{\Sigma^{-1}}^{2}\right)}_{W_{\gamma,t}(x)}\hat{p}_{\gamma,t}(x|c),$ (3.6)
```

> [!notation]
> - $u$ — a state in the data space at diffusion time $\tau$; $u_1$ is the initial state of the reverse flow. The source writes `$x$`.
> - $q$ — a density on the data space; $q_{\gamma,1}$ is the boundary density at diffusion time $1$. The source writes `$p$`.
> - $\tau$ — the diffusion time, from data at $0$ to noise at $1$. The source writes `$t$`.
> - $\gamma$ — the classifier-free guidance strength.
> - $\Gamma$ — the covariance matrix of the terminal Gaussian noise; the source writes `$\Sigma$`.
