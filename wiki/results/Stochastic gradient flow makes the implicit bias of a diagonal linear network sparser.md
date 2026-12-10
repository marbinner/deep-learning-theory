---
type: result
summary: Stochastic gradient flow over a diagonal linear network converges with high probability to an interpolating solution that minimizes the hyperbolic entropy at an effective initialization scale that stochasticity shrinks.
rigor: proved
kind: theorem
provenance: published
source: "[[pesme2021sgd]]"
locator: "Theorem 1"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[Stochastic gradient flow with the noise of stochastic gradient descent]]", "[[Uniform initialization of a diagonal linear network]]", "[[More parameters than samples]]", "[[Realizable training data]]", "[[Noiseless linear target]]"]
independent-of: []
shows: ["[[Implicit bias]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

Consider the [[Diagonal linear network (definition)|diagonal linear network]] initialized at $w_+(0) = w_-(0) = \alpha \mathbf{1}$ with $\alpha > 0$, and trained on $n < d$ training inputs with labels that an exact fit reproduces, by [[Stochastic gradient flow with the noise of stochastic gradient descent|stochastic gradient flow]] on the [[Squared loss]] with step size $\gamma$ below the explicit bound of the source. Then with probability at least $1 - \delta$ for any $\delta \le 1/2$: the coefficient vector $\beta^\alpha_t$ that the network computes converges to a zero-training-error solution $\beta^\infty_\alpha$, and that solution minimizes the hyperbolic entropy among the interpolants, at the effective scale

$$\beta^\infty_\alpha = \arg\min_{\beta} \; \psi_{\alpha_\infty}(\beta) \quad \text{subject to} \quad X \beta = y, \qquad \alpha_\infty = \alpha \odot \exp\!\Bigl(-2\gamma\, \operatorname{diag}\!\bigl(X^\top X / n\bigr) \int_0^\infty \mathcal{L}\bigl(\beta^\alpha_t\bigr)\, \mathrm{d}t\Bigr),$$

where $\psi_{\alpha}$ is the hyperbolic entropy and $\mathcal{L}$ the training loss. The effective initialization scale $\alpha_\infty$ is strictly smaller than $\alpha$: the stochastic flow selects the interpolant that the deterministic flow would select from a smaller initialization, so the hyperbolic entropy is closer to the $\ell_1$ norm than in the deterministic case, and the integral of the loss sets how much smaller.

```quote
For $p\leq\frac{1}{2}$ and $w_{0,\pm}=\alpha\in(\mathbb{R}_{+}^{*})^{d}$, let $(w_{t})_{t\geq 0}$ follow the stochastic gradient flow (3) with step size $\gamma\leq O\big(\big[\ln(\frac{4}{p})\lambda_{\mathrm{max}}\max\{\|\beta^{*}_{\ell_{1}}\|_{{}_{1}}\ln\big(\frac{\|\beta^{*}_{\ell_{1}}\|_{1}}{\min_{i}\alpha_{i}^{2}}\big),\|\alpha\|_{2}^{2}\}\big]^{-1}\big)$ [...] Then, with probability at least $1-p$: [...] $(\beta_{t})_{t\geq 0}$ converges towards a zero-training error solution $\beta_{\infty}^{\alpha}$ [...] the solution $\beta^{\alpha}_{\infty}$ satisfies $$\hskip-28.45274pt\beta_{\infty}^{\alpha}=\underset{\beta\in\mathbb{R}^{d}\ \text{s.t.}\ X\beta=y}{\mathrm{arg\ min\ }}\phi_{\alpha_{\infty}}(\beta)\quad\text{where }\ \ \alpha_{\infty}=\alpha\odot\exp\left(\!-2\gamma\mathop{\rm diag}\left(\frac{X^{\top}X}{n}\right)\!\!\int_{0}^{+\infty}\!\!\!\!\!\!\!\!L(\beta_{s})\mathop{}\!\mathrm{d}s\!\right).$$ (5)

The theorem is three-fold: with high probability and for an explicit choice of constant step size $\gamma$, (i) the flow $(\beta_{t})_{t\geq 0}$ converges, (ii) its limit $\beta_{\infty}^{\alpha}$ is an interpolating solution, i.e. $X\beta_{\infty}^{\alpha}=y$ , (iii) this solution minimises the hyperbolic entropy problem with a parameter that depends on the dynamics.
```

> [!notation]
> - $\beta$ — the coefficient vector of the diagonal linear network: the prediction on an input $x$ is $x^\top \beta$.
> - $\psi_\alpha$ — the hyperbolic entropy at scale $\alpha$: the penalty whose minimizer among the interpolants the flow reaches, interpolating between the squared $\ell_2$ norm and the $\ell_1$ norm as the scale varies.
> - $\delta$ — the failure probability of the statement: the bounds hold with probability at least $1 - \delta$, for any $\delta \le 1/2$.

## Proof

In the source, Sections 3 and 4 and Appendix B. The coefficient vector follows a stochastic continuous mirror descent with a time-varying potential (Proposition 1); Lyapunov functions built from Bregman divergences of that potential give the convergence of the iterates with high probability (Proposition 2), and integrating the flow gives the minimization problem at the effective scale.

## Remarks

- The source writes the coefficient vector as `\beta`, the training loss as `L`, the hyperbolic entropy as `\phi` and the failure probability as `p`; this wiki writes $\beta$ for the coefficient vector — the letter of the deterministic statements on the model, so the statements embedded above speak of the same vector — $\mathcal{L}$ for the training loss, the wiki's symbol for the training objective, $\psi_\alpha$ for the hyperbolic entropy — the source's `\phi` is spelled `\varphi` in this wiki, which reserves that letter for the activation function, so the note takes the wiki's letter for a mirror-descent potential instead — which is the deterministic statement's penalty `Q_\alpha` up to a positive factor and an additive constant that does not depend on the coefficient vector, so that the two problems select the same interpolants, and $\delta$ for the failure probability, and declares $\gamma$ in [[Stochastic gradient flow with the noise of stochastic gradient descent]].
- The bound on $\gamma$ involves the largest eigenvalue of $X^\top X / n$ and the unknown $\ell_1$ norm of the minimum $\ell_1$-norm interpolant; the source notes that in practice one takes the largest step size for which the iterates converge (Section 3, "Step size").
- The convergence is proved, not assumed: the source contrasts this with earlier works on the model, in which convergence was an assumption (Section 3, "Convergence and proof sketch").
- The effective scale is random and defined only after the fact, since it depends on the whole trajectory (Section 3).
- Under a boundedness condition stated in the appendix, the ratio $\alpha_\infty/\alpha$ is bounded by a power of $\alpha$ as $\alpha \to 0$, so the smaller the initialization the greater the benefit (Eq. (8) and Proposition 6 of the appendix, discussed in Section 4.2).
- The source assumes that the labels are the values of a linear function of the inputs with no noise, and that some parameter vector reproduces them exactly; $\beta^\star_{\ell_1}$, the minimum-$\ell_1$-norm interpolant that enters the step-size bound, is defined only under the second (Section 2.1). So no part of the setup is listed under `independent-of`: `target` by [[Noiseless linear target]] and [[Realizable training data]], `data` because the existence of an exact fit is a condition on the sample and the labels together, and `regime` by [[More parameters than samples]].
