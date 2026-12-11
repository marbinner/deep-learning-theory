---
type: definition
kind: procedure
family: rl-algorithm
aliases: [ExIt]
summary: "A reinforcement learning algorithm that alternates sampling states by self-play, training a network to imitate a tree-search expert on them, and rebuilding the expert from the network."
axis: algorithm
source: "[[anthony2017thinking]]"
locator: "Section 3, Algorithm 1"
approach: model-based
on-policy: yes
value-function: yes
world-model: no
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Expert iteration** (ExIt) is a reinforcement learning procedure that separates planning from generalisation: a tree search plans, a deep neural network, the apprentice, is trained to imitate those plans, and the new apprentice is then used to strengthen the search. At iteration $i$ it samples a set $\mathcal{S}_i$ of states by self-play of the apprentice $\hat{\mathbf{p}}_{i-1}$, records at each of them the target that the expert $\mathbf{p}^\star_{i-1}$ gives — its action, or the distribution over actions that its search visits — and so forms the dataset

$$\mathcal{T}_i = \{(s, \mathbf{p}^\star_{i-1}(\cdot \mid s)) : s \in \mathcal{S}_i\},$$

trains the new apprentice $\hat{\mathbf{p}}_i$ on $\mathcal{T}_i$, and rebuilds the expert $\mathbf{p}^\star_i$ from $\hat{\mathbf{p}}_i$ by tree search, which uses the apprentice to direct the search towards promising moves, or to estimate the value of the states that it reaches, or both.

> [!notation]
> - $\mathbf{p}$ — a policy: a distribution over the actions available in a state.
> - $s$ — a state of the environment.
> - $\mathcal{S}_i$ — the set of states sampled by self-play at iteration $i$.
> - $\mathcal{T}_i$ — the dataset of state–target pairs of iteration $i$.

```quote
At each iteration $i$, the algorithm proceeds as follows: we create a set $\mathcal{S}_{i}$ of game states by self play of the apprentice $\hat{\pi}_{i-1}$. In each of these states, we use our expert to calculate an Imitation Learning target at $s$ (e.g. the expert’s action $\pi^{*}_{i-1}(a|s)$); the state-target pairs (e.g. $(s,\pi^{*}_{i-1}(a|s))$) form our dataset $\mathcal{D}_{i}$ . We train a new apprentice $\hat{\pi}_{i}$ on $\mathcal{D}_{i}$ (Imitation Learning). Then, we use our new apprentice to update our expert $\pi^{*}_{i}=\pi^{*}(a|s;\hat{\pi}_{i})$ (expert improvement).
```

## Remarks

- The source writes the expert policy as `π*`, the apprentice policy as `\hat{π}`, the set of sampled states as `S_i` and the dataset as `D_i`; this note writes the two policies $\mathbf{p}^\star_i$ and $\hat{\mathbf{p}}_i$ because $\pi$ is the wiki's circle constant, and the dataset $\mathcal{T}_i$ because $\mathcal{D}$ is the wiki's data distribution.
- Algorithm 1 itself learns a policy only; Section 5.2 adds a value network, trained on the game outcome, which estimates the value of the leaves of the search, so that the combined apprentice learns a policy and a value, and the source reports ExIt with and without it.
- The expert improvement may use the apprentice policy, a value network, or both, and the source's online form aggregates the datasets of all iterations, $\mathcal{T} = \cup_{j \le i} \mathcal{T}_j$; without the expert improvement step, online ExIt is DAgger (Section 3.3).
- The source calls the target that matches the distribution over the actions that the search visits the tree-policy target, and the target that matches the single action that it chooses the chosen-action target (Section 4.2).
