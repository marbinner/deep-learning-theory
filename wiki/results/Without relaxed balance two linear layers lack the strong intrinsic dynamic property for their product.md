---
type: result
summary: "For full-rank factors and a width up to the larger of the input and output dimension, the end-to-end matrix has no equation of its own for all piecewise smooth losses unless the start is relaxed balanced."
rigor: proved
kind: theorem
provenance: published
source: "[[marcotte2026intrinsic]]"
locator: "Theorem 3.9; proof in Appendix I"
assumes: ["[[Deep linear network (definition)]]", "[[Two-layer linear network no wider than the larger of its input and its output]]", "[[Both factors of a two-layer linear network start at full rank]]", "[[Loss of a linear network that is a differentiable function of its end-to-end matrix]]", "[[Gradient flow (definition)]]"]
uses: ["[[Strong intrinsic dynamic property]]"]
excludes: ["[[Strong intrinsic dynamic property]]"]
models: ["[[Deep linear network]]"]
independent-of: [data, target]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Take a [[deep linear network (definition)|linear network]] with $L = 2$ and width [[Two-layer linear network no wider than the larger of its input and its output|$m \le \max(c,d)$]] whose [[Both factors of a two-layer linear network start at full rank|two factors start at full rank]], trained by [[gradient flow (definition)|gradient flow]] on a loss $\mathcal{J}(Z)$ of its [[Loss of a linear network that is a differentiable function of its end-to-end matrix|end-to-end matrix]]. If the difference $W^{(2)\top}W^{(2)} - W^{(1)}W^{(1)\top}$ of the hidden Gram matrices at the start is not a multiple of $I_m$, then the start does not have the [[strong intrinsic dynamic property]] with respect to $Z$: no single function of $Z$ gives the velocity of $Z$ for every piecewise twice continuously differentiable $\mathcal{J}$.

```quote
Let $\theta_{0}\coloneqq(U_{t=0},V_{t=0})$. Assume that both $U_{t=0}\in\mathbb{R}^{n\times r}$ and $V_{t=0}\in\mathbb{R}^{m\times r}$ have full rank and that $r\leq\text{max}(n,m)$. If $S\coloneqq U_{t=0}^{\top}U_{t=0}-V_{t=0}^{\top}V_{t=0}\neq\lambda\mathrm{Id}_{r}$, then $\theta_{0}$ does not satisfy the strong intrinsic dynamic property with respect to $\phi_{\mathtt{Lin}}$.
```

## Proof

Appendix I of the source. If the start is not relaxed balanced, there is a direction in parameter space along which $Z$ and all conservation laws stay fixed to first order while the matrix that sets the velocity of $Z$ changes. The source then shows, by a theorem on reachable sets, that a loss which is smooth by pieces can steer the flow to every nearby point with the same conserved quantities.

## Remarks

- A start at which the difference is a multiple of the identity is called [[Relaxed balanced initialization of a two-layer linear network|relaxed balanced]]. With one hidden unit every start is.
- What fails is the strong form of the property. The failure does not by itself show that the ordinary [[intrinsic dynamic property]] fails, which asks for twice continuously differentiable losses only ([[tao2026when]], Section 2).
- The negative statement is about all losses at once. For one loss the matrix $Z$ can still follow an equation of its own.
- The source leaves widths above both dimensions open. [[tao2026when]] settles that case for factors of full row rank: [[Which starts of two wide linear layers close on their product]].
- The converse of the source, that a relaxed balanced start closes, is proved for widths up to $\min(c,d)$: [[Gradient flow from a relaxed balanced start closes on the product of two linear layers]].
