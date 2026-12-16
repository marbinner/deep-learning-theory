---
type: assumption
summary: The initial distribution of a particle has a finite moment of some order strictly greater than two.
axis: initialization
source: "[[hu2021mean]]"
locator: "Section 2, Theorem 2.11"
review: draft
---

The initial law $\rho_0$ of the mean-field Langevin dynamics belongs to the union over $r>2$ of the probability measures on $\mathbb{R}^D$ with finite moment of order $r$. In particular it has a finite second moment and a slightly better integrability than second order.

> [!notation]
> - $\rho$ — the initial distribution of a particle, with subscript zero.
> - $D$ — the dimension of the parameter space of one particle.
> - $r$ — the order of the finite moment, some number strictly greater than two.

```quote
Let Assumption 2.1, 2.2 and 2.7
hold true and $m_{0}\in\cup_{p>2}{\cal P}_{p}(\mathbb{R}^{d})$. Denote by $(m_{t})_{t\in\mathbb{R}^{+}}$ the flow of marginal laws of the solution to (2.5).
```

## Remarks

- The source writes the initial law as `m_0`, its moment order as `p`, and the parameter dimension as `d`; here they are $\rho_0$, $r$ and $D$. The quote is the opening of Theorem 2.11, which also names Assumptions 2.1, 2.2 and 2.7; only the moment condition on the initial law is stated here.
- The moment above order two is used in the source's proof of $W_2$ convergence to control the tails of the flow; the conditions on the objective and the reference potential are separate notes.
