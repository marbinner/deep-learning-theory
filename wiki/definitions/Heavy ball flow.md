---
type: definition
kind: procedure
summary: A piecewise-continuous first-order flow whose counterterms match the discrete heavy ball iterates to an arbitrary order of the step size.
axis: algorithm
source: "[[lyu2025heavy]]"
locator: "Theorem 2.1, Eqs. (11)-(14)"
uses: ["[[Heavy ball momentum]]"]
about: ["[[Momentum]]"]
review: draft
---

**Heavy ball flow** (HBF) of order $\alpha \ge 1$ for a differentiable training objective $\mathcal{L}$ is the piecewise-continuous flow on the intervals $[t_k, t_{k+1})$ with $t_k = k\eta$ given by

$$\dot{\theta}(t) = -G_k(\theta(t)) - \eta \, \gamma_k(\theta(t)),$$

where $G_k(\theta) = \beta G_{k-1}(\theta) + \nabla \mathcal{L}(\theta)$ and $\gamma_k$ is the counterterm selected recursively so that the flow's discretization error relative to the discrete [[Heavy ball momentum|heavy ball]] iterates is $O(\eta^\alpha)$.

```quote
#### Theorem 2.1 (HBF with the discretization error $\varepsilon_{k}=\mathcal{O}\left({\eta^{\alpha}}\right)$) .

Let $k\in[N]$ be the iteration count, $\eta$ be the step size, and $t_{k}=k\eta$, the piece-wise continuous time differential equation HB Flow (HBF) for the discrete update Eq. (33)

$$\textup{{HBF: }}\ \dot{\beta}=-G_{k}(\beta)-\eta\gamma_{k}(\beta),\quad t\in[t_{k},t_{k+1})$$

(11)

has a discretization error that satisfies

$$\varepsilon_{k+1}-\varepsilon_{k}=\mathcal{O}\left({\eta^{\alpha+1}}\right)$$

(12)

and, as a result, $\varepsilon_{k}=\mathcal{O}\left({\eta^{\alpha}}\right)$ for $\alpha\geq 1$, if $G_{k}$ and $\gamma_{k}$ has the following formulations:

$\displaystyle G_{k}$
$\displaystyle=\mu G_{k-1}+\nabla L$

(13)

$\displaystyle\gamma_{k}$
$\displaystyle=\sum_{\sigma=0}^{\alpha-2}\eta^{\sigma}\gamma_{k}^{(\sigma)}.$

(14)
```

> [!notation]
> - $\alpha$ — the order to which the flow matches the discrete iterates; the discretization error is $O(\eta^\alpha)$.
> - $G_k$, $\gamma_k$ — the momentum-filtered gradient and the counterterm on the interval $[t_k, t_{k+1})$.
> - $\varepsilon_k$ — the discretization error at step $k$.
> - $\beta$ — the momentum parameter, a number in $[0,1]$.

## Remarks

- The source writes the parameters as `\beta(t)`, the objective as `L`, the momentum parameter as `\mu`, and the discretization step as `\eta`; this wiki writes the parameters $\theta(t)$, the objective $\mathcal{L}$, the momentum parameter $\beta$, and the step size $\eta$. The source's `\gamma_k` is the counterterm, not the step size.
- At $\beta = 0$ the construction reduces to the corresponding high-order continuous approximation of [[Gradient descent (definition)|gradient descent]]. The flow is used in [[lyu2025heavy]] to characterize the implicit bias of heavy ball on diagonal linear networks, which the simple rescaled gradient flow cannot distinguish from gradient descent.
- The leading truncation for order $\alpha = 2$ is $\gamma_k(\theta) = (\nabla \mathcal{L} \cdot \nabla^2 \mathcal{L})/(2(1-\beta)^2)$ times the finite geometric sum in Eq. (18) of [[lyu2025heavy]].
