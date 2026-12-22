---
type: result
summary: The gradient flow of the PEIRA objective converges from every start, its stable equilibria are its global minimizers, which hold the leading canonical directions, and every other critical point is a strict saddle.
rigor: proved
kind: proposition
provenance: published
source: "[[arbel2026peira]]"
locator: "Propositions 4.3 and 4.4; proofs in Appendices B, C.1, E and F"
assumes: ["[[Two views with an integrable density ratio]]", "[[Distinct canonical correlations of two views]]", "[[Square-integrable encoders with a linear predictor]]", "[[PEIRA objective]]", "[[Gradient flow (definition)]]"]
independent-of: [target, initialization, regime]
uses: ["[[Strict saddle]]"]
proof-uses: ["[[Coordinates of two encoders in the canonical directions of their views]]"]
about: ["[[Non-contrastive self-supervised learning]]", "[[Dimensional collapse]]", "[[Partial collapse in self-supervised learning]]"]
review: draft
---

Let two arbitrary square-integrable encoders $U$ and $V$ with values in $\mathbb{R}^m$ follow the [[Gradient flow (definition)|gradient flow]] of the [[PEIRA objective]] in the space of encoders. The two views have an [[Two views with an integrable density ratio|integrable density ratio]] and [[Distinct canonical correlations of two views|distinct canonical correlations]] $c_1 > c_2 > \dots$, with canonical directions $u_i$ and $v_i$, and the penalty satisfies $0 < \lambda < \sqrt{c_1}$. From every start the flow converges to a critical point as $t \to \infty$. Let $r_{\max}$ be the largest $i \le m$ with $\sqrt{c_i} > \lambda$. The stable equilibria are exactly the global minimizers of the objective,

$$U(x_1) = \frac{1}{\sqrt2} \sum_{i=1}^{r_{\max}} g(c_i)\, u_i(x_1)\, q_i , \qquad V(x_2) = \frac{1}{\sqrt2} \sum_{i=1}^{r_{\max}} g(c_i)\, v_i(x_2)\, q_i , \qquad g(c) = \sqrt{\sqrt{c} - \lambda} ,$$

with any orthonormal vectors $q_i \in \mathbb{R}^m$, and

$$\min_{U, V} \mathcal{L}_{\mathrm{PEIRA}} = -\frac12 \sum_{i=1}^{r_{\max}} \bigl( \sqrt{c_i} - \lambda \bigr)^2 .$$

Every other critical point, among them $U = V = 0$ and every point that holds fewer than $r_{\max}$ directions, is a [[Strict saddle|strict saddle]].

```quote
Then the only stable equilibria are global minimizers of $\mathcal{E}_{\text{PEIRA}}$ and take the form: [...] Any other critical point of $\mathcal{E}_{\text{PEIRA}}$ is a strict saddle point, and thus unstable. [...] Proposition 4.4 implies that all critical points of $\mathcal{E}_{\text{PEIRA}}$ are either global minimizers or strict saddles, ruling out spurious local minima.
```

> [!notation]
> - $r_{\max}$ — the number of canonical directions that a global minimizer of the PEIRA objective holds.
> - $g(c)$ — the size of a direction with canonical correlation $c$ at a global minimizer.
> - $v_i$ — the $i$-th canonical direction of the second view, a function of $x_2$.
> - $q_i$ — the unit vector of the embedding space that carries the direction $i$.

## Proof

In the source, with the method used for [[Self-distillation with an optimal linear predictor has a Lyapunov function and converges from every start|the self-distillation flow]]. The two flows have the same form in [[Coordinates of two encoders in the canonical directions of their views|canonical coordinates]]: the velocity is $-\lambda\Phi\bigl(I - M_1 \Delta M_1\bigr)$ here and $-\lambda\Phi\bigl(I - M_1 \Delta G \Delta M_1\bigr)$ there, with $M_1 = (G + \lambda I)^{-1}$. The Hessian at each critical point is diagonalized explicitly (Propositions B.7 and B.8). At zero its eigenvalue along a direction of correlation $c$ has the sign of $\lambda^2 - c$. So zero is unstable as soon as $\sqrt{c_1} > \lambda$, while under self-distillation the matching eigenvalue is positive for every $c$. That the stable points are global minimizers follows from a lower bound on the objective by von Neumann's trace inequality (Appendix C.1.2).

> [!notation]
> - $M_1$ — the matrix $(G + \lambda I)^{-1}$, with a row and a column for each canonical pair.

## Remarks

- **What is not claimed.** The convergence is a limit in time with no rate. A start that sits exactly on a saddle stays there, and the source argues only that this needs special starts: it cites results of Lee et al. 2016 and Truong 2020 that such dynamics generically do not converge to strict saddles, and gives no such theorem for its own flow in the space of functions.
- **One sign only.** At every critical point the two embeddings agree along each direction that is held (Proposition 4.3). The equilibria of self-distillation can also hold directions along which they are opposite.
- **The penalty still removes directions.** A direction is kept if $\sqrt{c_i} > \lambda$, and for $\lambda \ge \sqrt{c_1}$ zero is the only stable equilibrium. Its size falls to zero continuously at the threshold. In the self-distillation flow the threshold is $c_i \ge 2\sqrt\lambda$ and the size jumps there from $\sqrt\lambda$ to zero. At $\lambda = 0.1$ the two thresholds are $0.01$ and $0.63$.
- **The first direction can be the constant.** The second moments are not centred, so $c_1 = 1$ belongs to the constant function of each view, and the condition on $\lambda$ is $\lambda < 1$. If $\sqrt{c_2} \le \lambda < 1$, the global minimizer gives every input the same vector. So the theorem rules out stable points that hold fewer directions than the penalty allows. It does not rule out [[Representational collapse]] at every penalty.
- The source tests the count of directions on Gaussian views with six known correlations. Two linear encoders trained on 20,000 pairs reach the rank $r_{\max}$ at every $\lambda$ tried when the correlations are well separated, and a rank within one of it inside a cluster of nearly equal correlations (Appendix G.11, Figure G.5).
- The source writes the objective `E_PEIRA`, the embedding dimension `k` and the canonical directions `ψ_i` and `ξ_i`. An earlier version of the paper had other assumptions in this result, which its second version corrected. This note follows the third version.
