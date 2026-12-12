---
type: definition
kind: procedure
family: rl-algorithm
summary: "A Go program that selects moves with a policy network and evaluates positions with a value network, both combined in a Monte Carlo tree search."
axis: algorithm
source: "[[silver2016mastering\t]]"
locator: "Abstract; Methods, 'Policy network: reinforcement learning'; Methods, 'Value network: regression'; Methods, 'Search algorithm'"
approach: model-based
on-policy: yes
value-function: yes
world-model: no
trust-region: none
baseline: critic
action-space: discrete
review: draft
---

**AlphaGo** is a program that plays [[Go]] by combining two deep [[Convolutional network (definition)|convolutional networks]] with a Monte Carlo tree search: a policy network $\mathbb{P}(a \mid s)$, which gives a probability to each legal move $a$ from a position $s$, and a value network $v$, which estimates the outcome of the game from a position $s$. The policy network is first trained by supervised learning to predict moves played by human experts, and is then improved by policy gradient reinforcement learning on games of self-play, in which its parameters $\theta$ are updated in the direction

$$\theta \leftarrow \theta + \eta\,\nabla_\theta \log \mathbb{P}(a \mid s)\,(\zeta - v(s)),$$

where $s$ is a position of a game, $a$ the move played there, $\zeta$ the outcome of the game from the perspective of the player to move at $s$, $+1$ for a win and $-1$ for a loss, $v(s)$ the value network used as a baseline, and $\eta$ the step size; the updates of the positions of a game are summed. The value network is trained by regression on positions of self-play to minimize $(\zeta - v(s))^2$. In the search, each edge $(s, a)$ of the tree stores an action value $Q(s, a)$, a visit count $N(s, a)$ and a prior probability $P(s, a)$; a simulation selects the move that maximizes $Q(s, a)$ plus a bonus that is proportional to $P(s, a)$ but decays with repeated visits, expands a leaf with the SL policy network's probabilities as its priors, evaluates the leaf as

$$V(s) = (1-\beta)\,v(s) + \beta\,\zeta,$$

where $\zeta$ is the outcome of a rollout from the leaf played with a fast rollout policy, and backs the value up the tree; after the search the program plays the most visited move at the root.

> [!notation]
> - $s$ — a board position, the state.
> - $a$ — an action: a legal move from the state.
> - $\zeta$ — the outcome of the game: $-1$ for a loss, $+1$ for a win.
> - $v$ — the value: the network's estimate of the game outcome from the state.
> - $Q(s, a)$ — the action value stored at the edge of the search tree for move $a$ in position $s$.
> - $N(s, a)$ — the visit count stored at that edge.
> - $P(s, a)$ — the prior probability stored at that edge.
> - $V(s)$ — the evaluation of a leaf $s$ of the search tree.
> - $\beta$ — the mixing parameter between the value network and the rollout in the evaluation of a leaf.

```quote
Here we introduce a new approach to computer Go that uses ‘value networks’ to evaluate board positions and ‘policy networks’ to select moves. These deep neural networks are trained by a novel combination of supervised learning from human expert games, and reinforcement learning from games of self-play. Without any lookahead search, the neural networks play Go at the level of state-of-the-art Monte Carlo tree search programs that simulate thousands of random games of self-play. We also introduce a new search algorithm that combines Monte Carlo simulation with value and policy networks.
```

## Remarks

- The source writes the policy network as `p_ρ(a|s)` and `p_σ(a|s)`, its parameters as `ρ` and `σ`, the value network as `v_θ(s)`, the outcome as `z`, and the mixing parameter of a leaf evaluation as `λ`; this note writes the policy as $\mathbb{P}(a \mid s)$, the parameters of the policy network as $\theta$, the outcome as $\zeta$, and the mixing parameter as $\beta$, because $\lambda$ is the wiki's strength of a penalty, and `z` is the outcome in [[AlphaZero]] and [[Go]], where a draw is $0$ and the source's game is scored without one.
- The entry records `approach: model-based` because the search plans with the rules of the game, which are given and not learned; the paper describes the program as a combination of deep neural networks and tree search and does not use the term.
- The reinforcement learning policy network is trained on games between the current policy and a randomly selected earlier iteration. The value network is trained on a fixed data set of positions, each from a separate game whose opening moves came from the supervised policy and one uniformly random move and whose remainder came from the reinforcement learning policy, which is how the paper generates diverse self-play positions. The value network is used as the baseline of the policy gradient on the second pass through the training pipeline; on the first pass the baseline is zero.
- The actions are the moves of [[Go]]: a stone on one of the $19 \times 19$ points of the board, or a pass, which is why the entry records `action-space: discrete` (Methods, "Policy network: classification"; Methods, "Value network: regression").
- The paper describes the version of AlphaGo that played Fan Hui in October 2015, and the numbers of its match version: a policy network of 13 layers with 192 filters, and 48 input feature planes.
