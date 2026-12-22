---
type: assumption
summary: "Each step moves the parameters along the exact gradient of the objective, with the expectation over responses computed and not sampled, at a constant learning rate of at most 1/5."
axis: algorithm
source: "[[huang2026theory]]"
locator: "Section 2.1, Theorem 2.1"
review: draft
---

The parameters follow gradient ascent on the objective $\mathcal{J}$,

$$\theta_{t+1} = \theta_t + \eta\, \nabla_\theta \mathcal{J}(\theta_t), \qquad 0 < \eta \le \frac{1}{5},$$

at a constant learning rate $\eta$. The gradient is exact: its expectation over the responses of the policy is computed in full, so no response is sampled and there is no gradient noise.

```quote
Throughout this section, we use exact rather than estimated gradients to isolate the effect of coverage on the dynamics of policy optimization. [...] Initialize $\pi_{0}=\pi_{\mathsf{base}}$ and run the REINFORCE update in Eq. 6 with any regularization parameter $\eta\in(0,\infty]$ and any learning rate $0<\alpha\leq 1/5$.
```

> [!notation]
> - $\mathcal{J}$ — the objective that training maximizes, as a function of the parameters.

## Remarks

- The source calls the algorithm REINFORCE. [[REINFORCE]] as it is used estimates this gradient from sampled responses.
- With exact gradients a baseline makes no difference, because it changes the gradient by an expectation that is zero.
