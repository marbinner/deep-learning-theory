---
type: result
summary: "If the loss of every batch is quadratic along one direction, with the same critical point and a random curvature, stochastic gradient descent converges to this point exactly if the mean logarithm of its step factor is negative."
rigor: proved
kind: theorem
provenance: published
source: "[[ziyin2023type]]"
locator: "Theorem 1, proof in Appendix B.1"
assumes: ["[[Loss of every batch quadratic along one common direction]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Invariant set of stochastic gradient descent]]"]
about: ["[[Stochastic collapse]]", "[[SGD noise]]"]
review: draft
---

Let the [[Loss of every batch quadratic along one common direction|loss of every batch be quadratic along one common direction]] $\nu$, with the common critical point $\theta^\star$ and a curvature $\kappa$ that is drawn anew for every batch. Then a step of [[Stochastic gradient descent (definition)|stochastic gradient descent]] with learning rate $\eta$ multiplies the distance $\nu^\top(\theta_t-\theta^\star)$ by $1-\eta\kappa$. From every start,

$$\nu^\top(\theta_t-\theta^\star)\to0\ \text{ in probability}\qquad\Longleftrightarrow\qquad\mathbb{E}\,\log\lvert1-\eta\kappa\rvert<0 .$$

The start with $\nu^\top(\theta_0-\theta^\star)=0$ is left out, since it never moves. The mean curvature $\mathbb{E}\,\kappa$ can be negative, so the critical point can be a maximum of the average loss.

```quote
Let $\theta_{t}$ follow Eq. (5). Then, for any distribution of $h(x)$, $n^{T}(\theta_{t}-\theta^{*})\to_{p}0$ if and only if
```

## Proof

Appendix B.1. After $t$ steps the logarithm of the distance is the logarithm of the first distance plus a sum of $t$ independent terms $\log\lvert1-\eta\kappa\rvert$. By the law of large numbers the sum divided by $t$ tends to the mean of one term. If the mean is negative, the sum tends to minus infinity and the distance to zero. If the mean is positive, the distance grows without bound. The source does not write out the case of mean zero.

## Remarks

- **It is about the algorithm.** The steps are discrete and the learning rate is fixed. [[Gradient noise makes an invariant point attractive when half its curvature outweighs the negative curvature of the loss]] is the corresponding statement for the diffusion model, and it covers losses that are not quadratic.
- **Small learning rate.** To second order in $\eta$ the condition reads $\mathbb{E}\,\kappa+\frac12\eta\,\mathbb{E}\,\kappa^2>0$ (Section 4.2). The diffusion model has the variance of $\kappa$ where this has its second moment. The two agree if the mean of $\kappa$ is small against its spread. The comparison is of this note.
- **Large learning rate.** If $\eta$ is so large that $\lvert1-\eta\kappa\rvert$ is mostly above one, the point repels again, even if it is a minimum. The diffusion model does not show this.
- **The mean says something else.** The mean of the distance is multiplied by $1-\eta\,\mathbb{E}\,\kappa$ at every step, so at a maximum it grows although the distance itself tends to zero. A few rare runs with a very large distance carry the mean (Section 4.3).
- **Several directions.** If the curvature of each batch is a matrix, the source replaces the condition by the sign of the largest Lyapunov exponent, the average growth of the logarithm of the distance per step for the worst start (Theorem 3). It has no formula for the exponent in general.
- An earlier paper proves that a negative mean is sufficient, for one weight ([[ziyin2022sgd]], Proposition 2).
