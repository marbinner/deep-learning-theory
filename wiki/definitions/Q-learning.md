---
type: definition
kind: procedure
family: rl-algorithm
summary: "A model-free, value-based reinforcement learning algorithm that estimates the optimal action values from experience by moving each estimate towards the reward plus the discounted best value of the next state."
axis: algorithm
source: "[[Watkins and Dayan 1992]]"
locator: "Sections 1 and 2, Equations 1 and 2"
approach: value-based
on-policy: false
value-function: true
world-model: false
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Q-learning** is a model-free, value-based reinforcement learning algorithm: it estimates the optimal action values $Q^\star(s,a)$ of a finite Markov decision process from experience, without a model of the transitions or of the rewards, and improves the estimate after each transition by moving it a fraction $\eta$ of the way towards the reward plus the discounted best action value of the next state. With $s$ the state, $a$ the action taken, $s'$ the state that follows, $r$ the reward received, $\gamma \in (0,1)$ the discount factor, $\eta \in (0,1)$ the learning rate and $Q$ the estimate of the action value, the update after a transition $(s,a,r,s')$ is

$$Q(s,a) \leftarrow Q(s,a) + \eta \left( r + \gamma \max_{a'} Q(s',a') - Q(s,a) \right),$$

where the maximum is over the actions available in $s'$, and the policy that the estimate defines is greedy in it, $g(s) = \arg\max_a Q(s,a)$. The source proves that the estimate converges to $Q^\star$ with probability 1 under conditions on the rewards, the learning rates and the sampling of state and action pairs, with the action values held in a lookup table that has one entry for each state and action.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r$ — the reward received for a transition.
> - $\gamma$ — the discount factor of the return.
> - $Q$ — the action value: the expected discounted return from a state and an action.
> - $g$ — a policy: a rule that chooses an action at each state.

```quote
Q-learning (Watkins, 1989) is a form of model-free reinforcement learning. [...] Learning proceeds similarly to Sutton's (1984; 1988) method of temporal differences (TD): an agent tries an action at a particular state, and evaluates its consequences in terms of the immediate reward or penalty it receives and its estimate of the value of the state to which it is taken. By trying all actions in all states repeatedly, it learns which are best overall, judged by long-term discounted reward.
```

## Remarks

- The source writes the state as `x` and the state that follows it as `y`, the action as `a`, the reward as `r_n` and the learning factor as `α_n`; this note writes them $s$, $s'$, $a$, $r$ and $\eta$, which is the wiki's symbol for the learning rate. The source counts episodes by $n$ and writes the estimate after $n$ episodes as `Q_n`.
- The convergence theorem of Section 2 assumes bounded rewards, learning rates between 0 and 1 for each state and action whose sum diverges and whose squares sum to a finite value, and a sequence of episodes that tries every action in every state infinitely often. The paper says that the last condition is strong, and that under the stochastic conditions of the theorem no method could be guaranteed to find an optimal policy under weaker ones. The theorem is proved for a lookup-table representation, and the paper says that Watkins (1989) shows Q-learning may not converge correctly for other representations.
- `on-policy: false` records that the update takes the maximum over the actions of the next state instead of the action the behaviour policy would take there, while it is applied to the state and action that the agent took, and that the theorem asks only that every action be tried in every state infinitely often, so the episodes may come from any behaviour that does so. The source does not use the words on-policy and off-policy.
- `trust-region: none` and `baseline: none` record that the algorithm constrains no update to stay close to a previous policy and subtracts no baseline, because it updates action values rather than a policy gradient.
- `action-space: discrete` records that the agent chooses one from a finite collection of actions at every time step. The source notes that the set of available actions may differ from state to state and assumes that it does not, to simplify the notation.
