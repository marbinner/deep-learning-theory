---
type: assumption
summary: The forward Gaussian process has linear mean decay and variance t squared, with alpha(t) = 1/(1-t) and beta(t) = t/(1-t).
axis: [data, architecture]
source: "[[jin2025stagewise]]"
locator: "Assumption 3.1, A3"
review: draft
---

The forward SDE is specified by
$$\alpha(\tau)=\frac{1}{1-\tau}, \qquad \beta(\tau)=\frac{\tau}{1-\tau}, \qquad \tau\in[0,1),$$
so that the transition from data $u_0$ to the noised state at diffusion time $\tau$ is $\mathcal{N}((1-\tau)u_0, \tau^2 I_d)$.

```quote
(A3) Noise Schedule. In the forward SDE equation 1, we set

$$\alpha(t)=\frac{1}{1-t},\quad
\beta(t)=\frac{t}{1-t},\quad t\in[0,1),$$

giving

$$p({\bm{x}}_{t}\mid{\bm{x}}_{0})=\mathcal{N}\!\big((1-t){\bm{x}}_{0},\,t^{2}{\mathbf{I}}_{d}\big).$$

This choice corresponds to a flow-matching model with linear mean decay.
We emphasize that this assumption is made for technical convenience, as different diffusion formulations can be transformed into one another through appropriate reparameterizations (Karras et al., 2022).
```

> [!notation]
> - $\tau$ — the diffusion time of the forward process, running from $0$ toward $1$. The source writes `$t$`.
> - $u$ — a data point or its noised version at diffusion time $\tau$: $u_0$ before noising and $u_\tau$ after.
> - $\alpha(\tau)$ — the mean-decay coefficient of the forward process; the source writes `$\alpha(t)$`.
> - $\beta(\tau)$ — the diffusion-coefficient function of the forward process; the source writes `$\beta(t)$`.
