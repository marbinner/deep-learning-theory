---
type: definition
kind: property
summary: "A critical point of the loss is pure when its function is critical for the loss on the function space, and spurious when it is critical only in parameter space."
source: "[[trager2020pure]]"
locator: "Definition 1"
review: draft
---

Let $\psi\colon\mathbb{R}^p \to \mathcal{M} \subset \mathcal{A}$ be the parametrization of a [[Neuromanifold (definition)|neuromanifold]], let $\mathcal{G}$ be a smooth loss functional on the ambient space $\mathcal{A}$, and let $\mathcal{L}(\theta) = \mathcal{G}(\psi(\theta))$ be the training objective. A critical point $\theta^\star$ of $\mathcal{L}$ (a point with $\nabla_\theta \mathcal{L}(\theta^\star) = 0$, see [[Critical point]]) is **pure** if $\psi(\theta^\star)$ is a critical point of $\mathcal{G}$ restricted to the smooth locus of $\mathcal{M}$; it is **spurious** if it is critical for $\mathcal{L}$ but $\psi(\theta^\star)$ is not critical for $\mathcal{G}|_{\mathcal{M}}$.

```quote
#### Definition 1 .

A critical point $\theta^{*}\in Crit(L)$ is a pure critical point
if $\mu(\theta^{*})$ is a critical point for the restriction $\ell|_{\mathcal{M}_{\Phi}}$ (note that this implicitly requires $\mu(\theta^{*})$ to be a smooth point of $\mathcal{M}_{\Phi}$). If $\theta^{*}\in Crit(L)$ but $\mu(\theta^{*})\not\in Crit(\ell|_{\mathcal{M}_{\Phi}})$, we say that $\theta^{*}$ is a spurious critical point.
```

> [!notation]
> - $\mathcal{M}$ — the neuromanifold, the image of the parametrization.
> - $\mathcal{A}$ — the ambient function space containing the neuromanifold.
> - $\psi$ — the parametrization map from parameters to functions.
> - $\mathcal{G}$ — the loss as a functional on the ambient function space.

## Remarks

- The source writes the parametrization as `\mu`, the ambient functional as `\ell`, and the parameter-space objective as `L=\ell\circ\mu`; this page uses $\psi$, $\mathcal{G}$ and $\mathcal{L}$ to match the wiki's notation for the model, the loss and the training objective.
- The source notes that the definition implicitly requires $\psi(\theta^\star)$ to be a smooth point of $\mathcal{M}$; if $\psi(\theta^\star)$ is singular, the "critical of the restriction" condition is not the same as a gradient condition on the smooth locus, which is why the definition is stated for smooth points.
- Pure critical points are intrinsic to the function space and are shared by all parameters in a fiber; spurious critical points arise because the parametrization's differential is not locally surjective at the parameter, as the source discusses after Definition 1.
