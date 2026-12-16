---
type: definition
kind: procedure
family: optimizer
summary: Adam with the second-moment estimate replaced by the largest one seen so far, the variant that keeps a non-increasing per-coordinate learning rate.
axis: algorithm
source: "[[reddi2018convergence]]"
locator: "Algorithm 2"
variant-of: "[[Adam]]"
review: draft
---

**AMSGrad** is an exponential-moving-average adaptive method that differs from [[Adam]] in one place: instead of dividing by the current second-moment estimate, it divides by the largest one seen so far. With $g_t$ the stochastic gradient at step $t$, the first-moment estimate $\mu_t = \beta_{1t}\mu_{t-1} + (1 - \beta_{1t}) g_t$ for a schedule $\{\beta_{1t}\}$ (taking $\beta_{1t} = \beta_1$ when it is constant), the second-moment estimate $\nu_t$ as in [[Adam]], and $\hat{\nu}_0 = 0$, it keeps

$$\hat{\nu}_t = \max(\hat{\nu}_{t-1}, \nu_t) ,$$

and updates by projecting the step back onto the feasible set $\mathcal{F}$ in the norm weighted by $\sqrt{\hat{\nu}_t}$,

$$\theta_{t+1} = \Pi_{\mathcal{F},\sqrt{\hat{\nu}_t}}\bigl(\theta_t - \eta_t \, \mu_t / \sqrt{\hat{\nu}_t}\bigr) ,$$

where the maximum, the square root and the division act on each coordinate, and $\Pi_{\mathcal{F},A}(y)$ is the projection of $y$ onto $\mathcal{F}$ in the norm $\lVert A^{1/2}(x - y) \rVert$,

$$\Pi_{\mathcal{F},A}(y) = \arg\min_{x \in \mathcal{F}} \lVert A^{1/2} (x - y) \rVert .$$

Because $\hat{\nu}_t$ never decreases, the per-coordinate learning rate of AMSGrad never increases — the source writes that the change of the inverse learning rate stays positive semi-definite, $\Gamma_t \succeq 0$ — while Adam's can be indefinite; the source shows that this violation can lead to Adam's failure on the counterexample of [[reddi2018convergence]].

> [!notation]
> - $\hat{\nu}_t$ — the largest second-moment estimate seen up to step $t$, per coordinate.
> - $\Pi_{\mathcal{F},A}(y)$ — the projection of $y$ onto $\mathcal{F}$ in the norm weighted by $A^{1/2}$, the projection operation as the source defines it.
> - $A$ — a positive-semidefinite matrix that weights the norm in which the projection is taken.
> - $\Gamma_t$ — the change of the inverse of the per-coordinate learning rate from one step to the next, as the source defines it; positive semi-definiteness of it is the monotonicity the convergence proofs need.
> - $\beta_{1t}$ — the first-moment decay rate at step $t$, a schedule the source allows to vary; it equals $\beta_1$ when constant.

```quote
The key difference of AMSGrad with Adam is that it maintains the maximum of all $v_{t}$ until the present time step and uses this maximum value for normalizing the running average of the gradient instead of $v_{t}$ in Adam. By doing this, AMSGrad results in a non-increasing step size and avoids the pitfalls of Adam and RMSprop i.e., $\Gamma_{t}\succeq 0$ for all $t\in[T]$ even with constant $\beta_{2}$.
```

## Remarks

- The source writes the running averages `m_t` and `v_t`, the maximum `\hat{v}_t` and the point `x_t`; the wiki writes $\mu_t$, $\nu_t$, $\hat{\nu}_t$ and $\theta_t$, as in [[Adam]].
- The proof of the regret bound of [[AMSGrad converges on online convex problems]] needs the first-moment decay rate to decrease over time, although the algorithm is run with it constant in practice.
- The variant is named for the "long-term memory" of past gradients its maximum keeps: the counterexamples of [[reddi2018convergence]] show that an exponential moving average that forgets past gradients too quickly can let the per-coordinate learning rate grow, and the maximum forbids that.