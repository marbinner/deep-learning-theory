---
type: assumption
summary: "The outlier eigenvectors of the Hessian at a minimum stay fixed within its basin, and the SGD dynamics stays in the subspace they span."
axis: algorithm
source: "[[mori2022power]]"
locator: "Section 4, Assumption 4.6"
review: draft
---

The outlier eigenvectors of the Hessian at a local minimum do not change within the basin of attraction of that minimum, and the dynamics of [[Stochastic gradient descent (definition)|stochastic gradient descent]] is restricted to the subspace spanned by those outlier eigenvectors.

```quote
#### Assumption 4.6 (low-dimensional subspace of SGD) .

Outlier eigenvectors of the Hessian $v_{1},v_{2},\dots,v_{n}\in\mathbb{R}^{P}$ do not change within $\mathcal{A}_{\theta^{*}}$, and the SGD dynamics is restricted to the $n$-dimensional subspace spanned by those outlier eigenvectors ($n$ is called the effective dimension of the local minimum).
```

## Remarks

- The source justifies the restriction by the property that SGD noise is frozen along flat Hessian directions; it cites empirical observations that the iterates stay in the top-Hessian subspace (Section 4).
- The condition is on the trajectory or algorithm, while [[The Hessian at the minimum has a few outlier eigenvalues]] is the corresponding property of the objective.
