---
type: definition
kind: procedure
summary: Adam with the second-moment average replaced by the running maximum of the past averages, which keeps the effective learning rate non-increasing.
axis: algorithm
source: "[[reddi2018convergence]]"
locator: "Algorithm 2"
review: draft
---

**AMSGrad** is the variant of [[Adam]] that normalizes by the running maximum of the second-moment average instead of the average itself. With $g_t$ the stochastic gradient at step $t$, it keeps the same first-moment average $\mu_t$ as [[Adam]] and the second-moment average $\nu_t$, and iterates

$$\hat\nu_t = \max(\hat\nu_{t-1}, \nu_t), \qquad \theta_t = \theta_{t-1} - \eta \, \frac{\mu_t / (1 - \beta_1^t)}{\sqrt{\hat\nu_t} + \xi},$$

so that the denominator never decreases: the effective learning rate of each coordinate is non-increasing, which the source shows is what [[Adam]] lacks and what makes its counterexamples work.

```quote
The key difference of AMSGrad with Adam is that it maintains the maximum of all $v_{t}$ until the present time step and uses this maximum value for normalizing the running average of the gradient instead of $v_{t}$ in Adam. By doing this, AMSGrad results in a non-increasing step size and avoids the pitfalls of Adam and RMSprop i.e., $\Gamma_{t}\succeq 0$ for all $t\in[T]$ even with constant $\beta_{2}$.
```

> [!notation]
> - $\hat\nu_t$ — the running maximum of the second-moment averages; the source writes it `$\hat{v}_{t}$`.

## Remarks

- The source proves that AMSGrad converges, with a data-dependent regret bound that grows like the square root of the number of steps in the worst case and is better than the bound of SGD when the gradients are sparse or small.
- The source writes the averages `m_t` and `v_t`, the maximum `\hat{v}_{t}` and the step size `\alpha`; this wiki writes $\mu_t$, $\nu_t$ and $\hat\nu_t$ as in [[Adam]] and declares $\hat\nu_t$ here.