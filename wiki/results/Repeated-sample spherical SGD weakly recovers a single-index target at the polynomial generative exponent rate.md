---
type: result
summary: One-pass spherical SGD with two gradient steps per fresh sample weakly recovers a single-index target in O(d) steps when its polynomial generative exponent is one and in O(d log^2 d) steps when it is two.
rigor: proved
kind: theorem
provenance: published
source: "[[arnaboldi2024repetita]]"
locator: "Theorem 2"
assumes: ["[[Single-index models (definition)]]", "[[Isotropic Gaussian covariates]]", "[[Noiseless labels]]", "[[Polynomially bounded link]]", "[[Dimension tending to infinity]]", "[[Two-layer network (definition)]]", "[[Uniform spherical first layer with a fixed random-sign readout]]", "[[Analytic activation with non-vanishing gradient moments]]", "[[Repeated-sample spherical SGD]]", "[[Correlation loss]]"]
uses: ["[[Polynomial generative exponent]]", "[[Weak recovery of a signal]]"]
models: ["[[Single-index models]]", "[[Two-layer network]]"]
about: ["[[Data reuse in multi-index learning]]"]
review: draft
---

Let the inputs be standard Gaussian in $\mathbb{R}^d$ and let the labels be a noiseless single-index target $y = g(v_\star^\top x)$ whose link $g$ grows at most polynomially. Train a two-layer network by repeated-sample spherical SGD with one fresh example per step, inner step size $\rho = \rho_0/d$, fixed random-sign readout and first-layer weights uniform on the unit sphere, with an activation that is analytic with polynomially bounded derivatives and non-vanishing Gaussian moment conditions, and with the correlation loss.

Fix $\delta > 0$. On an event of probability $1/2$ over the initialization, there exist constants $\gamma_0(\delta)$ and $M(\delta)$ such that the following holds, for almost every positive $\rho_0$: if the polynomial generative exponent $\ell_p^\star$ of the link equals $1$, choose outer learning rate $\gamma = \gamma_0(\delta)/d$, and the first layer weakly recovers the target direction in at most $M(\delta)d$ steps with probability at least $1-\delta$; if $\ell_p^\star = 2$, choose $\gamma = \gamma_0(\delta)/(d\log d)$, and weak recovery occurs in at most $M(\delta)d\log^2 d$ steps with probability at least $1-\delta$. In a network of width $m = O(\log(1/\delta))$, at least one unit achieves weak recovery with probability at least $1-\delta$.

```quote
Suppose that Assumptions 1-4 hold, and let $\rho=\rho_{0}d^{-1}$. Then, under an event of probability $1/2$ on the initialization $(a_{0},\mathbf{w}_{0})$, for each $\delta>0$, there exist constants $\gamma_{0}(\delta)$ and $C(\delta)$ such that the following holds:

- •

If $\ell_{p}^{\star}=1$, choosing $\gamma=\gamma_{0}(\delta)d^{-1}$, then
$\mathbb{P}(t^{+}_{\eta}\leq C(\delta)\cdot d)\geq 1-\delta$,

- •

If $\ell_{p}^{\star}=2$, choosing $\gamma=\gamma_{0}(\delta)[d\log(d)]^{-1}$, then
$\mathbb{P}(t^{+}_{\eta}\leq C(\delta)\cdot d\log(d)^{2})\geq 1-\delta$.

The above holds for almost every choice of $\rho_{0}$ under the Lebesgue measure. In particular, in a network with $p=O(\log\frac{1}{\delta})$ neurons, at least one of them achieves weak recovery with probability $1-\delta$.
```

> [!notation]
> - $\rho_0$ — the prefactor of the inner step size, $\rho = \rho_0/d$.
> - $\delta$ — the failure probability.
> - $\gamma_0(\delta)$ — the prefactor of the outer learning rate.
> - $M(\delta)$ — the constant that bounds the number of steps, written $C(\delta)$ in the source.
> - $g$ — the link function of the single-index target, written `h^*` in the source.
> - $v_\star$ — the unknown unit direction of the single-index target.

## Proof

The source proves Theorem 2 in Appendix B.1. The gradient of the correlation loss at the perturbed point is a non-linear function of the label because of the inner step, so the two-step update behaves as an SGD update on a polynomial transformation of the label; the polynomial generative exponent is the degree of the first non-zero Hermite coefficient of that transformed target, and the analysis follows the one-pass SGD potential for that exponent.

## Remarks

- The number of steps equals the number of fresh samples, because one sample is drawn per step. Each sample is seen twice, in the two gradient evaluations of the same step. Thus the theorem is about two gradient evaluations per sample, not about a second pass over the whole dataset.
- The source states the two cases $\ell_p^\star = 1$ and $\ell_p^\star = 2$; it says it expects Theorem 2 to hold for the general update of Algorithm 1 without the spherical normalization, which it uses in Assumption 3 for the proof.
- The source writes the link as $h^\star$, the target direction as `w^*`, the outer learning rate as $\gamma$, the inner prefactor as $\rho_0$, the stopping time as $t^+_\eta$ with threshold $\eta$, and the width as `p`. This note writes the link $g$, the direction $v_\star$, drops the stopping-time symbol in favour of weak recovery, and keeps $\rho_0$, $\gamma$ and $\gamma_0$; the source's threshold `\eta` is not the learning rate here.
- The assumption on the activation is [[Analytic activation with non-vanishing gradient moments]], which the source's Theorem 2 lists as Assumption 4; the polynomial growth of the link is Assumption 1 of the source.
