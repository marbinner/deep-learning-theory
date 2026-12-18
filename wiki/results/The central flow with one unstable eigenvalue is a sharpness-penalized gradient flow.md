---
type: result
summary: With one Hessian eigenvalue at the threshold, the central flow is gradient flow plus a sharpness penalty whose strength is the variance of the oscillations.
rigor: heuristic
provenance: published
source: "[[cohen2025understanding]]"
locator: "Section 3.2.1 and Appendix A.2.2, Eq. (72)"
assumes: ["[[Three-times differentiable training objective]]", "[[Gradient descent (definition)]]", "[[Central flow of gradient descent]]", "[[One Hessian eigenvalue at the edge of stability]]", "[[Fast oscillations along a slowly changing top eigenvector]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Central flow]]", "[[Mechanism of the edge of stability]]"]
uses: ["[[Sharpness (definition)]]"]
review: draft
---

Let $\mathcal{L}$ be a [[Three-times differentiable training objective|three-times differentiable training objective]], let $\eta>0$ be the step size of [[Gradient descent (definition)|gradient descent]], and let $\lambda_{\max}(H(\theta))$ be the [[Sharpness (definition)|sharpness]]. Suppose that at $\theta$ the Hessian has [[One Hessian eigenvalue at the edge of stability|one eigenvalue at the edge of stability]]. Then the [[Central flow of gradient descent|central flow]] has the sharpness-penalized form

$$\frac{\mathrm{d}\theta_t}{\mathrm{d}t}=-\eta\left[\nabla_\theta\mathcal{L}(\theta_t)+\frac{v_t}{2}\nabla_\theta\lambda_{\max}(H(\theta_t))\right],$$

where

$$v_t=\max\left(-\frac{2\langle\nabla_\theta\lambda_{\max}(H(\theta_t)),\nabla_\theta\mathcal{L}(\theta_t)\rangle}{\lVert\nabla_\theta\lambda_{\max}(H(\theta_t))\rVert^2},0\right).$$

When progressive sharpening holds at the point, $\langle\nabla_\theta\lambda_{\max}(H(\theta)),-\nabla_\theta\mathcal{L}(\theta)\rangle>0$, this is the variance the source derives by requiring the sharpness to stay at $2/\eta$. Otherwise $v_t=0$ and the flow follows gradient flow out of the edge of stability. Equivalently, the flow removes from the negative loss gradient its component along the gradient of the sharpness.

> [!notation]
> - $v_t$ — the variance of the displacement of gradient descent from the central flow along the top Hessian eigenvector at time $t$.

```quote
These simplify to:
$$\displaystyle\alpha_{u}(w)=\eta\nabla L(w)^{\top}\nabla S(w),\quad\beta_{u}(w)=\tfrac{\eta}{2}\|\nabla S(w)\|^{2},$$
(71)
where we recall that $S(w)$ denotes the top eigenvalue of $H(w)$ at $w$.
Therefore:
$$\displaystyle\sigma^{2}=\max\quantity( \frac{- 2\nabla L(w)^\top\nabla S(w) }{ \|\nabla S(w)\|^2 }, 0 ).$$
(72)
When $\expectationvalue{-\nabla L(w), \nabla S(w)}>0$, i.e. when progressive sharpening holds, this recovers eq. 13.
Else, $\sigma^{2}=0$, and the central flow will leave the edge of stability.
Finally, since $\Sigma(t)=\sigma^{2}uu^{\top}$, eq. 61 reduces to:
$$\displaystyle\frac{dw}{dt}=-\eta\quantity[ \nabla L(w) + \tfrac{1}{2} \sigma^2 \nabla S(w) ],$$
```

## Derivation

The source derives the flow in Section 3.2.1 by writing the iterate as its time average plus a displacement along the top Hessian eigenvector, expanding the loss to third order (equivalently, the gradient to second order) around the average, and time-averaging over the oscillations. The average displacement vanishes and the averaged gradient becomes the gradient at the average plus one half of the mean squared displacement times the gradient of the sharpness. Requiring the time derivative of the sharpness at $2/\eta$ to vanish gives the value of $v_t$, and substituting it gives the flow above (Appendix A.2.2 gives the same formula as the rank-one case of Definition 4). The source calls the argument informal reasoning; it is not a proof that gradient descent follows the flow.

## Remarks

- The source writes the loss as `L(w)`, the parameters as `w`, the sharpness as `S(w)`, the oscillation variance as `\sigma^{2}(t)`, and the top eigenvector as `u`. The wiki writes $\mathcal{L}$, $\theta$, $\lambda_{\max}(H)$, $v_t$ and avoids a letter for the eigenvector; the wiki's $\sigma$ is a standard deviation.
- The formula is the source's rank-one case of the semidefinite complementarity problem whose solution sets the oscillation covariance in the general central flow (Appendix A.2.2).
- The derivation assumes the oscillations are fast relative to the motion of the averaged iterate and that the displacement lies along the top eigenvector; the source says its experiments validate the simplification.
- On [[Mechanism of the edge of stability]]: the flow's penalty is exactly the term that holds the sharpness at $2/\eta$ — the source sets $v_t$ by requiring the sharpness to stay there — so the note gives, as the source's heuristic account, the mechanism of that problem's self-stabilization half in the case of one unstable eigenvalue.
