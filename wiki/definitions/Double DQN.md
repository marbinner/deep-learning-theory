---
type: definition
kind: procedure
family: rl-algorithm
summary: "A variant of DQN that selects the next action with the online network but evaluates it with the target network, reducing the overestimation of action values."
axis: algorithm
source: "[[vanhasselt2016deep]]"
locator: "Section 'Double DQN'"
variant-of: "[[Deep Q-network]]"
approach: value-based
on-policy: no
value-function: yes
world-model: no
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Double DQN** is a [[Deep Q-network|deep Q-network]] (DQN) that changes the target of the Q-learning update: instead of taking the maximum of the target network's action values, it selects the action with the online network and evaluates that action with the target network. With $s_t$ the state at step $t$, $a_t$ the action taken, $r_{t+1}$ the reward received, $\gamma$ the discount factor, $\theta_t$ the parameters of the online network and $\theta'$ those of the target network, the target is

$$T_t = r_{t+1} + \gamma Q\left(s_{t+1}, \arg\max_a Q(s_{t+1}, a; \theta_t); \theta'\right),$$

and the parameters follow the update of [[Q-learning]],

$$\theta_{t+1} = \theta_t + \eta \left(T_t - Q(s_t, a_t; \theta_t)\right) \nabla_{\theta_t} Q(s_t, a_t; \theta_t),$$

where $Q(s, a; \theta)$ is the action value the network with parameters $\theta$ assigns to action $a$ in state $s$. As in DQN, the target network is a periodic copy of the online network and experience replay supplies the transitions; the only change is the target, in which the action selected by the online network is scored by the target network rather than by the maximum over that network's own values.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r_t$ — the reward received at step $t$.
> - $\gamma$ — the discount factor of the return.
> - $Q(s, a; \theta)$ — the action value: the expected discounted return after taking action $a$ in state $s$, estimated by the network with parameters $\theta$.
> - $T_t$ — the target of the update at step $t$.

```quote
The idea of Double Q-learning is to reduce overestimations by decomposing the max operation in the target into action selection and action evaluation. [...] We therefore propose to evaluate the greedy policy according to the online network, but using the target network to estimate its value. In reference to both Double Q-learning and DQN, we refer to the resulting algorithm as Double DQN. Its update is the same as for DQN, but replacing the target $Y^{\text{DQN}}_{t}$ with
```

## Remarks

- The source writes the target-network parameters as `\theta^{-}` and the second set of weights of Double Q-learning as `\theta^{\prime}`; this note writes the target-network parameters $\theta'$, the second object of the same kind, because the target network takes the place of the second value function.
- The source writes the scalar step size as `\alpha` and the target as `Y_{t}` with a superscript that names the algorithm; this note writes the learning rate $\eta$, the wiki's symbol, and the target $T_t$.
- Double DQN is perhaps the minimal possible change to DQN towards Double Q-learning: it introduces no additional network and no additional parameters, and leaves the update to the target network unchanged.