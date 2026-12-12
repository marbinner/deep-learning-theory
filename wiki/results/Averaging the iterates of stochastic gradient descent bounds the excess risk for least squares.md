---
type: result
summary: For least squares, the averaged iterate of constant-step stochastic gradient descent has an excess risk bounded by a bias term that decays geometrically and a variance term of order one over the number of averaged iterates.
rigor: proved
kind: theorem
provenance: published
source: "[[jain2017markov]]"
locator: "Theorem 1"
assumes: ["[[Finite fourth moment and invertible second moment of the inputs]]", "[[Small constant learning rate]]", "[[Stochastic gradient descent (definition)]]", "[[Linear predictor]]", "[[Squared loss]]"]
independent-of: [target, initialization, regime]
models: ["[[Linear regression]]"]
quantity: ["[[Population risk]]"]
review: draft
---

Let the inputs meet [[Finite fourth moment and invertible second moment of the inputs]], let the predictor be a [[Linear predictor|linear predictor]] $f(x; w) = w^\top x$, and let the labels be scored by the [[Squared loss]], so that the [[population risk]] of a weight vector is

$$R(w) = \tfrac{1}{2}\,\mathbb{E}\left[ (y - w^\top x)^2 \right],$$

and $w^\star$ is its minimizer. Run [[Stochastic gradient descent (definition)|stochastic gradient descent]] with one example per step and a constant learning rate $\eta$ below the threshold of [[Small constant learning rate]], which here is $\eta < 1/c^2$. Let $w_t$ be the iterate at step $t$, $w_0$ its initialization, and

$$\bar w_{t:T} := \frac{1}{T-t}\sum_{t'=t}^{T-1} w_{t'}$$

the average of the iterates from step $t$ to step $T-1$. Then for every $0 \le t < T$,

$$\mathbb{E}\left[ R(\bar w_{t:T}) \right] - R(w^\star) \le \left( \sqrt{\tfrac{1}{2}\,\exp(-\eta\mu t)\,c^2\,\lVert w_0 - w^\star \rVert^2} + \sqrt{\left(1 + \frac{\eta c^2}{1 - \eta c^2}\,\rho_{\mathrm{misspec}}\right)\frac{\kappa_{\mathrm{MLE}}}{T-t}} \right)^2 .$$

```quote
Theorem 1. Suppose $\gamma<\frac{1}{R^{2}}$. The risk is bounded as: $\displaystyle\mathbb{E}[L(\overline{w}_{t:T})]-L(w^{*})\leq\bigg(\sqrt{\frac{1}{2}\,\exp\big(-\gamma\mu t\big)R^{2}\|w_{0}-w^{*}\|^{2}}+\sqrt{\big(1+\frac{\gamma R^{2}}{1-\gamma R^{2}}\rho_{\mathrm{misspec}}\big)\frac{\sigma_{\mathrm{MLE}}^{2}}{T-t}}\,\bigg)^{2}\,.$ The bias term (the first term) decays at a geometric rate (one can set $t=T/2$ or maintain multiple running averages if $T$ is not known in advance). If $\gamma=1/(2R^{2})$ and the model is well-specified ($\rho_{\mathrm{misspec}}=1$), then the variance term is $2\sigma_{\mathrm{MLE}}/\sqrt{T-t}$, and the rate of the bias contraction is $\mu/R^{2}$.
```

> [!notation]
> - $T$ — the number of steps of the descent whose iterates are averaged.
> - $\bar w_{t:T}$ — the average of the iterates from step $t$ to step $T-1$.
> - $\Gamma$ — the second moment matrix of the inputs weighted by the squared residual, $\mathbb{E}\left[(y - w^{\star\top} x)^2 x x^\top\right]$.
> - $\kappa_{\mathrm{MLE}}$ — the asymptotic risk constant of the maximum likelihood estimator: half the trace of the product of the inverse of the second moment matrix of the inputs with the noise-weighted second moment.
> - $\rho_{\mathrm{misspec}}$ — the misspecification ratio: the number of parameters times the operator norm of the noise-weighted second moment under the second moment matrix of the inputs, divided by the trace of the product of the inverse of that matrix with the noise-weighted second moment. It equals one when the labels are a linear function of the inputs plus noise independent of them.
> - $\operatorname{Tr}$ — the trace of a matrix.

## Proof

[[jain2017markov]], Theorem 1, proved in Section 3 through Lemmas 1 to 6. The proof writes the error of the average as a bias term, which contracts by a factor $(1 - \eta\mu)$ at each step, plus a variance term, which it bounds through the stationary covariance of the iterates: the variance term is at most the trace of the stationary covariance of the iterates divided by $\eta(T-t)$, and that covariance is bounded through $\Gamma$ and the fourth-moment constant.

## Remarks

- The source writes the parameters as `w`, the learning rate as `γ`, the risk as `L`, the fourth-moment constant as `R`, the noise-weighted second moment as `Σ` and the average as `w̄_{t:T}`. The wiki writes the risk $R$, so the fourth-moment constant is $c$ here, and $\Gamma$ stands in for the source's `Σ`, which is not the wiki's $\Sigma$, the covariance of the inputs.
- Setting $t = T/2$, as the source suggests, leaves a bias that is exponentially small in $T$ and a variance term of order one over $T$, so the excess risk falls as one over $T$ up to constants. The bound holds for every $t < T$, so it also covers the average of a tail of the trajectory.
- The display bounds the squared sum of the two terms, and the source reads its second term as a fluctuation: at $\eta = 1/(2c^2)$ on a well-specified model it is $2\kappa_{\mathrm{MLE}}/\sqrt{T-t}$, of order one over the square root of the number of averaged iterates, and the variance term of the excess-risk bound is its square. The excess risk of the average therefore falls as one over the number of averaged iterates, but the displayed fluctuation falls as one over their square root.
- The source's risk has a factor one half in front of the squared error, as in its display; the wiki's [[Squared loss]] leaves the constant factor open, and the statement above keeps the source's half, which is also inside $\kappa_{\mathrm{MLE}}$.
- The target is unrestricted: the labels need not be a linear function of the inputs plus independent noise, and the factor $\rho_{\mathrm{misspec}}$ is what the bound pays for the departure. The theorem does not assume anything about the initialization, and the bound holds at every number of iterations.
- The paper's abstract and introduction call the averaged iterate statistically minimax optimal; that reading uses the constant $\kappa_{\mathrm{MLE}}$ of the maximum likelihood estimator, while the theorem itself is the risk bound displayed above.