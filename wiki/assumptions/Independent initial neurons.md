---
type: assumption
summary: The parameters of the hidden units of a two-layer network, each unit's incoming weights, bias and outgoing weight together, start as independent draws from one distribution.
axis: initialization
source: "[[mei2018mean]]"
locator: "Theorem 3"
review: draft
---

The network has one hidden layer, and each hidden unit carries its own parameters: its incoming weights, its bias if it has one, and its outgoing weight. At the start, the parameters of the units are independent draws from one distribution that does not depend on the width. The scale of the output, such as a division by the width in the [[Mean-field scaling|mean-field scaling]], is part of the parametrization and not of this distribution.

```quote
Assume that conditions A1, A2, A3 hold. For $\rho_{0}\in\mathscrsfs{P}({\mathbb{R}}^{D})$, consider SGD with initialization $({\bm{\theta}}^{0}_{i})_{i\leq N}\sim_{iid}\rho_{0}$ and step size $s_{k}={\varepsilon}\xi(k{\varepsilon})$. For $t\geq 0$, let $\rho_{t}$ be the solution of PDE (7).
```

## Remarks

- The source writes the parameters of unit `i` as `θ_i`, the number of units as `N` and the distribution as `ρ_0`. Its Theorem 3 rests on this condition: the units of a wide network then stay close, during training, to independent samples of one distribution that evolves in time.
- Independent standard Gaussian weights for every unit, with the biases at zero, meet the condition. [[Independent initial neurons with bounded support]] is a stronger condition, which also asks that the distribution put all its mass on a bounded set.
