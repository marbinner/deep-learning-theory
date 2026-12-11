---
type: definition
kind: procedure
family: rl-algorithm
aliases: [Importance Weighted Actor-Learner Architecture]
summary: "A distributed actor-learner architecture for deep reinforcement learning, whose learner updates the policy off-policy from the trajectories of lagging actors with the V-trace correction."
axis: algorithm
source: "[[espeholt2018impala]]"
locator: "Sections 3 and 4 (Eq. 1, Section 4.2)"
approach: actor-critic
on-policy: false
value-function: true
world-model: false
trust-region: none
baseline: critic
action-space: discrete
review: draft
---

**IMPALA** (importance weighted actor-learner architecture) is a distributed actor-critic procedure for deep reinforcement learning. A set of actors each run a local copy $\mu$ of the policy for $T$ steps in an environment and send the resulting trajectory, with the probabilities $\mu(a_t \mid s_t)$ of the actions taken, to one or more learners; the learner updates the target policy $\mathbb{P}_\omega$ and the value $V_\theta$ on batches of such trajectories. Because the actors can lag several updates behind the learner, the learner's data are off-policy, and IMPALA corrects for the lag with V-trace. For a trajectory of $T$ steps starting at step $t$, the target for the value at step $t$ is

$$v_t = V_\theta(s_t) + \sum_{k=t}^{t+T-1} \gamma^{k-t} \Big(\prod_{i=t}^{k-1} c_i\Big) \delta_k V,$$

where $\delta_k V = \rho_k\big(r_k + \gamma V_\theta(s_{k+1}) - V_\theta(s_k)\big)$ is the temporal-difference error of the value at step $k$, and $\rho_k = \min\big(\bar\rho, \mathbb{P}_\omega(a_k \mid s_k) / \mu(a_k \mid s_k)\big)$ and $c_i = \min\big(\bar c, \mathbb{P}_\omega(a_i \mid s_i) / \mu(a_i \mid s_i)\big)$ are truncated importance weights, with $\bar\rho \ge \bar c$. The value parameters are updated in the direction of $\big(v_t - V_\theta(s_t)\big)\nabla_\theta V_\theta(s_t)$, and the policy parameters in the direction of

$$\rho_t \nabla_\omega \log \mathbb{P}_\omega(a_t \mid s_t)\big(r_t + \gamma v_{t+1} - V_\theta(s_t)\big).$$

> [!notation]
> - $s$ — a state of the environment; $s_t$ is the state at step $t$.
> - $a$ — an action of the environment; $a_t$ is the action taken at step $t$.
> - $r_t$ — the reward received at step $t$.
> - $\gamma$ — the discount factor of the return.
> - $T$ — the number of steps in a trajectory.
> - $\mu$ — the behaviour policy: the policy of the actor that generated a trajectory.
> - $\omega$ — the parameters of the target policy, whose probability of an action $a$ in a state $s$ is $\mathbb{P}_\omega(a \mid s)$.
> - $V_\theta$ — the estimate of the value of a state, with parameters $\theta$.
> - $v_t$ — the V-trace target for the value of the state at step $t$.
> - $\delta$ — the temporal-difference error of the value at a step.
> - $\rho_t$ — the truncated importance weight of step $t$: the ratio of the target policy's probability of the action to the behaviour policy's, truncated at $\bar\rho$.
> - $c_t$ — the trace weight of step $t$: the same ratio, truncated at $\bar c$.
> - $\bar\rho$ — the truncation level of the importance weight $\rho_t$.
> - $\bar c$ — the truncation level of the trace weight $c_t$.

```quote
IMPALA (Figure 1) uses an actor-critic setup to learn a policy $\pi$ and a baseline function $V^{\pi}$. The process of generating experiences is decoupled from learning the parameters of $\pi$ and $V^{\pi}$. The architecture consists of a set of actors, repeatedly generating trajectories of experience, and one or more learners that use the experiences sent from actors to learn $\pi$ off-policy. At the beginning of each trajectory, an actor updates its own local policy $\mu$ to the latest learner policy $\pi$ and runs it for $n$ steps in its environment. [...] However, the learner policy $\pi$ is potentially several updates ahead of the actor’s policy $\mu$ at the time of update, therefore there is a policy-lag between the actors and learner(s). V-trace corrects for this lag to achieve extremely high data throughput while maintaining data efficiency.
```

## Remarks

- The source writes the target policy as `π`, the behaviour policy as `μ`, the state as `x_t`, the number of steps as `n`, the truncation levels as `ρ̄` and `c̄`, and the value as `V`; this note writes the state as $s_t$, because $x$ is the wiki's symbol for an input, the number of steps as $T$, because $n$ is the wiki's symbol for the number of samples, and the target policy's probability as $\mathbb{P}_\omega$, because $\pi$ is the wiki's circle constant.
- In the source the V-trace target is stated for a trajectory from step $s$ to step $s+n$, with the running step written $t$; this note writes the start of the sum as $t$ and the running step as $k$, and the length of the trajectory as $T$.
- The source updates the value parameters by gradient descent on the squared loss to the V-trace target and may add an entropy bonus to the policy update to prevent premature convergence; when it is added, the overall update sums the value gradient, the policy gradient and the entropy gradient with coefficients that are hyperparameters of the algorithm.
- All experiments in the source use discrete action sets: the nine-action [[DeepMind Lab]] set (Table D.2) for the DeepMind Lab tasks, the full 18-action Atari set for the multi-task Atari agent, and game-specific action sets for the Atari experts.