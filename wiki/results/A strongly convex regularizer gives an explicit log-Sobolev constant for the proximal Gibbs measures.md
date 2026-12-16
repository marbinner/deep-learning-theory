---
type: result
summary: Under a strongly convex smooth regularizer and a bounded first variation of the loss, the free-energy minimizer and every proximal Gibbs measure satisfy a log-Sobolev inequality with an explicit constant.
rigor: proved
kind: theorem
provenance: published
source: "[[suzuki2023convergence]]"
locator: "Section 3.1, Theorem 1"
assumes: ["[[Strongly convex smooth regularizer of the measure-valued objective]]", "[[Bounded Lipschitz first variation with bounded second variation]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Mean-field Langevin dynamics]]"]
review: draft
---

Let $G$ be a measure-valued objective on probability distributions on $\mathbb{R}^D$, written as a loss term plus a regularizer, satisfying [[Strongly convex smooth regularizer of the measure-valued objective]] with regularizer curvatures $\lambda_1,\lambda_2>0$ and [[Bounded Lipschitz first variation with bounded second variation]] with the uniform bound $R_{\mathrm{bv}}$ on the gradient of the first variation of the loss term, and let $\tau>0$ be the temperature. Let $\rho^\star$ be the unique minimizer of the entropy-regularized objective and let $\hat\rho$ be the proximal Gibbs measure of any finite system of particles. Then $\rho^\star$ and every such proximal Gibbs measure satisfy the log-Sobolev inequality with constant $\kappa_\tau$ bounded below explicitly:

$$\kappa_\tau\ \ge\ \frac{\lambda_1}{2\tau}\exp\!\left(-\frac{4R_{\mathrm{bv}}^2}{\lambda_1\tau}\sqrt{2D/\pi}\right)\ \vee\ \left\{\frac{4\tau}{\lambda_1}+\exp\frac{R_{\mathrm{bv}}^2}{2\lambda_1\tau}\left(\frac{R_{\mathrm{bv}}}{\lambda_1}+\sqrt{\frac{2\tau}{\lambda_1}}\right)^{2}\left[2+D+\frac{D}{2}\log\frac{\lambda_2}{\lambda_1}+\frac{4R_{\mathrm{bv}}^2}{\lambda_1\tau}\right]\right\}^{-1}.$$

Furthermore, if the first variation of the loss term itself is bounded, $\lVert V_{\mathrm{loss}}[\rho]\rVert_\infty\le R_{\mathrm{bv}}$ for every distribution $\rho$, then

$$\kappa_\tau\ \ge\ \frac{\lambda_1}{\tau}\exp\!\left(-\frac{4R_{\mathrm{bv}}}{\tau}\right).$$

The two bounds hold for every regularization strength and dimension, with no condition that the interaction between particles be weak or the temperature large.

> [!notation]
> - $D$ — the dimension of the parameter space of one particle.
> - $\tau$ — the temperature of the free energy; the source writes it `\lambda`.
> - $\kappa_\tau$ — the log-Sobolev constant of the free-energy minimizer and of the proximal Gibbs measures, the quantity of the [[Uniform log-Sobolev inequality along the dynamics]]; the source writes it `\alpha`.
> - $\lambda_1$, $\lambda_2$ — the lower and the upper curvature bounds of the regularizer, as in [[Strongly convex smooth regularizer of the measure-valued objective]].
> - $R_{\mathrm{bv}}$ — the uniform bound on the gradient of the first variation of the loss term, as in [[Bounded Lipschitz first variation with bounded second variation]]; in the second bound it also bounds the first variation itself.
> - $V_{\mathrm{loss}}$ — the first variation of the loss term of the objective at a distribution, as in [[Bounded Lipschitz first variation with bounded second variation]]; the source writes its gradient as `\nabla\frac{\delta U}{\delta\mu}`.
> - $\rho^\star$ — the minimizer of the free energy.
> - $\hat\rho$ — the proximal Gibbs measure of a finite system of particles, proportional to the exponential of minus the first variation over the temperature; the source writes it `p_{\mathscr{X}}`.

```quote
#### Theorem 1 .

Under Assumptions 1 and 2,
$\mu^{*}$ and $p_{\mathscr{X}}$ satisfy the log-Sobolev inequality with

$\displaystyle\alpha\geq\frac{\lambda_{1}}{2\lambda}\exp\!\left(\!-\frac{4R^{2}}{\lambda_{1}\lambda}\sqrt{2d/\pi}\right)\vee\left\{\!\frac{4\lambda}{\lambda_{1}}\!+e^{\frac{R^{2}}{2\lambda_{1}\lambda}}\!\!\left(\tfrac{R}{\lambda_{1}}\!+\!\!\sqrt{\tfrac{2\lambda}{\lambda_{1}}}\right)^{2}\left[2\!+\!d\!+\!\tfrac{d}{2}\log\left(\tfrac{\lambda_{2}}{\lambda_{1}}\right)\!+\!4\frac{R^{2}}{\lambda_{1}\lambda}\right]\right\}^{\!-1}.$

Furthermore, if $\|\frac{\delta U(\mu)}{\delta\mu}\|_{\infty}\leq R$ is satisfied for any $\mu\in{\mathcal{P}}_{2}$,
then $\mu^{*}$ and $p_{\mathscr{X}}$ satisfy the LSI with
$\alpha\geq\tfrac{\lambda_{1}}{\lambda}\exp\left(-\tfrac{4R}{\lambda}\right)$.
```

## Proof

The source proves the first bound with Lemma 5 of its Appendix E: Miclo's trick turns the boundedness of the first variation into a perturbation bound on the Gibbs weight, and Lemma 6 carries the log-Sobolev inequality of the Gaussian weight of the strongly convex regularizer through the perturbation; the second bound is the classical Bakry–Émery and Holley–Stroock argument for a bounded first variation, as in Section A.1 of [[nitanda2022convex]] and Proposition 5.1 of [[chizat2022mean]], which the source cites.

## Remarks

- The source writes the temperature as `\lambda`, the log-Sobolev constant as `\alpha`, the minimizer as `\mu^{*}`, the proximal Gibbs measure as `p_{\mathscr{X}}` and the parameter dimension as `d`; here they are $\tau$, $\kappa_\tau$, $\rho^\star$, $\hat\rho$ and $D$.
- This is the verification step the exponential-rate theorems need: the [[Uniform log-Sobolev inequality along the dynamics|uniform log-Sobolev inequality]] is assumed there, and this theorem gives an explicit constant for it from a strongly convex regularizer and a bounded first variation, for any regularization strength, without a weak-interaction or large-noise condition. On this wiki's two-layer example the constant of [[chizat2022mean]] decays exponentially in $1/\tau$ through the bound on the feature; here the decay is in $R_{\mathrm{bv}}^2/\tau$ in the first bound and in $R_{\mathrm{bv}}/\tau$ in the second.
- The bound is on the log-Sobolev constant of the proximal Gibbs measures and of the minimizer, which is what the one-step recursion of [[A one-step recursion bounds the free-energy gap of the discretized mean-field Langevin dynamics]] consumes as its log-Sobolev inequality.