---
type: definition
kind: procedure
family: rl-algorithm
summary: "A reinforcement learning algorithm that learns to play Go from self-play alone, with a single policy and value network and a Monte Carlo tree search, starting from random play."
axis: algorithm
source: "[[silvermasteringgo]]"
locator: "Abstract; 'Reinforcement learning in AlphaGo Zero'; Methods, 'Search algorithm'; Methods, 'Neural network architecture'; Methods, 'Optimization'"
approach: model-based
on-policy: yes
value-function: yes
world-model: no
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**AlphaGo Zero** is a reinforcement learning algorithm that plays [[Go]] by a single deep neural network $(\mathbf{p}, v) = f_\theta(s)$ and a Monte Carlo tree search it guides, trained solely by self-play from random initial weights without human data. From a board position $s$, given as a $19 \times 19 \times 17$ stack of binary feature planes, the network outputs a policy vector $\mathbf{p}$ over the moves $a$, whose entry for move $a$ is $\mathbf{p}_a$, and a scalar value $v$, an estimate of the probability that the player to move wins. Each edge $(s, a)$ of the search tree stores a prior probability $P(s, a)$, a visit count $N(s, a)$, a total action value $A(s, a)$ and a mean action value $Q(s, a)$; a simulation selects the move that maximizes

$$Q(s, a) + U(s, a), \qquad U(s, a) = c_{\mathrm{puct}}\,P(s, a)\,\frac{\sqrt{\sum_{a'} N(s, a')}}{1 + N(s, a)},$$

where $a'$ runs over the moves from $s$, expands the leaf once with $(P(s, \cdot), V(s)) = f_\theta(s)$, and backs the value up by the mean $Q(s, a) = A(s, a) / N(s, a)$. After the search the program plays a move with probability proportional to $N(s, a)^{1/\tau}$, where $\tau$ is a temperature. At each iteration games are played with the search probabilities $\boldsymbol{\pi}$ and the terminal reward $r \in \{-1, +1\}$, and the parameters $\theta$ are updated by gradient descent on

$$l = (r - v)^2 - \boldsymbol{\pi}^\top \log \mathbf{p} + \lambda \lVert \theta \rVert^2,$$

where the mean-squared error and the cross-entropy are weighted equally and $\lambda = 10^{-4}$ controls the $L_2$ weight regularization.

> [!notation]
> - $s$ — a board position, the state.
> - $a$ — an action: a legal move from the state.
> - $\mathbf{p}$ — the policy: the vector of probabilities the network gives to the actions.
> - $v$ — the value: the network's estimate of the game outcome from the state.
> - $r$ — the terminal reward: $-1$ for a loss, $+1$ for a win.
> - $\boldsymbol{\pi}$ — the search probabilities: the distribution over the actions that the Monte Carlo tree search returns.
> - $P(s, a)$ — the prior probability stored at the edge for move $a$ in position $s$.
> - $N(s, a)$ — the visit count stored at that edge.
> - $A(s, a)$ — the total action value stored at that edge.
> - $Q(s, a)$ — the mean action value stored at that edge.
> - $U(s, a)$ — the exploration bonus added to the action value in the selection of a move.
> - $V(s)$ — the value the network gives to a leaf position $s$ of the search tree.
> - $c_{\mathrm{puct}}$ — the constant that sets the level of exploration in the selection.
> - $\tau$ — the temperature that sets how sharply the move is sampled from the visit counts.

```quote
Here we introduce an algorithm based solely on reinforcement learning, without human data, guidance or domain knowledge beyond game rules. AlphaGo becomes its own teacher: a neural network is trained to predict AlphaGo’s own move selections and also the winner of AlphaGo’s games. This neural network improves the strength of the tree search, resulting in higher quality move selection and stronger self-play in the next iteration. Starting tabula rasa, our new program AlphaGo Zero achieved superhuman performance, winning 100–0 against the previously published, champion-defeating AlphaGo.
```

## Remarks

- The source writes the network as `f_θ`, the policy as `p`, the value as `v`, the search probabilities as `π`, the game winner as `z`, the prior probability, visit count, total action value and mean action value as `P(s, a)`, `N(s, a)`, `W(s, a)` and `Q(s, a)`, the exploration bonus as `U(s, a)`, and the $L_2$ coefficient as `c`; this note writes the policy and the search probabilities bold, as the source does, writes the terminal reward $r$ where the source writes `z`, and renames the coefficient $\lambda$, the wiki's symbol for the strength of a penalty.
- The entry records `approach: model-based` because the search plans with the rules of Go, which are given and not learned; the paper describes the algorithm as an approximate policy iteration in which MCTS is used for both policy improvement and policy evaluation, and does not use the term model-based (Methods, "Reinforcement learning").
- The entry records `world-model: no`: the program is given perfect knowledge of the rules and legal moves, and learns no model of them (Methods, "Domain knowledge"). It records `baseline: none` because the loss regresses the value to the game winner and matches the policy to the search probabilities, and no return minus a baseline appears in the update.
- The 20-block instance generated 4.9 million games of self-play in approximately three days with 1,600 MCTS simulations per move; the 40-block instance generated 29 million games in approximately 40 days. Each mini-batch held 2,048 positions, the optimizer was stochastic gradient descent with momentum 0.9 and learning-rate annealing, and the $L_2$ coefficient was $10^{-4}$ (main text, "Empirical analysis of AlphaGo Zero training"; "Final performance of AlphaGo Zero"; Methods, "Optimization").
- The actions are the moves of [[Go]]: a stone on one of the $19 \times 19$ points of the board, or a pass, which is why the entry records `action-space: discrete` (Methods, "Neural network architecture").
