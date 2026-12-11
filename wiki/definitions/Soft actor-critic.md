---
type: definition
kind: procedure
family: rl-algorithm
aliases: [SAC]
summary: "An off-policy actor-critic algorithm for continuous actions that learns a stochastic policy by maximizing the expected reward plus the entropy of the policy."
axis: algorithm
source: "[[haarnoja2018soft]]"
locator: "Abstract"
approach: actor-critic
on-policy: false
value-function: true
world-model: false
trust-region: none
baseline: none
action-space: continuous
review: draft
---

**Soft actor-critic** (SAC) is an off-policy actor-critic algorithm for continuous action spaces that learns a stochastic policy $g_\zeta(a \mid s)$, two action-value networks $Q_{\omega_1}(s,a)$ and $Q_{\omega_2}(s,a)$ and a state value network $V_\psi(s)$ together, and maximizes the expected reward together with the entropy of the policy. With temperature $\alpha$ weighting the entropy and $\mathcal{M}$ the replay buffer of past transitions, the policy maximizes

$$J(g_\zeta)=\mathbb{E}_{s_t\sim\mathcal{M},\,a_t\sim g_\zeta(\cdot\mid s_t)}\left[\min\left\{Q_{\omega_1}(s_t,a_t),\,Q_{\omega_2}(s_t,a_t)\right\}-\alpha\log g_\zeta(a_t\mid s_t)\right],$$

the value network is fitted to the same quantity for actions drawn from the current policy, and each action-value network is fitted to the target $r(s_t,a_t)+\gamma\,\mathbb{E}_{s_{t+1}}\left[V_{\bar\psi}(s_{t+1})\right]$, where $\bar\psi$ is a target copy of the value parameters that follows $\psi$ by an exponential moving average. The policy is reparameterized as $a_t=u_\zeta(\varepsilon_t;s_t)$, with $\varepsilon_t$ drawn from a fixed noise distribution, so that its gradient passes through the action-value network; the algorithm alternates between collecting transitions with the current policy and taking gradient steps on minibatches drawn from the replay buffer.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r$ — the reward received on a transition.
> - $\gamma$ — the discount factor of the return.
> - $\alpha$ — the temperature: the weight of the entropy term against the reward.
> - $g_\zeta(a \mid s)$ — the stochastic policy: the density of an action in a state, with parameters $\zeta$.
> - $\zeta$ — the parameters of the policy network.
> - $\omega$ — the parameters of an action-value network; $\omega_1$ and $\omega_2$ are those of the two networks.
> - $Q_{\omega_i}(s,a)$ — an action value: the expected discounted return after taking an action in a state and then following the policy, with parameters $\omega_i$.
> - $V_\psi(s)$ — the soft state value: the expected action value plus the weighted entropy of the policy, with parameters $\psi$.
> - $\psi$ — the parameters of the state value network.
> - $\mathcal{M}$ — the replay buffer: the transitions that were collected and are sampled again.
> - $\varepsilon_t$ — the noise vector drawn at step $t$, from which the policy computes its action.
> - $u_\zeta(\varepsilon;s)$ — the reparameterized policy: the action computed from the noise $\varepsilon$ in the state $s$.
> - $J$ — the objective that the policy maximizes.

```quote
In this paper, we propose soft actor-critic, an off-policy actor-critic deep RL algorithm based on the maximum entropy reinforcement learning framework. In this framework, the actor aims to maximize expected reward while also maximizing entropy. That is, to succeed at the task while acting as randomly as possible.
```

## Remarks

- The source addresses policy learning in continuous action spaces (Section 3.1), stores transitions in a replay buffer and takes gradient steps on minibatches drawn from it, so the algorithm is off-policy (Section 4.2, Algorithm 1). It learns a state value and action values and no model of the environment, which the family records as `value-function: true` and `world-model: false`.
- Soft policy improvement projects the improved policy onto the policy class by minimizing its Kullback–Leibler divergence from the exponential of the action value, not from the previous policy (Equation 4); the practical policy objective is the same divergence, so no step is kept close to the previous policy by a trust region, and `trust-region` is `none`. The policy objective subtracts no baseline, so `baseline` is `none`.
- The source writes the policy as `π_φ`, the parameters of its two action-value functions as `θ_i`, those of the state value function as `ψ`, and the target value network as `ψ̄`; this note writes the policy as $g_\zeta$ and its parameters as $\zeta$ because $\pi$ is the wiki's circle constant, and the action-value parameters as $\omega_i$ because $\theta$ is the wiki's symbol for all trainable parameters as one vector. The source writes the reparameterization as `f_φ` and the replay buffer as `D`; this note writes the reparameterized policy as $u_\zeta$, because $f$ is the output of the model in the wiki's notation, and the replay buffer as $\mathcal{M}$.
- The source omits the temperature from Section 4 onward, because it can be subsumed into the reward by scaling the reward by $\alpha^{-1}$ (Section 3.2); this note writes it in the objective.
- The experiments use [[Adam]] with learning rate $3\cdot 10^{-4}$, discount factor $\gamma=0.99$, a replay buffer of $10^6$ transitions, two hidden layers of 256 units in every network, [[ReLU]] nonlinearities, minibatches of 256 transitions, and a target smoothing coefficient of 0.005 (Appendix D, Table 1).
