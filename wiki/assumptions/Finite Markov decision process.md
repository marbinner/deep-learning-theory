---
type: assumption
summary: "The environment is a finite Markov decision process without a reward: finite states and actions, at least two actions, every state reachable, and rewards of finite mean."
axis: data
source: "[[skalse2022defining]]"
locator: "Section 4.1"
review: draft
---

The environment is a finite Markov decision process without a reward. The set of states and the set of actions are finite, there are at least two actions, every state is reachable from the initial state distribution, and the reward of a transition has finite mean for every state and action. The discount factor lies in the closed interval from zero to one.

```quote
which is a tuple $(S,A,T,I,\mathcal{R},\gamma)$ where $S$ is a set of states, $A$ is a set of actions, $T:S\times A\rightarrow\Delta(S)$ is a transition function, $I\in\Delta(S)$ is an initial state distribution, [...] and $\gamma\in[0,1]$ is the discount factor. [...] In this paper, we assume that $S$ and $A$ are finite, that $|A|>1$, that all states are reachable, and that $\mathcal{R}(s,a,s^{\prime})$ has finite mean for all $s,a,s^{\prime}$.
```

## Remarks

- The source calls the environment a Markov decision process without reward, written `MDP\setminus\mathcal{R}`: the transition function and the initial distribution are fixed, and every reward function is a function of the state and the action alone, after marginalizing over the next state (Section 4.1).
- The condition fixes the environment and says nothing about the policy set, which is a condition of its own; see [[All stationary policies]].
