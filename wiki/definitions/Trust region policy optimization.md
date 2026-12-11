---
type: definition
kind: procedure
family: rl-algorithm
summary: "A policy-gradient algorithm that updates the policy by maximizing a surrogate objective subject to a bound on the average KL divergence between the new and the old policy, solved by conjugate gradients and a line search."
axis: algorithm
source: "[[schulman2015trust]]"
locator: "Section 5, Equation 13"
approach: policy-gradient
on-policy: true
value-function: false
world-model: false
trust-region: constraint
baseline: none
action-space: [discrete, continuous]
review: draft
---

**Trust region policy optimization** (TRPO) is an on-policy policy-iteration algorithm that updates the policy by maximizing a local approximation to its expected return subject to a bound on the average KL divergence between the new policy and the old one. With $\mathbb{P}_\theta(a \mid s)$ the probability that the policy with parameters $\theta$ takes action $a$ in state $s$, $A(s,a)$ the advantage of the action $a$ in the state $s$ under the old policy, $\rho_\theta$ the discounted visitation frequency of the state $s$ under the policy with parameters $\theta$, and $\delta$ the bound on the average KL divergence, one update solves

$$\operatorname{arg\,max}_{\theta'} \sum_{s} \rho_{\theta}(s) \sum_{a} \mathbb{P}_{\theta'}(a \mid s)\, A(s,a)
\qquad \text{subject to} \qquad
\sum_{s} \rho_{\theta}(s)\, \operatorname{KL}\bigl(\mathbb{P}_{\theta}(\cdot \mid s)\,\Vert\,\mathbb{P}_{\theta'}(\cdot \mid s)\bigr) \le \delta,$$

and the bound on the *maximum* KL divergence of the improvement guarantee, $\max_s \operatorname{KL}(\mathbb{P}_\theta(\cdot \mid s) \Vert \mathbb{P}_{\theta'}(\cdot \mid s)) \le \delta$, is replaced by this average because constraining the divergence at every state is impractical to solve. The advantage values and the two sums are estimated by simulation along trajectories of the old policy, by one of two sampling schemes: *single path*, which uses the trajectories of a policy gradient, and *vine*, which rolls out several actions from a chosen set of states. The problem is solved approximately by a search direction $\Delta\theta$ from a linear approximation to the objective and a quadratic approximation to the constraint, $\Delta\theta \approx F^{-1} g$, where $F$ is the Fisher information matrix and $g$ the gradient of the objective, found by conjugate gradients without forming $F$, and a line search along $\Delta\theta$ that shrinks its length until the constraint holds and the objective improves.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $A(s,a)$ — the advantage of an action in a state: its action value less the value of the state, under the old policy.
> - $\rho_\theta$ — the discounted visitation frequency of a state under the policy with parameters $\theta$: the sum over time of the probability of being in the state, discounted.
> - $\delta$ — the bound on the average KL divergence between the new and the old policy, the size of the trust region.
> - $F$ — the Fisher information matrix: the Hessian of the KL divergence between the old and the new policy, with respect to the parameters of the new one.
> - $g$ — the gradient of the surrogate objective with respect to the parameters of the new policy.
> - $\Delta\theta$ — the search direction in the parameter space: a step from the old parameters $\theta$ to the new ones; the source writes it `s`, but $s$ is a state here.
> - $Q$ — the action value: the expected return after taking an action in a state, under the old policy.

```quote
While it is motivated by the theory, this problem is impractical to solve due to the large number of constraints. [...] We therefore propose solving the following optimization problem to generate a policy update:

$\displaystyle\operatorname*{maximize}_{\theta}L_{\theta_{\mathrm{old}}}(\theta)$

(12)

$\displaystyle\text{\ \ subject to }{\overline{D}_{\rm KL}^{\rho_{\theta_{\mathrm{old}}}}}(\theta_{\mathrm{old}},\theta)\leq\delta.$
```

## Remarks

- The source writes the policy as `π`, its parameters as `θ` and `θ_old`, the average KL divergence as `D̄_KL` and the objective as `L`; this note writes the probability of an action under the policy as $\mathbb{P}_\theta(a \mid s)$, because $\pi$ is the wiki's circle constant, and keeps `θ` for the parameters, which the wiki also uses.
- The source estimates the advantage from Monte Carlo rollouts and writes the objective through the $Q$-values instead, which changes it only by a constant (Section 5); it does not fit a learned value function or a baseline, so the `value-function` and `baseline` properties are `false` and `none`. The later work that pairs a trust-region policy update with a fitted value function and an advantage estimator is [[Generalized advantage estimation]].
- The source proves a monotonic-improvement bound for the update that maximizes the surrogate objective with a penalty on the *maximum* KL divergence, and gives the practical algorithm above as an approximation to it: a hard constraint in place of a penalty, because the penalty coefficient of the theory makes the steps prohibitively small, and the average in place of the maximum KL divergence, because the maximum is impractical to constrain at every state (Sections 3, 4 and 6). The guarantee is for the exact objective and constraint with exact advantage values.
- The Fisher information matrix is computed analytically as the Hessian of the KL divergence rather than as the covariance of the gradients; the conjugate-gradient solve takes $10$ iterations, and its Fisher-vector products are computed on $10\%$ of the data, so that the step is only slightly more expensive than one gradient (Section 6, Appendix C).
- The action space is discrete and continuous: the experiments use a diagonal Gaussian policy for the continuous control tasks and a factored categorical policy for the discrete Atari actions (Appendix D). The `action-space` property names both, as the source does.
- The source calls the algorithm "similar to natural policy gradient methods" and shows that the natural policy gradient is the special case of the same update with a linear approximation to the objective and a quadratic one to the constraint, with the step size treated as a parameter rather than the constraint enforced (Section 7).