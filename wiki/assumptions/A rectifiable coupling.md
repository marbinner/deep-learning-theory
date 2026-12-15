---
type: assumption
summary: The expected velocity of the linear interpolation of the coupling is locally bounded and the integral equation of its flow has a unique solution.
axis: data
source: "[[liu2022rectified]]"
locator: "Definition 3.2"
review: draft
---

Let $x_0$ and $x_1$ be the endpoints of a coupling and $q_t = t x_1 + (1-t) x_0$ its linear interpolation, a random process on $t \in [0,1]$. Its expected velocity is

$$v_t(w) = \mathbb{E}\big[\dot{q}_t \mid q_t = w\big]$$

where it is defined, and any value outside the support of $q_t$. The coupling is **rectifiable** when $v_t$ is locally bounded and the integral equation

$$z_t = z_0 + \int_0^t v_{t'}(z_{t'})\,\mathrm{d}t', \qquad z_0 = x_0$$

has a solution that is unique. The process $z$ this equation defines is the rectified flow of the coupling, and its endpoints $(z_0, z_1)$ are its rectified coupling.

```quote
We call that ${\boldsymbol{X}}$ is rectifiable if $v^{{\boldsymbol{X}}}$ is locally bounded and
the solution of the integral equation below exists and is unique [...] In this case, ${\boldsymbol{Z}}=\{Z_{t}\colon t\in[0,1]\}$ is called the rectified flow induced from ${\boldsymbol{X}}$.
```

> [!notation]
> - $x_0$, $x_1$ — the source point and the target point of a coupling of the two endpoint distributions, drawn jointly from it.
> - $q_t$ — the linear interpolation of the two endpoints at time $t$: $q_t = t x_1 + (1-t) x_0$. The source writes this process with a bold capital letter.
> - $v_t(w)$ — the expected velocity of the interpolation: the mean of the velocity $\dot q_t$ given that the interpolation is at the point $w$ at time $t$. The source writes it with the same bold letter as a superscript.
> - $z_t$ — the rectified flow: the path that follows the expected velocity of the interpolation from its starting point.

## Remarks

- The condition is on the pair of distributions and the coupling between them, so it is a condition on the data. It says that the regression target is well behaved enough for the flow it defines to exist and to be one. The definition asks the two together — the expected velocity locally bounded, and the solution of the integral equation existing and unique — and does not say which half gives what.
- It is not a smoothness condition that follows from smooth densities. Mena, Kuchibhotla and Wasserman show that even when both endpoint densities are infinitely smooth on a bounded support, the map from the point to the velocity need not be Lipschitz with a constant bounded in $t$, which is what makes the classical theorems on ordinary differential equations hard to apply to such a flow.
- The source states the same condition for the process and for the coupling: a coupling is rectifiable when its linear interpolation process is (Definition 3.4 of [[liu2022rectified]]).