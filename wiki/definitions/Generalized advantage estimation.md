---
type: definition
kind: procedure
family: rl-algorithm
aliases: [GAE]
summary: "An exponentially weighted average of k-step estimates of the advantage, which reduces to a discounted sum of temporal-difference residuals of an approximate value function."
axis: algorithm
source: "[[schulman2016high]]"
locator: "Section 3, Equation 16"
approach: policy-gradient
on-policy: true
value-function: true
world-model: false
baseline: critic
review: draft
---

**Generalized advantage estimation** (GAE) is a procedure that estimates the advantage of an action in a state — whether the action is better or worse than the policy's default behaviour, and by how much — from a trajectory and an approximate value function, for use in place of the advantage in a policy-gradient estimate. With $V$ an approximate value function, $r_t$ the reward at step $t$, $\gamma\in[0,1]$ a discount factor and $\kappa\in[0,1]$ a second parameter, the temporal-difference residual is

$$\delta^V_t = r_t + \gamma V(s_{t+1}) - V(s_t),$$

and GAE is the exponentially weighted average of the $k$-step sums of these residuals, $\hat A_t^{(k)} = \delta^V_t + \gamma\delta^V_{t+1} + \dots + \gamma^{k-1}\delta^V_{t+k-1}$, with weights $(1-\kappa)\kappa^{k-1}$:

$$\hat A_t = (1-\kappa)\sum_{k=1}^{\infty}\kappa^{k-1}\hat A_t^{(k)} = \sum_{t'=t}^{\infty}(\gamma\kappa)^{t'-t}\delta^V_{t'}.$$

At $\kappa=0$ the estimator is the one-step residual $\delta^V_t$, which is unbiased for the discounted policy gradient only when $V$ is the true discounted value function; at $\kappa=1$ it is the empirical return minus $V(s_t)$, which is unbiased for that gradient whatever the accuracy of $V$ but has higher variance; and intermediate values trade bias for variance.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r_t$ — the reward received at step $t$.
> - $\gamma$ — the discount factor of the return.
> - $\kappa$ — the trace-decay parameter, which weights the exponential average and which the source writes `λ`.
> - $V$ — the estimate of the value of a state: the expected return from it under the policy.
> - $\delta^V_t$ — the temporal-difference residual of the value estimate at step $t$.
> - $\hat A_t$ — the estimate of the advantage of the action $a_t$ in the state $s_t$.

```quote
The generalized advantage estimator $\mathrm{GAE(\gamma,\lambda)}$ is defined as the exponentially-weighted average of these $k$-step estimators:

$\displaystyle\hat{A}^{\mathrm{GAE(\gamma,\lambda)}}_{t}$
$\displaystyle\vcentcolon=(1-\lambda)\left(\hat{A}_{t}^{(1)}+\lambda\hat{A}_{t}^{(2)}+\lambda^{2}\hat{A}_{t}^{(3)}+\dots\right)$

$\displaystyle=(1-\lambda)\left(\delta^{V}_{t}+\lambda(\delta^{V}_{t}+\gamma\delta^{V}_{t+1})+\lambda^{2}(\delta^{V}_{t}+\gamma\delta^{V}_{t+1}+\gamma^{2}\delta^{V}_{t+2})+\dots\right)$

$\displaystyle=(1-\lambda)(\delta^{V}_{t}(1+\lambda+\lambda^{2}+\dots)+\gamma\delta^{V}_{t+1}(\lambda+\lambda^{2}+\lambda^{3}+\dots)$

$\displaystyle\ \ \ \ \ \ \ \ \ \ \ +\gamma^{2}\delta^{V}_{t+2}(\lambda^{2}+\lambda^{3}+\lambda^{4}+\dots)+\dots)$

$\displaystyle=(1-\lambda)\left(\delta^{V}_{t}\left(\frac{1}{1-\lambda}\right)+\gamma\delta^{V}_{t+1}\left(\frac{\lambda}{1-\lambda}\right)+\gamma^{2}\delta^{V}_{t+2}\left(\frac{\lambda^{2}}{1-\lambda}\right)+\dots\right)$

$\displaystyle=\sum_{l=0}^{\infty}(\gamma\lambda)^{l}\delta^{V}_{t+l}$

(16)
```

## Remarks

- The source writes the policy as `π` and the probability of an action under it as `π_θ(a_t | s_t)`; this note does not write the policy, because $\pi$ is the wiki's circle constant. It writes the source's `λ` as $\kappa$, because $\lambda$ is the strength of a penalty in the wiki's notation, and it keeps the source's `V` and `δ` as $V$ and $\delta^V$.
- The source states no action space the estimator serves and no trust region of its own: the estimator is defined for any policy gradient (Equation 9), the experiments are on continuous control tasks, and the algorithm of Section 6.1 optimizes the policy by [[Trust region policy optimization]], whose update solves a constrained problem; the properties `action-space` and `trust-region` are therefore left empty, recording what the source states and nothing more.
- The estimator is defined for an undiscounted objective, in which the discount is an algorithm parameter that trades bias against variance and is no part of the problem; the source notes that a discounted problem can be handled as an instance of the undiscounted one by absorbing the discount factor into the reward (Section 2).
- The source fits the value function within a trust region whose constraint bounds the average squared change of the value function's predictions, scaled by the mean squared error of the old value function on the batch (Equation 29), and says that this is equivalent to bounding the average KL divergence between the two value functions taken as conditional Gaussians of that variance; it solves the problem by conjugate gradients on the equivalent quadratic program in the parameters, whose constraint bounds the change in the parameters under the Gauss–Newton matrix (Equation 30) (Section 5). It says that generalized advantage estimation can be used with a variety of policy-gradient methods, while its own experiments perform the policy updates with [[Trust region policy optimization]] (Section 6.1).
