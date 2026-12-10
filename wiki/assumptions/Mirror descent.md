---
type: assumption
summary: Training minimizes the empirical loss by mirror descent with respect to a strongly convex potential, a generalization of gradient descent to non-Euclidean geometries.
axis: algorithm
source: "[[gunasekar2018characterizing]]"
locator: "Section 2.2"
review: draft
---

Training runs **mirror descent** with respect to a strongly convex and differentiable potential $\psi$: with the Bregman divergence

$$D_\psi(w, w') = \psi(w) - \psi(w') - \langle \nabla \psi(w'), w - w' \rangle ,$$

the iterates satisfy

$$\nabla \psi(w_{t+1}) = \nabla \psi(w_t) - \eta_t \, \nabla \mathcal{L}(w_t) ,$$

equivalently $w_{t+1} = \arg\min_{w} \; \eta_t \langle w, \nabla \mathcal{L}(w_t) \rangle + D_\psi(w, w_t)$ over a constraint set, or over all of $\mathbb{R}^d$ when there is none. The potential $\psi(w) = \tfrac{1}{2}\lVert w \rVert^2$ gives [[Gradient descent (definition)|gradient descent]]; the entropy potential gives exponentiated gradient descent.

```quote
mirror descent updates are defined for any strongly convex and differentiable potential $\psi$ as

$${w_{(t+1)}}=\argmin_{w\in\mathcal{W}}\eta_{t}\left\langle w,\nabla\mathcal{L}({w_{(t)}})\right\rangle+D_{\psi}(w,{w_{(t)}}),$$

where $D_{\psi}(w,w^{\prime})\!=\!\psi(w)-\psi(w^{\prime})-\left\langle\nabla\psi(w^{\prime}),w-w^{\prime}\right\rangle$ is the Bregman divergence (Bregman, 1967) w.r.t. $\psi$, and $\mathcal{W}$ is some constraint set for parameters $w$.
```

> [!notation]
> - $\psi$ — the strongly convex potential of the mirror descent geometry.
> - $D_\psi$ — the Bregman divergence with respect to $\psi$.
> - $\operatorname{span}$ — the set of all linear combinations of the vectors it is applied to.

## Remarks

- The dual iterates $\nabla \psi(w_t)$ stay in the affine manifold $\nabla \psi(w_0) + \operatorname{span}\{x_1, \dots, x_n\}$, the span of the training inputs, which is what makes the limit point characterizable.
- Momentum added to the primal variables instead of the dual ones can leave that manifold, and the limit then depends on the momentum parameters (Example 3 of [[gunasekar2018characterizing]]).