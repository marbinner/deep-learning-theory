---
type: definition
kind: procedure
family: rl-algorithm
summary: "A reinforcement learning algorithm that trains one neural network to predict move probabilities and the game outcome by self-play, and plays by a Monte Carlo tree search it guides with the rules of the game."
axis: algorithm
source: "[[silver2017mastering]]"
locator: "Main text; Equation (1)"
approach: model-based
on-policy: yes
value-function: yes
world-model: no
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**AlphaZero** is a reinforcement learning algorithm that plays a game by a deep neural network $(\mathbf{p}, v) = f_\theta(s)$ and a Monte Carlo tree search it guides. From a board position $s$ the network outputs a policy $\mathbf{p}$ over the actions $a$, with entries $p_a$, and a value $v$; the search picks the moves by simulated play with the network, returning search probabilities $\boldsymbol{\pi}$ over the moves at the root. Games are played by both players with $a_t \sim \boldsymbol{\pi}_t$, and the parameters $\theta$ are updated by gradient descent on

$$l = (z - v)^2 - \boldsymbol{\pi}^\top \log \mathbf{p} + \lambda \lVert \theta \rVert^2,$$

where $z$ is the game outcome, $-1$ for a loss, $0$ for a draw and $+1$ for a win, and $\lambda$ controls the level of $L_2$ weight regularisation.

> [!notation]
> - $s$ — a board position, the state.
> - $a$ — an action: a legal move from the state.
> - $\mathbf{p}$ — the policy: the vector of probabilities the network gives to the actions.
> - $v$ — the value: the network's estimate of the game outcome from the state.
> - $\boldsymbol{\pi}$ — the search probabilities: the distribution over the actions that the Monte Carlo tree search returns.
> - $z$ — the outcome of the game: $-1$ for a loss, $0$ for a draw, $+1$ for a win.

```quote
Instead of a handcrafted evaluation function and move ordering heuristics, AlphaZero utilises a deep neural network [...] This neural network takes the board position $s$ as an input and outputs a vector of move probabilities [...] for each action $a$, and a scalar value $v$ estimating the expected outcome $z$ from position $s$ [...] AlphaZero learns these move probabilities and value estimates entirely from self-play; these are then used to guide its search. [...] Instead of an alpha-beta search with domain-specific enhancements, AlphaZero uses a general-purpose Monte-Carlo tree search (MCTS) algorithm. [...] Games are played by selecting moves for both players by MCTS [...]. At the end of the game, the terminal position [...] is scored according to the rules of the game to compute the game outcome $z$: $-1$ for a loss, $0$ for a draw, and $+1$ for a win. [...] Specifically, the parameters $\theta$ are adjusted by gradient descent on a loss function $l$ that sums over mean-squared error and cross-entropy losses respectively, [...] where $c$ is a parameter controlling the level of $L_{2}$ weight regularisation.
```

## Remarks

- The source writes the policy as a bold `p`, the value as `v`, the search probabilities as a bold `π`, the outcome as `z`, the regularisation strength as `c`, and the network as `f_θ(s)`; this note writes the policy and the search probabilities bold, as the source does, and renames the regularisation strength $\lambda$, the wiki's symbol for the strength of a penalty, in the formula it writes out: Equation (1) of the source reads with `c`.
- The paper reports the value as estimating the expected outcome $z$ from the position; in the loss of Equation (1) it is trained towards the outcome $z$ of the game that was played from that position.
- During training each MCTS used 800 simulations; the board state is encoded by eight sets of spatial planes, one set per step of the history, based only on the basic rules of the game, and the actions by spatial planes or a flat vector, likewise based only on the basic rules of each game; the same algorithm settings, network architecture and hyper-parameters were used in the three games, save the exploration noise, which is scaled in proportion to the typical number of legal moves.
- The paper describes AlphaZero as a more generic version of [[AlphaGo Zero]], which was first introduced for [[Go]].
