---
type: definition
kind: procedure
family: rl-algorithm
aliases: [DDPG, Deep DPG]
summary: "An off-policy actor-critic algorithm that learns a deterministic policy and an action-value function with deep networks, a replay buffer and target networks in continuous action spaces."
axis: algorithm
source: "[[lillicrap2016continuous]]"
locator: "Section 3, Algorithm 1"
approach: actor-critic
on-policy: false
value-function: true
world-model: false
trust-region: none
baseline: none
action-space: continuous
built-from: "[[Deep Q-network]]"
review: draft
---

**Deep deterministic policy gradient** (DDPG) is an off-policy actor-critic algorithm for continuous action spaces that learns a deterministic policy $\mu(s\mid\omega)$ and an action-value function $Q(s,a\mid\psi)$ together as deep networks. It takes the two devices of [[Deep Q-network|DQN]] that make a deep action-value function train, a replay buffer and separate target networks, and adds them to the deterministic policy gradient: transitions $(s_t,a_t,r_t,s_{t+1})$ are stored in the replay buffer, a minibatch of $N$ of them is sampled, and the critic is fitted to the target

$$z_i = r_i + \gamma\, Q'(s_{i+1}, \mu'(s_{i+1}\mid\omega')\mid\psi'),$$

by minimizing $\mathcal{L}(\psi)=\frac{1}{N}\sum_{i=1}^{N}\left(z_i-Q(s_i,a_i\mid\psi)\right)^2$, while the actor follows the deterministic policy gradient

$$\nabla_{\omega}J \approx \frac{1}{N}\sum_{i=1}^{N}\nabla_a Q(s,a\mid\psi)\big|_{s=s_i,\,a=\mu(s_i)}\,\nabla_{\omega}\mu(s\mid\omega)\big|_{s=s_i}.$$

The target networks $Q'$ and $\mu'$ do not copy the learned weights but track them slowly, $\omega' \leftarrow \tau\omega + (1-\tau)\omega'$ and the same for $\psi'$, with $\tau\ll 1$. Exploration is added to the deterministic policy as noise, $a_t=\mu(s_t\mid\omega)+\xi_t$, so that the transitions come from a behaviour policy while the learned policy stays deterministic.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r_t$ — the reward received at step $t$.
> - $\gamma$ — the discount factor of the return.
> - $\mu$ — the deterministic policy: a function from a state to an action.
> - $Q$ — the action-value function: the expected return after an action in a state and then following the policy.
> - $\omega$ — the parameters of the actor network.
> - $\psi$ — the parameters of the critic network.
> - $J$ — the expected return from the start distribution that the actor maximizes.
> - $N$ — the number of transitions in a minibatch.
> - $z_i$ — the target value of the critic for transition $i$ of the minibatch.
> - $\tau$ — the rate at which the target networks follow the learned networks.
> - $\xi_t$ — the exploration noise added to the action at step $t$.

```quote
Our contribution here is to provide modifications to DPG, inspired by the success of DQN, which allow it to use neural network function approximators to learn in large state and action spaces online. We refer to our algorithm as Deep DPG (DDPG, Algorithm 1).
```

## Remarks

- The source writes the policy as `μ`, its parameters as `θ^μ`, the critic as `Q` with parameters `θ^Q`, and the target networks as `Q'` and `μ'` with parameters `θ^Q'` and `θ^μ'`; this note writes the actor's parameters as $\omega$, the critic's as $\psi$ and the expected return as $J$, because $\theta$ is the wiki's symbol for all parameters as one vector.
- The source notes in its related work that DPG is the deterministic limit of the stochastic value gradient SVG(0), which also uses a Q-critic but learns a stochastic policy (Section 5); DDPG keeps DPG's actor update.
- The source adds [[Batch normalization (definition)|batch normalization]] to the state input and to the layers of both networks before the action input in the low-dimensional tasks (Section 3), and reports that both the target networks and batch normalization are necessary to perform well across all tasks (Section 4).
- The evaluations in the source use a replay buffer of $10^6$ transitions, [[Adam]] with learning rates $10^{-4}$ for the actor and $10^{-3}$ for the critic, weight decay of $10^{-2}$ on the critic, a discount factor $\gamma=0.99$, and a soft target update with $\tau=0.001$ (Section 7).