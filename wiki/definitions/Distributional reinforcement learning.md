---
type: definition
kind: procedure
family: rl-algorithm
summary: "An approach to reinforcement learning that learns the distribution of the random return rather than only its mean, the value, and applies Bellman's equation to the learning of approximate value distributions."
axis: algorithm
source: "[[bellemare2017distributional]]"
locator: "Sections 1, 3, 4 and 5"
approach: value-based
on-policy: no
value-function: yes
world-model: no
trust-region: none
baseline: none
action-space: [discrete]
review: draft
---

**Distributional reinforcement learning** is an approach to reinforcement learning that goes beyond the notion of value: the object it studies is the random return $Z$ whose expectation is the value, and the distribution of $Z$ is characterized by the distributional Bellman equation, which the source states as the interaction of three random variables — the reward, the next state-action and the return at it. The distributional Bellman operator of [[Q-learning]]-style policy evaluation that this equation defines,

$$\mathcal{T} Z(s,a) \overset{D}{=} r(s,a) + \gamma Z(S',a'), \qquad S' \sim P(\cdot \mid s,a), \quad a' \sim g(\cdot \mid S'),$$

sends a candidate value distribution to one whose return at the next state-action pair is shifted by the reward $r$ and scaled by the discount $\gamma$; the source assumes the three sources of randomness in the update — the reward, the transition and the next-state value distribution — are independent (Section 3.3). For a fixed policy it is a contraction in a maximal form of the Wasserstein metric (Lemma 3), while the distributional Bellman optimality operator of the control setting is not a contraction in any metric over distributions (Proposition 1). The source's algorithm applies Bellman's equation to the learning of approximate value distributions: a discrete distribution over fixed atoms, each sample Bellman update projected onto the atoms and the cross-entropy of the projected probabilities minimized — the categorical algorithm — evaluated inside a DQN agent on the Atari 2600 games of the [[Arcade Learning Environment]].

> [!notation]
> - $Z$ — the value distribution: the distribution of the random return of a state-action pair; $Z^g$ is the value distribution of the policy $g$.
> - $r$ — the reward: the reward received for a transition, which the source treats as a random variable and this note writes $r$.
> - $\gamma$ — the discount factor: the factor by which a return earned $\gamma$-fraction of the steps later is scaled.
> - $s$ — the state of the agent's environment; $S'$ is the next state the environment moves to.
> - $P$ — the transition kernel: the distribution of the next state $S'$ given the state $s$ and the action $a$.
> - $a$ — an action the agent takes; $a'$ is the next action, drawn from the policy $g$ at the next state.
> - $g$ — the policy: the distribution over actions the agent follows.
> - $\varepsilon$ — the exploration probability of the epsilon-greedy policy the source keeps for action selection.
> - $\overset{D}{=}$ — equality in distribution: the two sides are random variables with the same law.
> - $\mathcal{T}$ — the distributional Bellman operator: the operator of the update rule above, which the source writes $\mathcal{T}^{\pi}$ for the policy evaluation operator of the policy it writes $\pi$.

```quote
In this paper, we aim to go beyond the notion of value and argue in favour of a distributional perspective on reinforcement learning. Specifically, the main object of our study is the random return $Z$ whose expectation is the value $Q$. [...] The distributional Bellman equation states that the distribution of $Z$ is characterized by the interaction of three random variables: the reward $R$, the next state-action $(X^{\prime},A^{\prime})$, and its random return $Z(X^{\prime},A^{\prime})$. By analogy with the well-known case, we call this quantity the value distribution. [...] We then use the distributional perspective to design a new algorithm which applies Bellman's equation to the learning of approximate value distributions.
```

## Remarks

- The quote is from [[bellemare2017distributional]]: the first part is the introduction, the second part continues the abstract, with "[...]" for what is left out. The source writes the value as `Q`, the reward as `R`, the state as `x` (and the next state as `X'`), and the state space as `\mathcal{X}`; this note keeps `Z` and writes the state `s`, the reward `r`, the transition kernel `P`, and the policy `g`, as [[Cost of a sequential policy]] does, because `$\pi$` is the circle constant of this wiki, and reserves `Q` for the action value.
- What the operator contracts in matters: the source shows that for a fixed policy the distributional Bellman operator is a contraction in a maximal form of the Wasserstein metric (Lemma 3), and that the same operator is not a contraction in total variation distance, citing Chung & Sobel (1987), with similar results derivable for the Kullback–Leibler divergence and the Kolmogorov distance (Section 3.3.1).
- In the control setting the picture is weaker: the distributional Bellman optimality operator is not a contraction (Proposition 1), need not have a fixed point (Proposition 2), and a fixed point does not guarantee convergence (Proposition 3); the convergence the source proves is pointwise, to the set of nonstationary optimal value distributions (Theorem 1). Section 4 presents the categorical algorithm without referring to this instability; the source's Discussion believes the gradient-based categorical algorithm mitigates it, "by effectively averaging the different distributions" (Section 6.1, "Reduced chattering").
- This entry is the approach; its catalogue properties are filled from the source's own algorithm, the categorical algorithm run inside a DQN agent on the Atari 2600 games: value-based, learning a value distribution in place of the value function, no world model, no trust region, no baseline, and the action space the experiments use is discrete. The source does not say of its own algorithm whether it is on-policy; it follows the training regime of DQN, which it cites (Section 5), and the catalogue property is filled from what DQN is. The source leaves action selection on the full distribution as future work and keeps the $\varepsilon$-greedy policy over the expected action-values (Section 5).
- Variants of the approach: [[Quantile regression DQN|quantile regression]], which represents the value distribution by its quantiles and is the algorithm of [[dabney2017distributional]], and implicit quantile networks, its successor [[dabney2018implicit]] and the entry [[Implicit quantile networks]].
