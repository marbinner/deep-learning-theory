---
type: assumption
summary: A group acts smoothly on the parameter manifold and leaves the function the network computes unchanged.
axis: architecture
source: "[[miyagawa2026symmetry]]"
locator: "Section 3"
review: draft
---

The parameters lie on a smooth manifold $\mathcal{P}$ (the source writes `\Theta`), and a Lie group or finite group $G$ acts smoothly on $\mathcal{P}$. The action is **function-preserving**: for every parameter vector $\theta \in \mathcal{P}$, every group element $g \in G$ and every input $x$,

$$f_{g \cdot \theta}(x) = f_\theta(x),$$

where $f_\theta$ is the model with parameters $\theta$. On a regular stratum $\mathcal{P}_{\mathrm{reg}}$ where the action is free and proper, the quotient space $\mathcal{M} = \mathcal{P}_{\mathrm{reg}} / G$ is a manifold, with quotient map $q : \mathcal{P}_{\mathrm{reg}} \to \mathcal{M}$ and equivalence class $[\theta] = q(\theta)$.

> [!notation]
> - $\mathcal{P}$ — the smooth manifold of parameters; the source writes `\Theta`.
> - $G$ — the group acting on the parameter manifold.
> - $g$ — an element of $G$.
> - $\mathcal{P}_{\mathrm{reg}}$ — the regular stratum on which the action is free and proper.
> - $\mathcal{M}$ — the quotient manifold $\mathcal{P}_{\mathrm{reg}} / G$.
> - $q$ — the quotient map from the regular stratum to $\mathcal{M}$; the source writes `\pi`.

```quote
Let $\Theta$ be a smooth parameter manifold, let $\mathcal{X}\subset\mathbb{R}^{d}$ be the input space, and let $f_{\theta}:\mathcal{X}\to\mathbb{R}$ be a scalar-output model. Let $G$ be a Lie group or a finite group acting smoothly on $\Theta$. We assume that the action is function-preserving, namely
$f_{g\cdot\theta}(x)=f_{\theta}(x)$
for every $\theta\in\Theta$, $g\in G$, and $x\in\mathcal{X}$.
Let $\Theta_{\mathrm{reg}}\subset\Theta$ be a regular stratum on which the action is free and proper, and define the quotient manifold
$\mathcal{M}:=\Theta_{\mathrm{reg}}/G.$
```

## Remarks

- Positive rescaling of hidden units and permutation of hidden units are the examples the source names as function-preserving symmetries of neural networks (Section 1 and Section 2.2).
- The action need not be faithful; only that it leaves the function unchanged. The quotient removes the parameter directions along which the function does not change.
