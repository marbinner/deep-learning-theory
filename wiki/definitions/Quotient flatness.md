---
type: definition
kind: quantity
summary: The trace of the Riemannian Hessian of the empirical square loss on the quotient manifold by a smooth function-preserving group action, at an interpolation solution.
source: "[[miyagawa2026symmetry]]"
locator: "Definition 1"
about: ["[[Flat minima]]"]
review: draft
---

Let $\mathcal{M}$ be the quotient manifold of a smooth parameter manifold by a function-preserving group action, equipped with a Riemannian metric $g^Q$, and let $\bar L$ be the empirical square loss of the quotient model $\bar f$. At an interpolation solution $[\theta_\star] \in \mathcal{M}$, the **quotient flatness** is the trace of the Riemannian Hessian of $\bar L$ with respect to $g^Q$:

$$\mathrm{Flat}^{Q}([\theta_\star]) := \mathrm{Tr}_{g^{Q}}\bigl(\mathrm{Hess}_{\mathcal{M}}\bar{L}([\theta_\star])\bigr).$$

> [!notation]
> - $\mathcal{M}$ — the quotient manifold of parameter classes under the group action.
> - $Q$ — a superscript marking quotient quantities.
> - $g^Q$ — the fixed Riemannian metric on the quotient manifold.
> - $\bar f$ — the quotient model: the model evaluated at any representative of $[\theta]$.
> - $\bar L$ — the empirical square loss on the quotient manifold.
> - $\mathrm{Flat}^{Q}$ — the quotient flatness.
> - $\mathrm{Tr}_{g^Q}$ — the trace with respect to the metric $g^Q$.
> - $\mathrm{Hess}_{\mathcal{M}}$ — the Riemannian Hessian on the quotient manifold.

```quote
#### Definition 1 (Quotient flatness)

Let $[\theta_{\star}]\in\mathcal{M}$ be an interpolation solution. The quotient flatness is defined by
$\mathrm{Flat}^{Q}([\theta_{\star}]):=\mathrm{Tr}_{g^{Q}}\bigl(\mathrm{Hess}_{\mathcal{M}}\bar{L}([\theta_{\star}])\bigr).$
```

## Remarks

- The source assumes the empirical loss is the square loss on the quotient and that the solution interpolates the training data; under these assumptions Proposition 1 identifies quotient flatness with the average squared quotient-gradient norm.
- The quotient removes function-preserving symmetries such as hidden-unit permutation and positive rescaling on the regular stratum where the action is free and proper.
