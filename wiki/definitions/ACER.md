---
type: definition
kind: procedure
family: rl-algorithm
aliases: ["Actor-critic with experience replay"]
summary: "An off-policy actor-critic that learns a stochastic policy and an action-value estimate from experience replay, with truncated importance weights and a trust region around a running average of past policies."
axis: algorithm
source: "[[wang2017sample]]"
locator: "Section 1, Section 3.2, Equation (9), Section 3.3, Section 5 and Appendix A"
built-from: "[[Retrace]]"
approach: actor-critic
on-policy: false
value-function: true
world-model: false
trust-region: constraint
baseline: critic
action-space: [discrete, continuous]
review: draft
---

**Actor-critic with experience replay** (ACER) is an off-policy actor-critic algorithm that trains a stochastic policy and an estimate of the action value from experience replay, corrects the resulting off-policy policy gradient with truncated importance weights and a bias-correction term, and keeps each policy step inside a trust region around a running average of past policies; it is the off-policy counterpart of [[Advantage actor-critic]], which learns from the policy it is currently following. With $s_t$ the state at step $t$, $a_t$ the action, $r_t$ the reward, $\gamma$ the discount factor, $\mu$ the behaviour policy that generated the stored transitions, $P_\theta(a \mid s)$ the probability that the policy with parameters $\theta$ takes action $a$ in state $s$, $\rho_t = P_\theta(a_t \mid s_t)/\mu(a_t \mid s_t)$ the importance weight of the transition, $\tilde\rho_t = \min\{c, \rho_t\}$ its truncation at the level $c$, and $Q_\psi$, $V_\psi$ the action-value and state-value estimates with parameters $\psi$, the policy parameters are updated along the gradient estimate

$$\hat g_t = \tilde\rho_t \nabla_\theta \log P_\theta(a_t \mid s_t)\,[\hat Q(s_t,a_t) - V_\psi(s_t)] + \mathbb{E}_{a \sim P_\theta}\left[\max\left\{0, \frac{\rho_t(a)-c}{\rho_t(a)}\right\} \nabla_\theta \log P_\theta(a \mid s_t)\,[Q_\psi(s_t,a) - V_\psi(s_t)]\right],$$

where $\rho_t(a) = P_\theta(a \mid s_t)/\mu(a \mid s_t)$ and $\hat Q$ is the Retrace return, computed recursively as $\hat Q(s_t,a_t) = r_t + \gamma\tilde\rho_{t+1}[\hat Q(s_{t+1},a_{t+1}) - Q_\psi(s_{t+1},a_{t+1})] + \gamma V_\psi(s_{t+1})$, while the critic is fitted to $\hat Q$ by squared error. The trust region is imposed on the statistics of the policy distribution that the network outputs rather than on $\theta$: the parameters $\bar\theta$ of an average policy network follow $\bar\theta \leftarrow \alpha\bar\theta + (1-\alpha)\theta$, and the gradient is projected onto the linearized constraint that the KL divergence of the average policy distribution from the policy distribution changes by at most $\delta$, after which the projection is back-propagated to $\theta$. ACER is given for discrete actions, where the policy is categorical and $V$ is the expectation of $Q$ under it, and for continuous actions, where a stochastic dueling network supplies a stochastic estimate of $Q$ and a consistent estimate of $V$.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r_t$ — the reward received at step $t$.
> - $\gamma$ — the discount factor of the return.
> - $\mu$ — the behaviour policy: the distribution over actions under which a stored transition was generated.
> - $P_\theta$ — the policy: $P_\theta(a \mid s)$ is the probability that the policy with parameters $\theta$ takes action $a$ in state $s$.
> - $Q$ — the action-value estimate: $Q_\psi(s,a)$ is the expected discounted return from state $s$ and action $a$, with parameters $\psi$.
> - $\hat Q$ — the Retrace estimate of the action value, computed from a stored trajectory.
> - $V$ — the estimate of the value of a state: the expected return from it under the policy.
> - $\psi$ — the parameters of the action-value and state-value estimates.
> - $\rho_t$ — the importance weight of the transition at step $t$, $\rho_t = P_\theta(a_t \mid s_t)/\mu(a_t \mid s_t)$; $\rho_t(a) = P_\theta(a \mid s_t)/\mu(a \mid s_t)$ is its value for an action $a$.
> - $c$ — the truncation level of the importance weights.
> - $\tilde\rho_t$ — the truncated importance weight, $\min\{c, \rho_t\}$.
> - $g_t$ — the policy gradient at step $t$; $\hat g_t$ is its estimate from a sampled trajectory.
> - $\alpha$ — the rate at which the average policy follows the policy.
> - $\delta$ — the bound on the change of the linearized KL divergence in the trust region step.

```quote
The design of stable, sample efficient actor critic methods that apply to both continuous and discrete action spaces has been a long-standing hurdle of reinforcement learning (RL). We believe this paper is the first to address this challenge successfully at scale. More specifically, we introduce an actor critic with experience replay (ACER) that nearly matches the state-of-the-art performance of deep $Q$-networks with prioritized replay on Atari, and substantially outperforms A3C in terms of sample efficiency on both Atari and continuous control domains.

ACER capitalizes on recent advances in deep neural networks, variance reduction techniques, the off-policy Retrace algorithm (Munos et al., 2016) and parallel training of RL agents (Mnih et al., 2016). Yet, crucially, its success hinges on innovations advanced in this paper: truncated importance sampling with bias correction, stochastic dueling network architectures, and efficient trust region policy optimization.
```

## Remarks

- The source writes the state as `x_t`, the policy as `π`, its parameters as `θ` and `θ_v`, the truncated importance weight as `\bar{\rho}_t` and the Retrace estimate as `Q^{ret}`; this note writes the state $s_t$, the policy probability $P_\theta(a \mid s)$, the critic parameters $\psi$, the truncated weight $\tilde\rho_t$ and the Retrace estimate $\hat Q$, because $\pi$ is the wiki's circle constant, $x$ is an input, $\theta$ is all parameters as one vector, and a bar marks an average.
- The trust region step has two stages: the projection is computed in the space of the statistics of the policy distribution and then back-propagated through the network, which avoids the Fisher-vector products that [[Trust region policy optimization]] computes for each update (Section 3.3, Equations (11)–(12)).
- The Atari algorithm alternates one on-policy update with a random number of off-policy updates from the replay memory, the replay ratio; in the continuous control experiments ACER is entirely off-policy (Section 4 and Section 6). Those experiments use a replay memory of up to 50,000 frames per thread, importance weight truncation $c=10$, trust region bound $\delta=1$ and average rate $\alpha=0.99$ on Atari, and $c=5$ and $\alpha=0.995$ on the continuous control tasks (Sections 4 and 6).
- For continuous actions the policy is a diagonal Gaussian with fixed diagonal covariance, the critic is a stochastic dueling network, and the importance weight is raised to the power one over the dimension of the action space (Section 5).
