---
type: assumption
summary: The forward process is the Ornstein-Uhlenbeck process with diffusion coefficient $\sqrt{2}$, started at the class-conditional data distribution.
axis: [data, architecture]
source: "[[wu2024theoretical]]"
locator: "Eq. (2.1)"
review: draft
---

The forward process is the Ornstein–Uhlenbeck process
$$\mathrm{d}u_\tau = -u_\tau\,\mathrm{d}\tau + \sqrt{2}\,\mathrm{d}Z_\tau, \qquad u_0\sim q(\cdot\mid y),$$
driven by a standard Brownian motion $Z_\tau$ in $\mathbb{R}^d$.

```quote
Throughout this paper, we set the forward process to be an Ornstein–Uhlenbeck (OU) process:

$\displaystyle\mathrm{d}z_{t}^{\rightarrow}=-z_{t}^{\rightarrow}\mathrm{d}t+\sqrt{2}\mathrm{d}B_{t},\qquad z_{0}^{\rightarrow}\sim p_{\ast}(\cdot\mid y),$

(2.1)

where $(B_{t})_{0\leq t\leq T}$ is a $d$-dimensional standard Brownian motion.
For $0\leq t\leq T$, we denote by $p_{t}$ the distribution of $z_{t}^{\rightarrow}$.
```

> [!notation]
> - $u$ — the forward noised state at diffusion time $\tau$. The source writes `$z_t^{\rightarrow}$`.
> - $\tau$ — the diffusion time of the forward process. The source writes `$t$`.
> - $Z$ — a standard Brownian motion in $\mathbb{R}^d$. The source writes `$B_t$`.
> - $q$ — a density on the data space: the conditional, unconditional, or noised distribution that the formula names; $q(\cdot\mid y)$ is the conditional data distribution for class $y$.
