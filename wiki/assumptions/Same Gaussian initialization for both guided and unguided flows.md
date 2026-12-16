---
type: assumption
summary: The guided and unguided probability-flow trajectories start from the same standard Gaussian initial point.
axis: initialization
source: "[[jin2025stagewise]]"
locator: "Theorem 3.2"
review: draft
---

Both the conditional probability-flow trajectory and the guided trajectory start from the same initial point $u_1 \sim \mathcal{N}(0, I_d)$.

```quote
Let $\bar{\bm{\mu}}=\sum_{k=1}^{K}\pi_{k}{\bm{\mu}}_{k}$ denote the class-weighted mean of the Gaussian mixture prior, and assume the same initialization ${\bm{x}}_{1}\sim\mathcal{N}(\mathbf{0},{\mathbf{I}})$ for both trajectories.
```

> [!notation]
> - $u$ — a state in the data space at diffusion time $\tau$: $u_1$ is the shared initial Gaussian point at the terminal diffusion time $1$.
> - $\tau$ — the diffusion time of the forward process, running from $0$ to $1$.
