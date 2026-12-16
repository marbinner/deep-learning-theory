---
type: assumption
summary: The scalar measurement of the parameters is three-times differentiable, with bounded gradient and bounded third derivative.
axis: objective
source: "[[koh2019accuracy]]"
locator: "Appendix E.2, Assumption 2"
review: draft
---

The scalar measurement function $s$ of the parameters is three-times differentiable. Its gradient norm is bounded on the parameter space by a finite constant $C_f$, and its third derivative is bounded in norm.

```quote
#### Assumption 2 (Bounded derivatives of $f$) .

$f(\theta)$ is thrice-differentiable, with $C_{f},C_{f,3}\in\mathbb{R}$ such that

$\displaystyle C_{f}$
$\displaystyle=\sup_{\theta\in\Theta}\left\|\nabla_{\theta}f(\theta)\right\|_{2},$
$\displaystyle C_{f,3}$
$\displaystyle=\sup_{v\in\Theta,\left\|v\right\|_{2}=1}\left\|\left\langle\nabla_{\theta}^{3}f(\hat{\theta}(\mathbf{1})),v\right\rangle\right\|_{\mathrm{op}}.$

These assumptions apply to all the results that follow below.
```

> [!notation]
> - $s$ — the scalar measurement of the parameters whose change a result estimates; the source writes it `f`.
> - $C_f$ — the bound on the norm of the gradient of the measurement.

## Remarks

The source states this as Assumption 2 together with Assumption 1 on the loss, and applies both to the results that follow.
