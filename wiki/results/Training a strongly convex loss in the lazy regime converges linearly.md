---
type: result
summary: With a strongly convex loss and an over-parameterized initialization, the lazy gradient flow converges linearly to the global minimizer of the loss, and uniformly in time it stays within O(1/alpha) of the linearized flow.
rigor: proved
kind: theorem
provenance: published
source: "[[chizat2019lazy]]"
locator: "Theorem 2.4"
assumes: ["[[Large output scale]]", "[[Gradient flow (definition)]]"]

review: draft
---

Consider a loss $\Phi$ that is $M$-smooth and strongly convex, with minimizer $y^\star$ and condition number $C_{\mathrm{cond}}$ (the ratio of the smoothness constant to the strong convexity constant), and a model $h$ whose differential at the initialization $\theta_0$ has adjoint $\mathrm{J}h(\theta_0)^\top$ with smallest singular value $s_{\min} > 0$, so that the model is over-parameterized around its initialization. Suppose $\lVert h(\theta_0) \rVert \le C_0 := s_{\min}^3 / (32 C_{\mathrm{cond}}^{3/2} \lVert \mathrm{J}h(\theta_0) \rVert \mathrm{Lip}(\mathrm{J}h))$, and train the scaled objective

$$G_\alpha(\theta) = \frac{1}{\alpha^2} \Phi(\alpha h(\theta))$$

by [[Gradient flow (definition)|gradient flow]] with $\alpha > \lVert y^\star \rVert / C_0$. Write $\gamma$ for the strong convexity constant of the loss. Then for every $t \ge 0$,

$$\lVert \alpha h(\theta_\alpha(t)) - y^\star \rVert \le \sqrt{C_{\mathrm{cond}}}\, \lVert \alpha h(\theta_0) - y^\star \rVert\, \exp(-\gamma\, s_{\min}^2\, t / 4).$$

If moreover $h(\theta_0) = 0$, then as $\alpha \to \infty$ the flow stays uniformly close to the linearization,

$$\sup_{t \ge 0} \lVert \theta_\alpha(t) - \theta_0 \rVert = O(1/\alpha), \qquad \sup_{t \ge 0} \lVert \alpha h(\theta_\alpha(t)) - \alpha \bar h(\bar\theta_\alpha(t)) \rVert = O(1/\alpha), \qquad \sup_{t \ge 0} \lVert \theta_\alpha(t) - \bar\theta_\alpha(t) \rVert = O(\log \alpha / \alpha^2).$$

The lazy flow converges to the global minimizer of the loss at a linear rate, and the comparison with the linearization holds for all time, not only on a finite horizon.

```quote
Theorem 2.4 (Over-parameterized lazy training). Consider a $M$-smooth and $m$-strongly convex loss $R$ with minimizer $y^{\star}$ and condition number $\kappa\coloneqq M/m$. [...] If $\alpha>\|y^{*}\|/C_{0}$, then for $t\geq 0$, it holds

$$\|\alpha h(w_{\alpha}(t))-y^{*}\|\leq\sqrt{\kappa}\|\alpha h(w_{0})-y^{\star}\|\exp(-m\sigma_{\min}^{2}t/4).$$
```

> [!notation]
> - $h$ — the model: a map from the parameters to the output that the loss is applied to.
> - $\Phi$ — the loss, a function of the output of the model; the source writes `R` for it.
> - $G_\alpha$ — the training objective of the scaled model; the source writes `F_\alpha` for it.
> - $\mathrm{J}$ — the differential of the model with respect to its parameters, written $\mathrm{J}h$; the source writes `Dh` for it.
> - $\mathrm{Lip}$ — the Lipschitz constant of the function in brackets.
> - $M$ — the smoothness constant of the loss.
> - $\gamma$ — the strong convexity constant of the loss; the source writes `m` for it, which in this wiki is the width.
> - $C_{\mathrm{cond}}$ — the condition number of the loss: its smoothness constant over its strong convexity constant.
> - $s_{\min}$ — the smallest singular value of the adjoint $\mathrm{J}h(\theta_0)^\top$ of the differential at the initialization.
> - $C_0$ — the bound on the norm of the initial output that the theorem assumes.
> - $\bar h$ — the linearization of the model at the initialization.

## Proof

In the source, Section 2.3 and Appendix B.3. The proof follows the flow in the pushforward metric that the model induces on the output space, where strong convexity of $\Phi$ gives linear convergence, and compares the lazy flow with the linearized one through a stability lemma.

## Remarks

- The theorem is stated for a smooth, strongly convex loss, not for the square loss in particular; the source states it beside the square loss, which is one such loss.
- The source writes `$m$` for the strong convexity constant and `$\sigma_{\min}$` for the smallest singular value; this wiki writes $m$ for the width and reserves $\sigma$ for the noise, so the statement writes $s_{\min}$.
- Over-parameterization here means that $\mathrm{J}h(\theta_0)$ is surjective onto the finite-dimensional output space, so that every function near $h(\theta_0)$ can be fitted (Section 2.3).
- The uniform bounds need $h(\theta_0) = 0$, the centred initialization that removes the bias term of the linearization.
- Under-parameterized models are covered by [[The lazy gradient flow of an under-parameterized model converges to a local minimum]].
