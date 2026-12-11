---
type: definition
kind: object
family: rl-algorithm
aliases: [Dueling architecture, Dueling Q-network]
summary: "A Q-network with a shared feature module and two streams, one estimating the value of a state and one the advantage of each action, combined into a single action value."
axis: architecture
source: "[[wang2016dueling]]"
locator: "Section 3"
approach: value-based
value-function: yes
world-model: no
action-space: discrete
review: draft
---

**Dueling network** is a $Q$-network for model-free reinforcement learning whose lower layers are shared and which then splits into two streams, one that outputs an estimate $V(s)$ of the value of a state and one that outputs an estimate $A(s,a)$ of the advantage of each action, with an output module that combines the two into one estimate $Q(s,a)$ of the action value. With $\mathcal{A}$ the set of actions, the paper first lets the output module subtract the largest advantage, so that the advantage of the best action is zero and the value stream gives the action value of that action,

$$Q(s,a) = V(s) + A(s,a) - \max_{a' \in \mathcal{A}} A(s,a'),$$

and it calls the module that subtracts the mean advantage an alternative,

$$Q(s,a) = V(s) + A(s,a) - \frac{1}{|\mathcal{A}|} \sum_{a' \in \mathcal{A}} A(s,a'),$$

which all its experiments use. The network is trained as an ordinary $Q$-network by backpropagation on the squared temporal-difference error, and the two streams are learned without extra supervision; the paper trains it with double $Q$-learning (DDQN) in its Atari experiments and notes that it can be combined with other algorithms for $Q$-networks, such as SARSA.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $\mathcal{A}$ — the set of actions.
> - $V$ — the estimate of the value of a state: the expected return from it.
> - $A$ — the advantage of an action in a state: its action value less the value of the state.
> - $Q$ — the estimate of the action value: the expected return after taking an action in a state.

```quote
To bring this insight to fruition, we design a single $Q$-network architecture, as illustrated in Figure 1, which we refer to as the dueling network. The lower layers of the dueling network are convolutional as in the original DQNs (Mnih et al., 2015). However, instead of following the convolutional layers with a single sequence of fully connected layers, we instead use two sequences (or streams) of fully connected layers. The streams are constructed such that they have they have the capability of providing separate estimates of the value and advantage functions. Finally, the two streams are combined to produce a single output $Q$ function. As in (Mnih et al., 2015), the output of the network is a set of $Q$ values, one for each action.
```

## Remarks

- The paper presents the dueling network as a network architecture and not as an algorithm: it replaces the single-stream $Q$-network inside existing algorithms and leaves the algorithm unchanged, and the paper trains it with DDQN. The note is an entry of the family of reinforcement learning algorithms because that is where the catalogue files it, but its definition fixes the architecture of the network, which is why its `axis` is the architecture.
- The source writes the parameters of the shared convolutional layers as `θ` and those of the value and advantage streams as `β` and `α`; this note writes the network's estimates as functions of the state and the action and leaves the parameters implicit.
- The paper trains the network with the double $Q$-learning target in its Atari experiments, which is off-policy, and with [[Prioritized experience replay|prioritized experience replay]] in its final experiments; the policy-evaluation experiment instead uses the expected SARSA target, and the paper says that the architecture can also be trained with SARSA, which is on-policy.
- The paper says that subtracting the mean loses the original semantics of the value and advantage estimates, because they are off-target by a constant, but increases the stability of the optimization, and that all its experiments use this module; subtracting the maximum instead keeps the value stream an estimate of the value of the state.
