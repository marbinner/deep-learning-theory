---
type: definition
kind: procedure
family: optimizer
summary: Adam with the entrywise running maximum of the averages of the squared gradient in place of the current one, which makes the denominator of its step non-decreasing.
axis: algorithm
variant-of: "[[Adam]]"
source: "[[reddi2018convergence]]"
locator: "Section 4 and Algorithm 2"
order: first
adaptive: yes
momentum: moving-average
state-per-parameter: 3
update-geometry: preconditioned
review: draft
---

**AMSGrad** is [[Adam]] with the entrywise running maximum of the averages of the squared gradient in place of the current average, so that the denominator of the step in each coordinate never decreases. With $g_t$ the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], decay rates $\beta_{1t}$ and $\beta_2$, and $\mu_t$ and $\nu_t$ the averages of [[Adam]], it starts from $\mu_0 = \nu_0 = \hat\nu_0 = 0$ and iterates

$$\mu_t = \beta_{1t}\,\mu_{t-1} + (1 - \beta_{1t})\,g_t, \qquad \nu_t = \beta_2\,\nu_{t-1} + (1 - \beta_2)\,g_t^2, \qquad \hat\nu_t = \max(\hat\nu_{t-1}, \nu_t),$$

$$\theta_t = \theta_{t-1} - \eta_t\,\frac{\mu_t}{\sqrt{\hat\nu_t}},$$

where the square, the square root, the maximum and the division act on each coordinate, and the decay rate of the average of the gradient, $\beta_{1t}$, is allowed to decrease over the run and is typically constant in practice, as the source says.

> [!notation]
> - $\beta_{1t}$ — the decay rate of the average of the gradient at step $t$; at $\beta_{1t} = \beta_1$ it is the rate of [[Adam]].
> - $\hat\nu_t$ — the entrywise running maximum of the averages $\nu_1, \dots, \nu_t$ of the squared gradient; the source writes it `\hat{v}_t`.

```quote
AMSGrad uses a smaller learning rate in comparison to Adam and yet incorporates the intuition of slowly decaying the effect of past gradients on the learning rate as long as $\Gamma_{t}$ is positive semi-definite. Algorithm 2 presents the pseudocode for the algorithm. The key difference of AMSGrad with Adam is that it maintains the maximum of all $v_{t}$ until the present time step and uses this maximum value for normalizing the running average of the gradient instead of $v_{t}$ in Adam. By doing this, AMSGrad results in a non-increasing step size and avoids the pitfalls of Adam and RMSprop i.e., $\Gamma_{t}\succeq 0$ for all $t\in[T]$ even with constant $\beta_{2}$. Also, in Algorithm 2, one typically uses a constant $\beta_{1t}$ in practice (although, the proof requires a decreasing schedule for proving convergence of the algorithm).
```

## Remarks

- The source states the algorithm for an online convex problem with a feasible set, and projects each iterate back onto it with the projection of Algorithm 2, in the norm that weights coordinate $i$ by $\hat\nu_{t,i}^{1/4}$, the fourth root of its running maximum; the update above is the unconstrained case, in which the projection is the identity.
- The averages of the source are not bias-corrected: the source writes them without the divisions by $1 - \beta_{1t}^t$ and $1 - \beta_2^t$ that [[Adam]]'s note includes, and its footnote says that for simplicity it removes the debiasing step of the original Adam and that its arguments also apply to the debiased version.
- In a coordinate where $\nu_{t-1} > g_t^2 > 0$, the source contrasts the three methods: Adam increases the learning rate, AdaGrad decreases it, and AMSGrad neither increases nor decreases it.
- Algorithm 2 keeps three quantities of the size of the parameters, $\mu_t$, $\nu_t$ and $\hat\nu_t$; the source's introduction describes the new variants as having the same time and space requirements as the original Adam algorithm.
- Algorithm 2 has no constant in the denominator, where the note of [[Adam]] adds $\xi$; the source notes that the Adam update used in practice adds such a constant (Eq. (3)).
- The empirical study of Section 5 reports that AMSGrad performs similarly to or better than Adam on a synthetic one-dimensional convex problem, on logistic regression and a one-hidden-layer network on MNIST, and on Cifarnet on CIFAR-10.
- The source writes the step size as `α_t`, the averages of the gradient and of its square as `m_t` and `v_t`, the running maximum as `\hat{v}_t`, the decay rate of the gradient as `\beta_{1t}` and the objective at step $t$ as `f_t`.
