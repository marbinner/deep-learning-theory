---
type: result
summary: On a stochastic quadratic problem a rotated eigenbasis lowers the guaranteed gain of one sign-descent step, although the sign step's gain does not mix the gradient noise with the curvature spectrum.
rigor: proved
kind: proposition
provenance: published
source: "[[balles2018dissecting]]"
locator: "Section 2.1"
assumes: ["[[Stochastic quadratic problem (definition)]]"]
about: ["[[Sign descent]]"]
independent-of: [architecture, initialization, regime]
review: draft
---

Let $\theta$ be a point of a [[Stochastic quadratic problem (definition)|stochastic quadratic problem]], and compare two update directions $z$ by the expected decrease of the objective after the step $\eta z$ that maximizes it locally:

$$J(z) := \bigl| \mathbb{E}[\mathcal{L}(\theta + \eta_\star z)] - \mathcal{L}(\theta) \bigr| = \frac{(\nabla_\theta \mathcal{L}(\theta)^\top \mathbb{E}[z])^2}{2 \, \mathbb{E}[z^\top Q z]} .$$

For stochastic gradient descent, $z = -\zeta(\theta)$, and for [[Sign descent (definition)|sign descent]], $z = -\operatorname{sign}(\zeta(\theta))$. The two improvements are

$$J_{\mathrm{sgd}}(\theta) = \frac{1}{2} \frac{(\nabla_\theta \mathcal{L}(\theta)^\top \nabla_\theta \mathcal{L}(\theta))^2}{\nabla_\theta \mathcal{L}(\theta)^\top Q \nabla_\theta \mathcal{L}(\theta) + \tau^2 \sum_{i=1}^{p} \omega_i^3} ,$$

$$J_{\mathrm{sd}}(\theta) \ge \frac{1}{2} \frac{\bigl( \sum_{i=1}^{p} (2\rho_i - 1) \lvert \nabla_\theta \mathcal{L}(\theta)_i \rvert \bigr)^2}{\sum_{i=1}^{p} \omega_i} \, p_{\mathrm{diag}}(Q) ,$$

where $\omega_i$ are the eigenvalues of $Q$ and

$$p_{\mathrm{diag}}(Q) := \frac{\sum_{i=1}^{p} \lvert q_{ii} \rvert}{\sum_{i,j=1}^{p} \lvert q_{ij} \rvert}$$

is the fraction of the absolute mass of $Q$ that lies on its diagonal. In the improvement of the gradient step the noise and the curvature spectrum interact through $\tau^2 \sum_i \omega_i^3$; in the improvement of the sign step the noise appears only through the success probabilities $\rho_i$. The factor $p_{\mathrm{diag}}(Q)$ is one when $Q$ is diagonal, at least $1/p$ in general, and about $1.57/p$ for a random orientation of the eigenvectors, so a rotated eigenbasis shrinks the sign step's gain.

```quote
We compute this quantity for sgd ($z=-g(\theta)$) and ssd ($z=-\sign(g(\theta))$) in §B.2 of the supplementary material and find

$\displaystyle\mathcal{I}_{\textsc{sgd}}(\theta)$
$\displaystyle=\frac{1}{2}\,\frac{(\nabla\mathcal{L}(\theta)^{T}\nabla\mathcal{L}(\theta))^{2}}{\nabla\mathcal{L}(\theta)^{T}Q\nabla\mathcal{L}(\theta)+\nu^{2}\sum_{i=1}^{d}\lambda_{i}^{3}},$

(13)

$\displaystyle\mathcal{I}_{\textsc{ssd}}(\theta)$
$\displaystyle\geq\frac{1}{2}\frac{\left(\sum_{i=1}^{d}(2\rho_{i}-1)|\nabla\mathcal{L}(\theta)_{i}|\right)^{2}}{\sum_{i=1}^{d}\lambda_{i}}p_{\text{diag}}(Q),$

(14)

where the $\lambda_{i}\in\mathbb{R}_{+}$ are the eigenvalues of $Q$ and $p_{\text{diag}}(Q):=(\sum_{i=1}^{d}|q_{ii}|)/(\sum_{i,j}^{d}|q_{ij}|)$ measures the percentage of diagonal mass of $Q$.
```

> [!notation]
> - $J$ — the expected improvement of one step in a direction $z$ at the point.
> - $z$ — an update direction: a vector added to the parameters up to the step size.
> - $\eta_\star$ — the step size that maximizes the expected improvement at the point.
> - $J_{\mathrm{sgd}}$ — the expected improvement of one gradient-descent step.
> - $J_{\mathrm{sd}}$ — the expected improvement of one sign-descent step.
> - $\omega_i$ — the $i$-th eigenvalue of $Q$.
> - $q_{ij}$ — the entry in row $i$ and column $j$ of $Q$.
> - $p_{\mathrm{diag}}(Q)$ — the fraction of the absolute mass of $Q$ that lies on its diagonal.
> - $\rho_i$ — the success probability: the probability that the sign of coordinate $i$ of the stochastic gradient is the sign of the true gradient.
> - $\operatorname{sign}$ — the sign of a real number: one for a positive number, zero for zero and minus one for a negative number.

## Derivation

In the source, Appendix B.2.1. The improvement is $\frac{1}{2}(\nabla_\theta \mathcal{L}^\top \mathbb{E}[z])^2 / \mathbb{E}[z^\top Q z]$ at the optimal local step size. For the gradient step, $\mathbb{E}[\zeta] = \nabla_\theta \mathcal{L}$ and the covariance of the stochastic gradient $\zeta$ is $\tau^2 Q Q$, whose trace against $Q$ is $\tau^2 \sum_i \omega_i^3$. For the sign step, $\mathbb{E}[\operatorname{sign}(\zeta)_i] = (2\rho_i - 1)\operatorname{sign}(\nabla_\theta \mathcal{L}_i)$ and $\operatorname{sign}(\zeta)^\top Q \operatorname{sign}(\zeta) \le \sum_{i,j} \lvert q_{ij} \rvert$, which gives the factor $p_{\mathrm{diag}}(Q)$ after using that the diagonal of a positive definite $Q$ is positive and sums to $\sum_i \omega_i$.

## Remarks

- The source writes the parameters as `\theta`, the objective as `\mathcal{L}`, the dimension as `d`, the eigenvalues as `\lambda_i`, the diagonal mass as `p_{\text{diag}}(Q)`, and the two improvements as `\mathcal{I}_{\textsc{sgd}}` and `\mathcal{I}_{\textsc{ssd}}`; this note writes $p$ parameters, $J$ for the improvement, $\omega_i$ for the eigenvalues, and sd for sign descent.
- The source's summary of the comparison is that the sign direction is expected to be beneficial for noisy, ill-conditioned problems with diagonally dominant Hessians, and that it is unclear how far these properties hold for the problems on which sign-based methods are applied (Section 2.1). The inequality for the sign step is a lower bound, so the factor $p_{\mathrm{diag}}(Q)$ can understate the sign step's advantage on a rotated problem.
- The comparison is local: it compares one step at one point at the step size that is optimal there, not the trajectory or the loss at the end of training. The source reports simulations on 100-dimensional stochastic quadratic problems in Figure 2, which are described on the page [[Sign descent]].
