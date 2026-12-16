---
type: assumption
summary: "The network class can approximate any continuous function on the domain of the boundary value problem arbitrarily well: the infimum over the parameters of the distance to any continuous target is zero."
axis: architecture
source: "[[liu2024preconditioning]]"
locator: "Assumption A.5"
review: draft
---

For any continuous function $v$ on the domain of the boundary value problem, the parameters $\theta$ of the network can approximate it arbitrarily well in the norm of the problem:

$$\inf_{\theta \in \mathcal{Q}} \lVert u_\theta - v \rVert = 0 .$$

```quote
Assumption A.5. For any continuous function $v$ defined on $\Omega$ (i.e., $v\in C(\Omega)$), it holds that $\inf_{\bm{\theta}\in\Theta}\|u_{\bm{\theta}}-v\|=0$. Remark A.6. We assume that the neural network has sufficient approximation capability and ignore the corresponding error.
```

> [!notation]
> - $u_\theta$ — the network's output at the parameters $\theta$, the approximation of the solution $u$.
> - $\mathcal{Q}$ — the set of the parameters of the network; the source writes it `\Theta`, which this wiki reserves for the limiting neural tangent kernel.
> - $v$ — the continuous target function on the domain that the network approximates.
> - $C(\Omega)$ — the continuous functions on the domain of the problem; the source writes the domain `\Omega`, which this wiki reserves for an order of growth.

## Remarks

- The source states this as Assumption A.5 of its Appendix A and says it assumes the network has sufficient approximation capability and ignores the corresponding error (its Remark A.6); the condition number of the problem is defined under it, and its Theorems 3.3 and 3.9 assume it with the well-posedness of the problem (its Assumptions A.1 and A.2).
- It is a condition on the function class and says nothing about training: a network that can approximate the solution may still be trained to a point far from it, which is what the source's condition-number analysis measures separately.
- The condition is the universal approximation property in the norm of the problem; the wiki holds the general form of it on [[A model class with the universal approximation property]].