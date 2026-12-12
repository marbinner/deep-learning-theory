---
type: definition
kind: procedure
family: rl-algorithm
summary: "A policy-gradient method that preconditions the gradient of the average reward by the inverse Fisher information matrix of the policy, using the direction the paper calls the steepest descent direction of the average reward."
axis: algorithm
source: "[[kakadeNatural]]"
locator: "Section 2, Equations (2)-(4)"
approach: policy-gradient
on-policy: true
value-function: true
world-model: false
trust-region: constraint
baseline: none
action-space: [discrete, continuous]
review: draft
---

**Natural policy gradient** (NPG) is the [[natural gradient descent|natural gradient]] of the average reward of a policy ([[kakadeNatural]]): it preconditions the policy gradient by the inverse of the [[Fisher information matrix]] of the policy, averaged over the stationary distribution of the states, so that the step is the direction that the paper calls the steepest descent direction of the average reward, $F(\theta)^{-1}\nabla_\theta \mathcal{J}(\theta)$, under the Fisher metric rather than in the Euclidean space of the parameters; the paper's update adds this direction to the parameters, so it increases the average reward. The per-state Fisher matrix is invariant to the parameterization, up to a scale, but the averaged metric is not: the weighting by the stationary distribution makes it depend on the parameters of the MDP's transition model, and the same weighting makes it not invariant under a rescaling of the parameters (the general natural-gradient construction is [[bottou2018optimization]], Section 6.4). With $\mathbb{P}_\theta(a \mid s)$ the probability that the policy with parameters $\theta$ takes action $a$ in state $s$, $\mathcal{J}(\theta)$ the average reward of the policy, $F(\theta)$ its Fisher information matrix and $\eta > 0$ a step size, the parameters follow

$$\theta_{t+1} = \theta_t + \eta\, F(\theta_t)^{-1} \nabla_\theta \mathcal{J}(\theta_t).$$

The source shows that this direction is the weight vector of the linear compatible function approximator to the action value that minimizes its squared error, so that an actor-critic which fits such an approximator takes the natural-gradient step.

```quote
However, this ad hoc choice of a metric is not necessarily appropriate. As suggested by Amari [1], it is better to define a metric based not on the choice of coordinates but rather on the manifold (ie the surface) that these coordinates parameterize. This metric defines the natural gradient. [...] Since the average reward is defined on a set of these distributions, the straightforward choice we make for the metric is: [...] where the expectation is with respect to the stationary distribution of $\pi_\theta$. [...] The steepest descent direction this gives is: [...]
```

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $\mathcal{J}(\theta)$ — the average reward of the policy with parameters $\theta$: the objective that the natural policy gradient maximizes.

## Remarks

- The source writes the average reward as `η(θ)`, the step size as `α`, the policy as `π(a; s, θ)` and the Fisher matrix as `F(θ)`; this note writes the objective as $\mathcal{J}(\theta)$ because $\eta$ is the learning rate of the wiki and the policy as $\mathbb{P}_\theta(a \mid s)$ because $\pi$ is the circle constant, and the step size as $\eta$.
- The source defines the step by a constraint on the squared length of the change of the parameters under the Fisher metric (Section 2); it writes no bound on the Kullback–Leibler divergence.
- The source's Theorem 1 shows that the natural gradient is the weight vector of the linear compatible function approximator to the action value that minimizes its squared error; Theorem 2 shows that for an exponential-family policy a sufficiently large natural-gradient step selects the greedy action, and Theorem 3 shows that the first-order change of a general policy is toward the action of highest approximated value.
- The formal MDP of the source has a finite action set; the linear quadratic regulator experiment uses a continuous control signal (Section 2 and Section 5).
- The experiments use a one-dimensional linear quadratic regulator, a two-state MDP and Tetris; the Fisher matrix is kept invertible by adding about $10^{-3}$ times the identity matrix to it (Section 5).
