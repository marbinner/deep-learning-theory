---
type: result
summary: Self-distillation with a stopped gradient and an exact ridge-optimal linear predictor never increases an explicit function of two second moments of the embeddings, and it converges to a combination of canonical directions of the views.
rigor: proved
kind: proposition
provenance: published
source: "[[arbel2026peira]]"
locator: "Proposition 4.1 and Equation (8); proof in Appendices B.3, C.2.1 and E"
assumes: ["[[Two views with an integrable density ratio]]", "[[Distinct canonical correlations of two views]]", "[[Square-integrable encoders with a linear predictor]]", "[[Ridge-regularized symmetric prediction loss]]", "[[Self-distillation flow with an optimal linear predictor]]"]
independent-of: [target, initialization, regime]
proof-uses: ["[[Coordinates of two encoders in the canonical directions of their views]]"]
about: ["[[Non-contrastive self-supervised learning]]", "[[Asymmetry between teacher and student]]", "[[Partial collapse in self-supervised learning]]"]
review: draft
---

Let two encoders $U$ and $V$ with values in $\mathbb{R}^m$ follow the [[Self-distillation flow with an optimal linear predictor]] with penalty $\lambda > 0$. The two views have an [[Two views with an integrable density ratio|integrable density ratio]] and [[Distinct canonical correlations of two views|distinct canonical correlations]] $c_i$, with canonical directions $u_i$ and $v_i$. From every pair of square-integrable encoders the flow exists for all $t \ge 0$, and along it the function

$$\Lambda(U, V) = \frac13 \operatorname{tr}\Bigl[ \bigl( C_{\mathrm{in}} + \lambda I \bigr)^3 \Bigr] - \frac12 \operatorname{tr}\bigl[ C_{\mathrm{cross}}^2 \bigr]$$

never increases. As $t \to \infty$ the encoders converge in mean square to an equilibrium. Every equilibrium has the form

$$U(x_1) = \frac{1}{\sqrt2} \sum_{(i, s) \in D} h_{i,s} \, u_i(x_1) \, q_{i,s} , \qquad V(x_2) = \frac{1}{\sqrt2} \sum_{(i, s) \in D} s \, h_{i,s} \, v_i(x_2) \, q_{i,s} ,$$

where $D$ is any set of at most $m$ pairs of an index $i$ with $c_i \ge 2\sqrt\lambda$ and a sign $s = \pm 1$, the vectors $q_{i,s} \in \mathbb{R}^m$ are orthonormal, and each size $h_{i,s}$ is one of the two numbers

$$h_{\pm}(c_i) = \frac{c_i \pm \sqrt{c_i^2 - 4\lambda}}{2} .$$

```quote
Under (A) of Section A.1 and assuming that $c_{1},\dots,c_{{{\color[rgb]{0,0,0}R}}}$ are all distinct, for any initial condition $(U_{0},V_{0})\in\mathcal{U}\times\mathcal{V}$, the dynamics in Equation 7 admit the function $\mathcal{L}$ in Equation 8 as a Lyapunov function, and necessarily converge to an equilibrium point of the form: [...] The filter $f_{\epsilon}$ thresholds canonical directions according to the regularization level $\lambda$: only directions with sufficiently large canonical correlation can appear at an equilibrium.
```

> [!notation]
> - $\Lambda$ — the Lyapunov function of the self-distillation flow, a function of the two encoders.
> - $D$ — the set of canonical directions, each with a sign, that an equilibrium holds.
> - $s$ — the sign of a direction: $+1$ if the two embeddings agree along it and $-1$ if they are opposite.
> - $q_{i,s}$ — the unit vector of the embedding space that carries the direction $i$ with the sign $s$.
> - $h_{i,s}$ — the size of that direction at the equilibrium.
> - $h_{\pm}$ — the two sizes that a direction with a given canonical correlation can have at an equilibrium.

## Proof

Appendices B to F of the source. In [[Coordinates of two encoders in the canonical directions of their views|canonical coordinates]] put $M_1 = (G + \lambda I)^{-1}$ and $M_2 = (G + \lambda I)^2 - \Delta G \Delta$. The gradient of $\Lambda$ is $2 \Phi M_2$ and the velocity of the flow is $-\lambda \Phi M_1 M_2 M_1$ (Equations (109) and (110)). Since $G$ and $M_1$ commute, this gives

$$\frac{\mathrm{d}\Lambda}{\mathrm{d}t} = -2\lambda \operatorname{tr}\bigl[ G M_3^2 \bigr] \le 0 , \qquad M_3 = M_1^{1/2} M_2 M_1^{1/2} .$$

Convergence of the encoders themselves needs more, because a function can stop decreasing while the state still wanders. The source bounds the squared velocity from above by the rate at which $\Lambda$ falls and from below by its squared gradient. It shows that $\Lambda$ grows at infinity and is bounded below, and applies a gradient inequality of Łojasiewicz–Simon type for functions on a Hilbert space (Propositions B.3 to B.5). The form of the equilibria comes from the equation $\Phi M_1 M_2 M_1 = 0$. It forces $G$ to be diagonal when the correlations are distinct, and then splits into one equation for each direction, $(h^2 + \lambda)^2 = h^2 c_i^2$ (Proposition B.6 and Appendix F.1).

> [!notation]
> - $M_1$, $M_2$, $M_3$ — matrices with a row and a column for each canonical pair, defined from $G$ and $\Delta$ in this proof.

## Remarks

- **Time.** The convergence is a limit as time goes to infinity. The source gives no rate.
- **What is idealized.** The predictor is exact at every instant, the expectations are those of the population, time is continuous, and the encoders are arbitrary functions. The source lists finite steps, estimated second moments, moving averages and neural networks as what a complete guarantee would have to add (its Section 7).
- **Not a gradient flow, and close to one.** The velocity is in general not the gradient of any function. But the two formulas in the proof give, for the velocity, $-\frac{\lambda}{2} (C_{\mathrm{in}} + \lambda I)^{-1} \, \nabla\Lambda \, (G + \lambda I)^{-1}$, because $\Phi (G + \lambda I)^{-1} = (C_{\mathrm{in}} + \lambda I)^{-1} \Phi$. It is the gradient of $\Lambda$ between two positive definite matrices that depend on the state. The source does not spell this out.
- **The equilibria are many.** The set $D$ is arbitrary, so this result alone does not say that the leading directions are learned. [[Collapse is a stable equilibrium of self-distillation with an optimal linear predictor]] says which equilibria are stable.
- **The first direction can be the constant.** The second moments are not centred, so $c_1 = 1$ belongs to the constant function of each view.
- With repeated correlations the flow still converges (the source's Proposition B.5 does not use that they are distinct). The equilibria then have a free rotation within each group of equal correlations. The source works this out in words for the gradient flow of the [[PEIRA objective]] (its Appendix B.6), and says of all its proofs that the condition can be relaxed (Section 7).
- For a target that follows the online encoder by a moving average the source has the same equilibria, citing Ponce et al. 2026, and leaves convergence open (its footnote 2).
- The source writes the Lyapunov function `L(U,V)`, the matrices $C_{\mathrm{in}}$ and $C_{\mathrm{cross}}$ as `N_{U,V}` and `Σ_{U,V}`, and the two sizes as `f_{1}` and `f_{-1}`.
