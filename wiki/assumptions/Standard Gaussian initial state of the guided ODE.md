---
type: assumption
summary: The guided probability-flow ODE starts from an initial state drawn from the standard normal distribution on the line.
axis: initialization
source: "[[chidambaram2024what]]"
locator: "Section 4.1, Eqs. (36)--(37)"
review: draft
---

The guided probability-flow ODE in the scaled time variable starts from a standard normal initial state: $u(0)\sim\mathcal{N}(0,1)$.

```quote
Now sending $T\rightarrow\infty$, the interval $[s_{0},1]$ converges to $[0,1]$, and we define the corresponding ODE in variable $\tilde{x}(s)$:

$\displaystyle\tilde{x}(0)=x,$ (36)

$\displaystyle\tilde{x}^{\prime}(s)=(w+1)-w\tanh(s\tilde{x}(s)),$ (37)

where $x\sim\mathcal{N}(0,1)$. Below, we study the behavior of the ODE in (37) for different initial conditions $\tilde{x}(0)=x$.
```

> [!notation]
> - $u$ — the one-dimensional state of the guided probability-flow ODE; $u(0)$ is its initial state. The source writes `$x$` for the initial value and `$\tilde{x}$` for the state.
