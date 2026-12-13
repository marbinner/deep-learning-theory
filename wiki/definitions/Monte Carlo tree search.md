---
type: definition
kind: procedure
family: rl-algorithm
summary: "A search algorithm for sequential decision problems that grows a tree over the states of the problem by repeated random simulations and plays the action with the highest simulated average payoff."
axis: algorithm
source: "[[swiechowski2021monte]]"
locator: "Section 2, Equations (1) and (2)"
approach: model-based
on-policy:
value-function: no
world-model: no
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Monte Carlo tree search** (MCTS) is a search algorithm for sequential decision problems, formulated for a Markov decision process whose states are the nodes of a tree and whose actions are its edges. It is an iterative algorithm: it is allotted a budget of iterations or of time, and each iteration runs four phases. **Selection** starts at the root state $s$ and, at each state, picks the action $a$ that the tree policy scores highest; with the UCT rule of Kocsis and Szepesvári (2006),

$$a^{\star} = \arg\max_{a \in \mathcal{A}(s)} \left\{ Q(s,a) + C\,\sqrt{\frac{\log N(s)}{N(s,a)}} \right\},$$

where $Q(s,a)$ is the average payoff of the simulations that played action $a$ in state $s$ so far, $N(s,a)$ the number of times $a$ has been sampled in $s$, $N(s)$ the number of times $s$ has been visited, and the constant $C$ balances exploration of the actions tested few times against exploitation of the best seen. **Expansion** adds at least one new child node to the tree held in memory, one state further on, when the selection reached a state that is not yet in the tree and is not terminal; in practice only one node is added, which the source records as a trade-off found empirically. **Simulation** plays the problem at random from that state to a terminal state — the Monte Carlo part — and reads off the payoff. **Backpropagation** propagates that payoff back along the path to the root, updating the statistics of every node on it. Because of the UCT rule and the random sampling, the tree is searched asymmetrically in contrast to traditional tree search methods such as minimax: promising lines of play are searched more thoroughly. The algorithm is anytime: stopped at any point, it plays the action that Equation (1) of the source returns,

$$a^{\star} = \arg\max_{a \in \mathcal{A}(s)} Q(s,a).$$

> [!notation]
> - $s$ — a state of the problem: a node of the search tree.
> - $a$ — an action: an edge of the search tree, from one state to another.
> - $\mathcal{A}(s)$ — the set of actions available in the state $s$.
> - $Q(s,a)$ — the empirical average payoff of playing action $a$ in state $s$ in the simulations run so far.
> - $N$ — the visit counts of the search tree: $N(s,a)$ is the number of times action $a$ has been sampled in state $s$, and $N(s)$ the number of times state $s$ has been visited in previous iterations.
> - $C$ — the exploration constant of the UCT rule; the value $\sqrt{2}$ is recommended to test first when the payoffs are normalized to the $[0,1]$ interval, but it is a game-dependent parameter.

```quote
Monte Carlo Tree Search is an iterative algorithm that searches the state space and builds statistical evidence about the decisions available in particular states. [...] MCTS is an anytime algorithm. This property means that it can be stopped at anytime and provide the currently best action (decision) using Equation 1: [...] where $A(s)$ is a set of actions available in state $s$, in which decision is to be made and $Q(s,a)$ denotes the empirical average result of playing action $a$ in state $s$. [...] Selection - the algorithm searches the portion of the tree that has already been represented in the memory. [...] Simulation - performs a complete random simulation of the game/problem, i.e. reaching a terminal state and fetches the payoffs. This is the ’’Monte Carlo‘‘ part of the algorithm. [...] Backpropagation - propagates the payoffs (scores), for all modelled agents in the game, back to all nodes along the path from the last visited node in the tree (the leaf one) to the root. The statistics are updated.
```

## Remarks

- The source writes the set of available actions as `A(s)`, the average result of an action as `Q(s,a)`, the visit count of the state as `N(s)` and of the action as `N(s,a)`, and the exploration constant as `C`; this note writes the set of actions as $\mathcal{A}(s)$, the best action as $a^{\star}$, and the natural logarithm as $\log$, and keeps the other letters, which the wiki's symbol registry does not list.
- The source describes MCTS as originally proposed by Kocsis and Szepesvári (2006) and by Coulom (2006) for computer Go (Introduction); those papers are not on arXiv, so this entry's source is the survey that records the classic algorithm, and the UCT rule quoted above is its Equation (2).
- The entry records `approach: model-based` because the algorithm simulates the problem with the dynamics that are given, the rules of the game or the transition function of the Markov decision process, and learns nothing: the simulations are random, and every quantity it stores ($Q$, $N$) is a statistic of the simulations. The source also calls MCTS "a type of reinforcement learning" (Section 5.1). The survey states no position for `on-policy`, so the property is left out.
- `value-function: no` records that classic MCTS learns no value function: its statistics are the empirical averages of the simulated payoffs, not a learned approximation, and the survey describes value networks as an enhancement of the method rather than part of it (Sections 5.2 and 5.3). `world-model: no` records that it learns no model of the environment: it uses the given one.
- The source's formalism is a Markov decision process whose actions are given state by state as a set `A_s` (Section 2.1), and the source never says these sets are discrete; in every setting it describes, the chosen action comes from such a set, so the entry records `action-space: discrete` as this note's classification of the algorithm. Modifications for other settings, such as the partial observability of real-time games, are the topic of the survey's later sections and not of this definition.
- The source notes that most enhancements of the classic algorithm introduce a bias that can help on one problem and hurt on another, and that the parameters of the modifications, the exploration constant among them, are usually tuned empirically (Sections 2.5 and 1.2).
