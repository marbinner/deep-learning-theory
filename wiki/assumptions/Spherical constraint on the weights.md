---
type: assumption
summary: The weights of the network satisfy a spherical constraint, so that their mean square is a fixed positive constant.
axis: objective
source: "[[choromanska2015loss]]"
locator: "Section 3.3, \"Spherical constraint\", Eq. (9)"
review: draft
---

For some positive constant $\mathcal{K}$ the weights satisfy

$$\frac{1}{\Lambda}\sum_{i=1}^{\Lambda}w_i^{2}=\mathcal{K},$$

where $\Lambda$ is the number of distinct weights that the reduced network keeps. The parameter vector is therefore confined to a sphere and not to all of $\mathbb{R}^{\Lambda}$: the loss is a function on a sphere of fixed radius, and the region it is minimized over is compact.

```quote
We finally assume that for some positive constant $\mathcal{C}$ weights satisfy the spherical condition

$$\frac{1}{\Lambda}\sum_{i=1}^{\Lambda}w_{i}^{2}=\mathcal{C}.$$
```

> [!notation]
> - $\mathcal{K}$ — the mean square of the weights, a fixed positive constant.
> - $\Lambda$ — the dimension of the sphere on which the random function is defined.

## Remarks

- The source writes the constant `C`; this wiki writes $\mathcal{K}$ for it, a letter that no other note of this subject uses.
- The constraint is what makes the loss a function on the sphere of [[Spherical spin-glass Hamiltonian]], and so what makes the model a *spherical* spin glass: without it the same polynomial would be defined on the whole of the space, where the count of its critical points is not the one the model is about.
- The assumption fixes no penalty that is added to the loss: it restricts where the parameters may lie, and the loss is minimized over that set.
