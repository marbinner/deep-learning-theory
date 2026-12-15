---
type: assumption
summary: The two update fields are continuous, differentiable and bounded, and their Jacobians in the two players' own parameters are Hurwitz; the source reads this as the concavity of the Lagrangian in the two players' parameters.
axis: algorithm
source: "[[heusel2017gans]]"
locator: "Assumption (A1) of Appendix A2.3, Eq. (133)"
review: draft
---

The update fields $g$ and $h$ of [[Two time-scale update rule]] are continuous, differentiable and bounded, and their Jacobians with respect to the two players' own parameters,

$$\frac{\partial g}{\partial u} \qquad \text{and} \qquad \frac{\partial h}{\partial v},$$

are Hurwitz: the real part of each eigenvalue is strictly negative. The source notes that this corresponds to the assumption in Zhang 2007 that the Lagrangian of the game is concave in the discriminator's parameters and convex in the generator's; it is [[The parameters of the two players stay bounded]] read on the fields and their derivatives rather than on the iterates.

```quote
Assumptions on update function:
$\bm{h}$ and $\bm{g}$ are continuous, differentiable, and bounded.
The Jacobians

$\displaystyle\frac{\partial\bm{g}}{\partial\bm{w}}\quad\text{and}\quad\frac{\partial\bm{h}}{\partial\bm{\theta}}$

(133)

are Hurwitz.
A matrix is Hurwitz if the real part of each eigenvalue is strictly
negative.
This assumptions corresponds to the assumption in [61]
that the Lagrangian is concave in $\bm{w}$ and convex in $\bm{\theta}$.
```

> [!notation]
> - $g$ — the update field of the discriminator, as in [[Two time-scale update rule]]; the source writes `\bm{g}` as a function of `\bm{w}` and `\bm{\theta}`.
> - $h$ — the update field of the generator, as in [[Two time-scale update rule]]; the source writes `\bm{h}` as a function of `\bm{w}` and `\bm{\theta}`.
> - $u$ — the parameter vector of the discriminator, as in [[Two time-scale update rule]]; the source writes it `\bm{w}`.
> - $v$ — the parameter vector of the generator, as in [[Two time-scale update rule]]; the source writes it `\bm{\theta}`.

## Remarks

- The condition is on the update fields, not on the objective: it says each field is smooth and bounded and that each player's own update contracts locally, and it is the assumption under which [[Under equal time-scales the updates revisit the solution infinitely often]] is proved. It is not the same as [[Lipschitz gradient of the training objective]], which bounds the curvature of a single objective; the two say different things about different functions.
- The source states it as assumption (A1) of its Appendix A2.3, the appendix that reproduces Theorem 10 of Zhang 2007; the quote keeps the source's own spelling, `\bm{w}` for the discriminator and `\bm{\theta}` for the generator, with the Jacobians written one for each player's own parameters.