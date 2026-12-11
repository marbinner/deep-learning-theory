---
type: assumption
summary: The auxiliary variable takes enough distinct values that the parameters of the latent prior change in every direction, so that the matrix of their differenced values is invertible.
axis: data
source: "[[khemakhem2020variational]]"
locator: "Section 4.1, Theorem 1, condition (iv)"
review: draft
---

There are $rk + 1$ distinct values $u_0, \dots, u_{rk}$ of the auxiliary variable such that the $rk \times rk$ matrix whose columns are $\nu(u_i) - \nu(u_0)$ for $i = 1, \dots, rk$ is invertible, where $r$ is the dimension of the latent space, $k$ is the number of sufficient statistics of each latent component, and $\nu(u)$ is the vector of parameters of the [[Conditionally factorial latent-variable model|latent prior]] at $u$.

In words: the auxiliary variable must move the prior in enough independent directions. One value of it gives $rk$ numbers, and the condition asks for $rk$ other values whose differences from the first are linearly independent.

```quote
There exist $nk+1$ distinct points $\mathbf{u}^{0},\dots,\mathbf{u}^{nk}$ such that the matrix $$L=\left(\bm{\lambda}(\mathbf{u}_{1})-\bm{\lambda}(\mathbf{u}_{0}),\dots,\bm{\lambda}(\mathbf{u}_{nk})-\bm{\lambda}(\mathbf{u}_{0})\right)$$ (14) of size $nk\times nk$ is invertible.
```

## Remarks

The source calls this the assumption on the auxiliary variable and discusses its feasibility in Appendix B.2.3. It is a condition on the `data` because it constrains the distribution of the observed auxiliary variable, which is part of the data of the model.

This is the condition that replaces the assumptions on temporal structure of earlier nonlinear ICA: any observed variable that changes the distributions of the latent components enough will do.
