---
type: assumption
summary: A two-layer linear network starts with its first factor zero and its second factor the square root of twice a vanishing scale times a uniformly random Stiefel matrix.
axis: initialization
source: "[[martin2026silent]]"
locator: "Section 2.3, 1.4 Initialization"
models: ["[[Deep linear network]]"]
review: draft
---

Consider a two-layer linear network of the form $f(x;\theta) = U V^\top x$, with $U \in \mathbb{R}^{c \times m}$ and $V \in \mathbb{R}^{d \times m}$. At initialization,

$$U_0 = 0, \qquad V_0 = \sqrt{2\rho} \, Q ,$$

where $\rho > 0$ and $Q \in \mathbb{R}^{d \times m}$ is drawn uniformly from the Stiefel manifold $\operatorname{St}(d,m)$ of matrices with orthonormal columns. The condition is used in the limit $\rho \to 0$. The imbalance $V^\top V - U^\top U$ then equals $2\rho I_m$ and stays so under gradient flow.

```quote
1.4. Initialization.
The dynamics (2) is initialized with $\mathbf{U}_{0}=\mathbf{0}$ and $\mathbf{V}_{0}=\sqrt{2\rho}\mathbf{R}$, for some $\rho>0$ and $\mathbf{R}\in\mathbb{R}^{d\times m}$ uniformly drawn on the Stiefel manifold $\mathrm{St}(d,m)$.
```

> [!notation]
> - $U$ — the first weight matrix of the two-layer linear network, in $\mathbb{R}^{c \times m}$.
> - $V$ — the second weight matrix of the two-layer linear network, in $\mathbb{R}^{d \times m}$.
> - $c$ — the output dimension, the number of entries of a label $y$.
> - $\rho$ — the initialization scale parameter: the initial second-layer factor is $\sqrt{2\rho}$ times $Q$.
> - $Q$ — the matrix drawn uniformly from the Stiefel manifold that enters the initialization; the source writes it `\mathbf{R}`.
> - $\operatorname{St}(d,m)$ — the Stiefel manifold of $d \times m$ matrices with orthonormal columns.

## Remarks

- The source writes the network as `x -> UV^T x` and the initialization with `d` rows for `\mathbf{R}`, where this note keeps $c$ for the output dimension and $d$ for the input dimension.
- The source states that this initialization is similar to the balanced initialization of earlier work, with $m \ge d$ replaced by $m < d$ in its analysis, and that it implies the imbalance matrix is $2\rho I_m$ at all times (Section 2.3).
- The condition sets both the direction distribution and the scale of the initialization; the statement about the limit $\rho \to 0$ is part of the results that assume it, not of this condition alone.
