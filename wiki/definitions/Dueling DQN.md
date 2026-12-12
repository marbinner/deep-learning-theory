---
type: definition
kind: procedure
family: rl-algorithm
summary: "A deep Q-network whose action-value network has two streams, one estimating the state value and one the advantage of each action."
axis: algorithm
source: "[[wang2016dueling]]"
locator: "Section 3"
variant-of: "[[Deep Q-network]]"
built-from: "[[Dueling network]]"
approach: value-based
on-policy: no
value-function: yes
world-model: no
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Dueling DQN** is a deep $Q$-network whose action-value network is a [[Dueling network]]: the lower layers are shared, two streams estimate the value $V(s)$ of a state and the advantage $A(s,a)$ of each action, and an output module combines them into one estimate of the action value,

$$Q(s,a) = V(s) + A(s,a) - \frac{1}{|\mathcal{A}|}\sum_{a' \in \mathcal{A}} A(s,a'),$$

where $\mathcal{A}$ is the set of actions. This is the module that all the experiments of the source use; the source also gives a module that subtracts the largest advantage instead of the mean, and reports that a softmax version of it gave similar results. The network is trained as an ordinary $Q$-network by backpropagation on the squared temporal-difference error with a target network, with no extra supervision and no change to the algorithm, so that the dueling architecture replaces the single-stream network of the deep $Q$-network; in its Atari experiments the source trains the agent with the double $Q$-learning target and says that it can also be trained with SARSA.

```quote
To bring this insight to fruition, we design a single $Q$-network architecture, as illustrated in Figure 1, which we refer to as the dueling network. The lower layers of the dueling network are convolutional as in the original DQNs (Mnih et al., 2015). However, instead of following the convolutional layers with a single sequence of fully connected layers, we instead use two sequences (or streams) of fully connected layers. The streams are constructed such that they have they have the capability of providing separate estimates of the value and advantage functions. Finally, the two streams are combined to produce a single output $Q$ function. As in (Mnih et al., 2015), the output of the network is a set of $Q$ values, one for each action. Since the output of the dueling network is a $Q$ function, it can be trained with the many existing algorithms, such as DDQN and SARSA.
```

## Remarks

- The source presents the dueling network as a network architecture and not as an algorithm: it replaces the single-stream $Q$-network inside an existing algorithm and leaves the algorithm unchanged (Section 3). The catalogue files the agent under reinforcement learning algorithms, so this entry is the algorithm and [[Dueling network]] is the architecture it is built from.
- The source trains the network with the double $Q$-learning target of [[Double DQN]] in its Atari experiments (Section 4.2), so the agent it measures is a dueling double DQN; the source says that the network can also be trained with [[SARSA]] (Section 3).
- The source writes the parameters of the shared convolutional layers as `θ` and those of the value and advantage streams as `β` and `α`; this note writes the network's estimates as functions of the state and the action and leaves the parameters implicit.
- The source says that subtracting the mean loses the original semantics of the value and advantage estimates, because they are off-target by a constant, but increases the stability of the optimization, and that all its experiments use this module; subtracting the maximum instead keeps the value stream an estimate of the value of the state (Section 3).
- `trust-region: none` and `baseline: none` record that the algorithm has neither: it updates action values by the temporal-difference error of the deep $Q$-network and constrains no update to stay close to a previous policy, and it subtracts no baseline.
