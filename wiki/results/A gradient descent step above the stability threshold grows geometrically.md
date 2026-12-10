---
type: result
summary: For gradient descent whose effective curvature along a step exceeds two over the step size, the step norm grows geometrically, so a bounded trajectory cannot remain above the stability threshold.
rigor: proved
kind: proposition
provenance: published
source: "[[litman2026origin]]"
locator: "Proposition 5.1"
about: ["[[Edge of stability]]"]
explains: ["[[Edge of stability]]"]
assumes: ["[[The training objective is twice continuously differentiable]]", "[[Gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
review: draft
---

Let $\mathcal{L}$ be twice continuously differentiable ([[The training objective is twice continuously differentiable]]) and let $\theta_t$ be the iterates of [[Gradient descent (definition)|gradient descent]] with step size $\eta>0$, with displacements $\Delta_t=\theta_{t+1}-\theta_t$. Define the uniform Hessian average along the step segment and the effective curvature along the step,

$$\bar H_t=\int_0^1\nabla_\theta^2\mathcal{L}(\theta_t+\nu\Delta_t)\,\mathrm{d}\nu,\qquad \bar r_t=\frac{\Delta_t^\top\bar H_t\Delta_t}{\lVert\Delta_t\rVert^2}.$$

Then

$$\langle\Delta_{t+1},\Delta_t\rangle=(1-\eta\bar r_t)\lVert\Delta_t\rVert^2.$$

Consequently, if $\bar r_t\ge 2/\eta+\omega$ for some $\omega>0$, then $\lVert\Delta_{t+1}\rVert\ge(1+\eta\omega)\lVert\Delta_t\rVert$, and iterating the inequality, the step norm grows geometrically for as long as the effective curvature stays above the threshold.

> [!notation]
> - $\Delta_t$ — the displacement of one gradient descent step, $\Delta_t=\theta_{t+1}-\theta_t$.
> - $\nu$ — the position along the step segment, from $0$ at $\theta_t$ to $1$ at $\theta_{t+1}$.
> - $\bar H_t$ — the uniform average of the Hessian along the step segment.
> - $\bar r_t$ — the effective curvature of the objective along the step, with the uniform Hessian average.
> - $\omega$ — the amount by which the effective curvature exceeds the stability threshold $2/\eta$.

```quote
#### Growth above the threshold.

Write $\bar{r}_{k}\triangleq d_{k}^{\top}\bar{H}_{k}d_{k}/\|d_{k}\|_{2}^{2}$.

#### Proposition 5.1 (Growth above the threshold) .

$\langle d_{k+1},d_{k}\rangle=(1-\eta\bar{r}_{k})\|d_{k}\|_{2}^{2}$. Hence if $\bar{r}_{k}\geq 2/\eta+\delta$, then $\|d_{k+1}\|_{2}\geq(1+\eta\delta)\|d_{k}\|_{2}$, and a sustained above-threshold run of length $t-s$ yields geometric growth: $\|d_{t}\|_{2}\geq(1+\eta\delta)^{t-s}\|d_{s}\|_{2}$.
```

## Proof

The source writes the displacement recurrence as $\Delta_{t+1}=(I-\eta\bar H_t)\Delta_t$, which follows from differencing the gradient descent update and applying the fundamental theorem of calculus to the gradient. Taking the inner product with $\Delta_t$ gives the identity, and the inequality follows from $\bar r_t\ge2/\eta+\omega$. Iterating the inequality gives the geometric growth. The proof is in Appendix C of the source.

## Remarks

- The source writes the parameters as `w_k`, the displacement as `d_k`, the uniform Hessian average as `\bar{H}_k` and the effective curvature as `\bar{r}_k`; the wiki writes $\theta_t$, $\Delta_t$, $\bar H_t$ and $\bar r_t$.
- The statement does not say that the trajectory is bounded; it says that if the trajectory is bounded, it cannot remain above the threshold. The source draws this conclusion in the sentence after the proposition.
- The companion bound inside the stability window is the source's Theorem 5.2, an oscillatory cancellation that prevents secular drift when the multipliers lie in $[-1,0]$.
