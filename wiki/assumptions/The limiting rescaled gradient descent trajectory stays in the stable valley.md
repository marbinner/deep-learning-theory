---
type: assumption
summary: As the perturbation vanishes, the rescaled iterates of gradient descent converge to a trajectory that lies in the stable valley.
axis: trajectory
source: "[[berthier2026multiple]]"
locator: "Result 3.2"
assumes: ["[[Sharp valley loss with a vanishing perturbation]]"]
review: draft
---

Let the loss $f$ satisfy [[Sharp valley loss with a vanishing perturbation]], let $\theta_k$ be the iterate after $k$ steps of [[Gradient descent (definition)|gradient descent]] with learning rate $\eta$ on $f$, and use the slow time $t=\varepsilon k$. The condition assumes that as $\varepsilon\to 0$, the rescaled iterates $\theta_{\lfloor t/\varepsilon\rfloor}$ converge to some trajectory $\tilde\theta_t=(\tilde\xi_t,\tilde\zeta_t)$, and that this limiting trajectory stays in the stable valley $\mathcal{M}_{\mathrm{S}}$: its component across the valley vanishes, $\tilde\xi_t=0$, and $\eta Q(0,\tilde\zeta_t)\preceq 2I$.

```quote
Further, assume that as $\varepsilon\to 0$, the rescaled iterates $z(t_{3})=(x(t_{3}),y(t_{3}))$ converge to some function $z_{0}(t_{3})=(x_{0}(t_{3}),y_{0}(t_{3}))$. Moreover, assume that $z_{0}$ remains in the stable valley $V_{\mathrm{S}}$, i.e., $x_{0}=0$ and $\eta S(0,y_{0})\preccurlyeq 2\Id_{X}$.
```

## Remarks

- The source states the convergence of the rescaled iterates and their staying in the stable valley as assumptions of Result 3.2, because its method does not derive either one; the convergence assumption is stated in Results 3.1 and 3.2, and the stable-valley assumption recurs in Results 3.1, 3.2, 5.1 and 6.1.
- The source writes the parameter as `z=(x,y)` and the slow time as `t_3`; the wiki writes $\theta=(\xi,\zeta)$ and $t$.
