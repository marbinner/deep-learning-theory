---
type: definition
kind: procedure
family: rl-algorithm
summary: "A policy-gradient method that maximizes a clipped probability-ratio surrogate objective over several epochs of minibatch updates on each batch of sampled trajectories."
aliases: [PPO]
axis: algorithm
source: "[[schulman2017proximal]]"
locator: "Section 3, Eq. (7)"
approach: actor-critic
on-policy: true
value-function: true
trust-region: clipping
baseline: critic
action-space: [discrete, continuous]
review: draft
---

**Proximal policy optimization** (PPO) is a family of policy-gradient methods that, each iteration, samples trajectories from the current policy and then maximizes a surrogate objective over several epochs of minibatch stochastic gradient ascent on that same data, rather than taking one gradient step per sample. With $\mathbb{P}_\theta(a \mid s)$ the probability that the policy with parameters $\theta$ takes action $a$ in state $s$, $\theta_{\mathrm{old}}$ the parameters before the update, $\varrho_t(\theta) = \mathbb{P}_\theta(a_t \mid s_t) / \mathbb{P}_{\theta_{\mathrm{old}}}(a_t \mid s_t)$ the probability ratio, $\hat A_t$ an estimate of the advantage of the action at step $t$ and $\varepsilon$ the width of the clipping interval, the clipped surrogate objective is

$$\mathcal{L}^{\mathrm{CLIP}}(\theta) = \hat{\mathbb{E}}_t\left[\min\left(\varrho_t(\theta)\,\hat A_t,\ \operatorname{clip}\left(\varrho_t(\theta),\, 1-\varepsilon,\, 1+\varepsilon\right)\hat A_t\right)\right],$$

where $\operatorname{clip}(\varrho, 1-\varepsilon, 1+\varepsilon)$ is $\varrho$ cut to that interval, and the minimum makes the objective a lower bound on the unclipped objective: a ratio that would improve the objective beyond the interval earns nothing more, while a ratio that would make it worse is counted in full. The paper's actor-critic version collects `T` timesteps from each of `N` parallel actors, estimates the advantages with a learned state-value function $V_\theta(s)$ and generalized advantage estimation or a finite-horizon estimator, and optimizes the objective for `K` epochs of minibatch SGD or Adam; with a shared network it combines the surrogate with a squared-error value loss, and may add an entropy bonus, as in Eq. (9) of the source.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $\varrho_t(\theta)$ — the probability ratio of the action at step $t$ under the current policy and under the policy before the update.
> - $\varepsilon$ — the width of the clipping interval around a ratio of one.
> - $\operatorname{clip}(\varrho, 1-\varepsilon, 1+\varepsilon)$ — the clipping operator: the ratio $\varrho$ cut to the interval, that is $\min(\max(\varrho, 1-\varepsilon), 1+\varepsilon)$.
> - $V$ — the estimate of the value of a state: the expected return from it under the policy.
> - $A$ — the advantage of an action in a state: its action value less the value of the state.

```quote
Finally, we take the minimum of the clipped and unclipped objective, so the final objective is a lower bound (i.e., a pessimistic bound) on the unclipped objective. With this scheme, we only ignore the change in probability ratio when it would make the objective improve, and we include it when it makes the objective worse.
```

## Remarks

- The source calls PPO a family of policy gradient methods (Abstract) and gives its complete algorithm as actor-critic style, with a learned state-value function and advantage estimates (Section 5, Algorithm 1).
- The source writes the policy as `π_θ`, the parameters before the update as `θ_old`, the probability ratio as `r_t(θ)`, the clipping width as `ϵ`, its objective as `L^CLIP`, the advantage estimate as `Â_t` and the state-value function as `V(s)`; this note writes the probability of an action as $\mathbb{P}_\theta(a \mid s)$ because $\pi$ is the wiki's circle constant, the probability ratio as $\varrho_t(\theta)$, the objective as $\mathcal{L}^{\mathrm{CLIP}}$ because $L$ is the depth, and the value function with its parameters.
- The source offers an alternative in which the probability ratio is not clipped but a penalty with coefficient `β` on the KL divergence $\operatorname{KL}[\mathbb{P}_{\theta_{\mathrm{old}}}(\cdot \mid s_t), \mathbb{P}_\theta(\cdot \mid s_t)]$ is subtracted, with `β` halved when the measured divergence falls below the target divided by $1.5$ and doubled when it exceeds the target times $1.5$ (Section 4, Eq. 8). It reports that this adaptive KL penalty performed worse than clipping in its experiments, and keeps it as an important baseline (Section 4; Table 1).
- The clipped objective equals the unclipped one to first order around the old parameters, where the ratio is one, and the two differ as the parameters move away (Section 3).
- The clipping width is $\varepsilon=0.2$ in the comparison to other algorithms (Section 6.2); Section 6.1 compares $\varepsilon=0.1$, $0.2$ and $0.3$ and finds $0.2$ the best (Table 1); and the Atari experiments use $\varepsilon=0.1$ times a factor annealed from one to zero (Table 5).