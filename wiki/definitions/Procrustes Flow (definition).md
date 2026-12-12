---
type: definition
kind: procedure
summary: A projected-gradient initialization followed by gradient descent on the factor of a positive semidefinite matrix, for matrix sensing with a rank constraint.
axis: [algorithm, initialization, objective]
source: "[[tu2016lowrank]]"
locator: "Section 2 and Algorithm 1"
models: ["[[Matrix sensing]]"]
review: draft
---

**Procrustes Flow** is a two-phase method for the positive semidefinite case of [[Matrix sensing (definition)|matrix sensing]], in which the target $Z^\star = U^\star U^{\star\top}$ is recovered through a factor $U$ of rank at most $r$.

The **initialization** starts from the zero matrix and runs $T_0$ projected-gradient steps

$$\tilde Z_{\tau+1} = \mathcal{P}_r\left( \tilde Z_\tau - \nu_{\tau+1} \sum_{i=1}^{k} \left( \langle A_i, \tilde Z_\tau \rangle - v_i \right) A_i \right),$$

where $\mathcal{P}_r$ projects a symmetric matrix onto the positive semidefinite matrices of rank at most $r$. The factor $U_0$ is then read off from $\tilde Z_{T_0} = U_0 U_0^\top$.

The **refinement** is gradient descent on the factorized squared error

$$f(U) = \frac{1}{4} \left\lVert \mathcal{A}(U U^\top) - v \right\rVert^2 , \qquad U_{\tau+1} = U_\tau - \frac{\mu_{\tau+1}}{\lVert U_0 \rVert^2} \nabla f(U_\tau) ,$$

with a step size $\mu_\tau$ that the analysis chooses.

```quote
In this paper we study a local search heuristic for solving matrix bilinear equations of the form (1.2) which consists of two components: (1) a careful initialization obtained by a projected gradient scheme on $n_{1}\times n_{2}$ matrices, and (2) a series of successive refinements of this initial solution via a gradient descent scheme. This algorithm is a natural extension of the Wirtinger Flow algorithm developed in [CLS15] for solving vector quadratic equations. Following [CLS15], we shall refer to the combination of these two steps as the Procrustes Flow (PF) algorithm.
```

> [!notation]
> - $\tilde Z_\tau$ — the matrix of the initialization phase after $\tau$ projected-gradient steps.
> - $\mathcal{P}_r$ — the projection onto the positive semidefinite matrices of rank at most $r$.
> - $T_0$ — the number of projected-gradient steps of the initialization.
> - $\nu_\tau$ — the step size of the $\tau$-th projected-gradient step.
> - $\mu_\tau$ — the step size of the $\tau$-th gradient-descent step.
> - $\tau$ — the index of a step, in the initialization or in the refinement.
> - $Q$ — an orthogonal $r \times r$ matrix, the rotation up to which the distance from $U$ to $U^\star$ is taken.
> - $\operatorname{dist}(U, U^\star)$ — the distance from the factor $U$ to the target factor, taken up to rotation.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The distance between a factor and the target is measured up to rotation: $\operatorname{dist}(U, U^\star) = \min_{Q^\top Q = I} \lVert U - U^\star Q \rVert_{\mathrm{F}}$, the solution of the orthogonal Procrustes problem, which gives the method its name ([[tu2016lowrank]], Eq. (3.1)).
- The source gives a second variant for rectangular matrices, with two factors $U$ and $V$ and a regularizer $\lVert U^\top U - V^\top V \rVert_{\mathrm{F}}^2 / 16$ that balances them (Algorithm 2, Section 2.3).
- The projected-gradient phase needs the leading $r$ singular vectors of a matrix, and the source notes that this is the expensive part of the method; the gradient-descent phase needs none ([[tu2016lowrank]], Section 3.2).
