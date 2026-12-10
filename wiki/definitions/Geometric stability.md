---
type: definition
kind: property
axis: architecture
summary: A function is geometrically stable when a deformation of the signal changes its output by at most a constant times the cost of the deformation, and not at all for a deformation in the symmetry group.
source: "[[bronstein2021geometric]]"
locator: "Section 3.3, Eq. (4)"
review: draft
---

Let $G$ be a subgroup of the transformations of the domain that are treated as exact symmetries, and let $\kappa$ be a complexity measure on the transformations, with $\kappa(\tau) = 0$ for every $\tau \in G$. A function $f$ on signals is **geometrically stable** if there is a constant $C$, independent of the signal, such that for every transformation $\tau$ and every signal $x$,
$$\lVert f(x \circ \tau^{-1}) - f(x) \rVert \le C\,\kappa(\tau)\,\lVert x \rVert ,$$
where $x \circ \tau^{-1}$ is the signal moved by the transformation, $(x \circ \tau^{-1})(z) = x(\tau^{-1}z)$ at a point $z$ of the domain.

```quote
A better approach is to quantify how “far” a given $\tau\in\operatorname{Diff}(\Omega)$ is from a given symmetry subgroup ${\mathfrak{G}}\subset\operatorname{Diff}(\Omega)$ (e.g. translations)
with a complexity measure $c(\tau)$, so that $c(\tau)=0$ whenever $\tau\in{\mathfrak{G}}$.
We can now replace our previous definition of exact invariance and equivarance under group actions with a ‘softer’ notion of
deformation stability (or approximate invariance):

$$\|f(\rho(\tau)x)-f(x)\|\leq Cc(\tau)\|x\|,~,~\forall x\in{\mathcal{X}}(\Omega)$$

(4)

where $\rho(\tau)x(u)=x(\tau^{-1}u)$ as before, and where $C$ is some constant independent of the signal $x$.
A function $f\in\mathcal{F}(\mathcal{X}(\Omega))$ satisfying the above equation is said to be geometrically stable.
```

> [!notation]
> - $G$ — the group whose action is respected.
> - $\kappa$ — the deformation cost: a complexity measure on transformations of the domain, zero on $G$; the source writes it `c`.
> - $\tau$ — a transformation of the domain.
> - $\delta$ — the size of an isometry: the largest distance by which it moves a point; the source writes it `\epsilon`.
> - $C$ — the constant of the bound, independent of the signal.
> - $z$ — a point of the index set of a layer, at which a feature map is evaluated.

## Remarks

- The definition generalises invariance: a transformation in $G$ has $\kappa(\tau) = 0$, so the bound says that $f$ does not change at all under it, while a transformation outside $G$ changes the output in proportion to its cost.
- The source gives the Dirichlet energy, the squared norm of the gradient of $\tau$ integrated over the domain, as a cost for deformations of the plane (Section 3.3).
- The source states that small deformations do not form a group, because the composition of two $\delta$-isometries is a $2\delta$-isometry, which is why invariance is asked of a subgroup and stability of the transformations around it (Section 3.3).
- The source writes the domain as `\Omega`, the signal as `x`, and the cost as `c`; the cost is written $\kappa$ here, because `c` is the number of channels in [[A planar correlation is not equivariant to rotations]].
