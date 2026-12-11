---
type: result
summary: Sign descent with decreasing step sizes reaches a stationary point of a smooth non-convex objective at the rate of gradient descent, provided each sign of the stochastic gradient is correct more often than not.
rigor: proved
kind: theorem
provenance: published
source: "[[safaryan2021stochastic]]"
locator: "Theorem 5"
assumes: ["[[Objective bounded below by its smallest value]]", "[[Coordinate-wise smooth training objective]]", "[[Success probability of the sign of the stochastic gradient]]"]
quantity: ["[[Rho-norm (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
review: draft
---

Let the training objective $\mathcal{L}$ be bounded below by $L_\star$, coordinate-wise smooth with constants $\kappa_i$, and let its stochastic gradient satisfy the [[Success probability of the sign of the stochastic gradient|success-probability bound]]. Run [[Sign descent (definition)|sign descent]] with step sizes

$$\eta_t = \frac{\eta_0}{\sqrt{t+1}} , \qquad \eta_0 > 0 .$$

Then for every number of steps $T \ge 1$,

$$\min_{0 \le t < T} \mathbb{E}\bigl[ \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert_{\rho} \bigr] \le \frac{\mathcal{L}(\theta_0) - L_\star}{\eta_0 \sqrt{T}} + \frac{3 \eta_0 p \bar\kappa}{2} \frac{\log T}{\sqrt{T}} ,$$

where the expectation is over the stochastic gradients and the norm is the [[Rho-norm (definition)|$\rho$-norm]]. With a constant step size $\eta_t = \eta$ the same analysis gives, for every $T \ge 1$,

$$\frac{1}{T} \sum_{t=0}^{T-1} \mathbb{E}\bigl[ \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert_{\rho} \bigr] \le \frac{\mathcal{L}(\theta_0) - L_\star}{\eta T} + \frac{\eta p \bar\kappa}{2} ,$$

which is convergence to a neighbourhood whose size is proportional to the step size and does not vanish as $T$ grows.

```quote
#### Theorem 5 (see B.5 ) .

Under the SPB assumption, single node signSGD (Algorithm 1) with Option 1 and with step sizes $\gamma_{k}=\gamma_{0}/\sqrt{k+1}$ converges as follows

$$\min\limits_{0\leq k<K}\mathbb{E}\|\nabla f(x_{k})\|_{\rho}\leq\frac{f(x_{0})-f^{\star}}{\gamma_{0}\sqrt{K}}+\frac{3\gamma_{0}d\bar{L}}{2}\frac{\log{K}}{\sqrt{K}}\;.$$

(7)

If $\gamma_{k}\equiv\gamma>0$, we get $\nicefrac{{1}}{{K}}$ convergence to a neighbourhood:

$$\frac{1}{K}\sum_{k=0}^{K-1}\mathbb{E}\|\nabla f(x_{k})\|_{\rho}\leq\frac{f(x_{0})-f^{\star}}{\gamma K}+\frac{\gamma d\bar{L}}{2}\;.$$

(8)
```

> [!notation]
> - $\eta_0$ — the initial step size of a decreasing step-size schedule.
> - $T$ — the number of steps of the run.
> - $\gamma_k$ — the step size of the source's signSGD; the statement writes it $\eta_t$.

## Proof

In the source, Appendix B.5. The argument follows one step of the algorithm: the coordinate-wise smoothness bounds the decrease of the objective by the gradient term minus the quadratic term of the step, and the success-probability bound controls the probability that the sign of a coordinate is wrong. Summing the resulting inequality over the steps gives the two rates, with the $\rho$-norm in place of the Euclidean norm.

## Remarks

- The source writes the parameters as `x_k`, the objective as `f`, its smallest value as `f^*`, the number of steps as `K`, the dimension as `d`, the step size as `\gamma_k` and the average smoothness constant as `\bar L`; this note writes $\theta_t$, $\mathcal{L}$, $L_\star$, $T$, $p$, $\eta_t$ and $\bar\kappa$, as the [[Notation]] does.
- The rate has the same dependence on the number of steps as the rate of stochastic gradient descent, but in a norm that depends on the success probabilities. When those probabilities are close to one half the weights $2\rho_i-1$ are small and the bound can be arbitrarily weak, which the source says is to be expected because the sign then carries little information (Section 5.1).
- The theorem does not assume that the stochastic gradient is unbiased, nor that its variance is bounded: the success-probability bound is its only condition on the noise. The source notes that this is weaker than the assumptions of the earlier analyses of signSGD, which used a mini-batch that grows with the number of steps (Section 5.1).
- The theorem is about an arbitrary differentiable objective with the stated smoothness. It names no model system or architecture, because neither enters the statement.
