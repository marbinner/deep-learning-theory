---
type: result
summary: On stochastic quadratic problems the expected decrease of one optimally sized sign-descent step over that of a gradient step is governed by the diagonal mass of the Hessian and by the interaction of the noise with its eigenvalues.
rigor: heuristic
provenance: published
source: "[[balles2017dissecting]]"
locator: "Section 2, Eq. (12)-(14)"
about: ["[[Adaptive gradient methods]]"]
uses: ["[[Sign descent (definition)]]"]
assumes: ["[[Stochastic quadratic objective with Gaussian noise]]"]
independent-of: [data, target, architecture, initialization]
shows: ["[[Implicit bias]]"]
review: draft
---

[[balles2017dissecting]] compare the update directions of stochastic gradient descent and of [[Sign descent (definition)|sign descent]] on stochastic quadratic problems, where both can be computed in closed form. The loss is quadratic with a symmetric positive definite Hessian $Q$, the inputs come from a Gaussian centred at the minimizer with variance $\sigma_\star^2$, and the stochastic gradients are Gaussian with covariance $\sigma_\star^2 Q Q$. For any update direction, the expected decrease of one step of the optimal step size is

$$\mathcal{I} = \frac{(\nabla\mathcal{L}^\top \mathbb{E}[z])^2}{2\,\mathbb{E}[z^\top Q z]},$$

and for the two directions the source computes

$$\mathcal{I}_{\mathrm{sgd}} = \frac{1}{2}\,\frac{(\nabla\mathcal{L}^\top \nabla\mathcal{L})^2}{\nabla\mathcal{L}^\top Q \nabla\mathcal{L} + \sigma_\star^2 \sum_{i} \zeta_i^3}, \qquad \mathcal{I}_{\mathrm{ssd}} \ge \frac{1}{2}\,\frac{\bigl(\sum_i (2\rho_i - 1)\,|\nabla\mathcal{L}_i|\bigr)^2}{\sum_i \lambda_i}\, p_{\mathrm{diag}}(Q),$$

where the $\zeta_i$ are the eigenvalues of $Q$, the $\rho_i$ are the probabilities that the sign of the stochastic gradient in coordinate $i$ has the correct sign, and $p_{\mathrm{diag}}(Q) = (\sum_i |Q_{ii}|)/(\sum_{i,j} |Q_{ij}|)$ is the fraction of the mass of $Q$ on its diagonal. The two expressions differ in two ways: the gradient's contains the term $\sigma_\star^2 \sum_i \zeta_i^3$, in which the noise interacts with the eigenspectrum, while the sign's has a milder dependence on the eigenvalues and enters the noise only through the $\rho_i$; and the sign's is multiplied by $p_{\mathrm{diag}}(Q)$, which is $1$ for a diagonal $Q$ and as small as $1/d$ for a worst-case rotation. The quantities are local, depending on the point $\theta$, so the source draws no general conclusion from them; from their structure it concludes that

> the sign direction can be expected to be beneficial for noisy, ill-conditioned problems with diagonally dominant Hessians.

```quote
In summary, we can expect the sign direction to be beneficial for noisy, ill-conditioned problems with diagonally dominant Hessians. It is unclear to what extent these properties hold for real problems, on which sign-based methods like adam are usually applied.
```

> [!notation]
> - $\mathcal{I}$ — the expected decrease of the loss of one step of the optimal step size in the update direction; the source writes it `$\mathcal{I}$`.
> - $\rho_i$ — the probability that the sign of the stochastic gradient in coordinate $i$ equals the sign of the true gradient; the source writes it `$\rho_{i}$`.
> - $p_{\mathrm{diag}}$ — the fraction of the mass of the Hessian on its diagonal; the source writes it `$p_{\text{diag}}$`.
> - $\zeta_i$ — the eigenvalues of the Hessian $Q$; the source writes them `$\lambda_{i}$`, a letter this wiki gives to the penalty strength.
> - $z$ — a candidate update direction, a random vector; the source writes it `$z$`.

## Proof

The source derives the two expressions in Section 2.1, Eq. (13)-(14), and in Appendix B.2 of its supplementary material, from the formula for the expected decrease of one optimally sized step and the Gaussianity of the stochastic gradients; the inequality for the sign direction uses the bound that the entries of the sign vector have absolute value one. The conclusion about noisy, ill-conditioned, diagonally dominant problems is the source's reading of the two expressions, not a theorem: it compares the directions locally, at one point, and not as iterations.

## Remarks

- The result is a comparison of one optimally sized step, not of a convergence rate; the source says the local quantities make "a general and conclusive comparison impossible".
- The source supports the reading with experiments on 100-dimensional stochastic quadratic problems (its Figure 2): on a well-conditioned problem the gradient wins without noise and the difference vanishes with noise; on an ill-conditioned problem the sign wins when the eigenbasis is axis-aligned and the two are equal when it is randomly rotated.
- The source reports the measurements of $p_{\mathrm{diag}}$ on neural network problems that it found: values from 0.1 to 0.6 in the study of Becker and LeCun (1988), and a very ill-conditioned eigenspectrum in the study of Chaudhari et al. (2017); it calls this empirical evidence "far from conclusive".
- The source writes the Hessian `Q`, the noise level `\nu`, the diagonal mass `p_{\text{diag}}`, the success probabilities `\rho_{i}` and the eigenvalues `\lambda_{i}`; this wiki declares $\mathcal{I}$, $\rho_i$, $p_{\mathrm{diag}}$ and $\zeta_i$ here and writes the gradient at the current point as $\nabla\mathcal{L}$.