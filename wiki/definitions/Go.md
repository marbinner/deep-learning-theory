---
type: definition
kind: object
family: environment
summary: "The two-player board game on a 19 × 19 board as an environment of self-play: the board position as observation, one of 362 moves, and the game outcome as reward."
axis: data
source: "[[silver2017mastering]]"
locator: "Methods"
action-space: discrete
observation: state
multi-agent: true
reward: sparse
review: draft
---

**Go** is the two-player board game that [[AlphaZero]] plays on a $19 \times 19$ board, as an environment of self-play. The agent observes the board position, oriented to the perspective of the player to move and encoded as a stack of binary feature planes for the current position and the positions before it. Its actions are the $19 \times 19 + 1 = 362$ possible moves, a stone placed on a point of the board or a pass, and its reward is the game outcome at the terminal position, $+1$ for a win, $0$ for a draw and $-1$ for a loss, the game being scored by the Tromp-Taylor rules. In self-play the moves of both players are chosen by the same search.

```quote
At the end of the game, the terminal position $s_{T}$ is scored according to the rules of the game to compute the game outcome $z$: $-1$ for a loss, $0$ for a draw, and $+1$ for a win. [...] Go games were terminated and scored with Tromp-Taylor rules, similarly to previous work [29]. [...] The input to the neural network is an $N\times N\times(MT+L)$ image stack that represents state using a concatenation of $T$ sets of $M$ planes of size $N\times N$. Each set of planes represents the board position at a time-step $t-T+1,...,t$, and is set to zero for time-steps less than 1. The board is oriented to the perspective of the current player. [...] The policy in Go is represented identically to AlphaGo Zero [29], using a flat distribution over $19\times 19+1$ moves representing possible stone placements and the pass move.
```

## Remarks

- The paper does not restate the rules of Go. It refers to them in passing: they are defined in terms of liberties, the adjacencies between points on the board, and a stone may be placed at each possible location (introduction). It fixes how a game ends and is scored, by the Tromp-Taylor rules. The entry records the environment as the paper represents it and not the rules in full.
- The board state is encoded by spatial planes as in AlphaGo Zero, and the policy in Go is represented identically to AlphaGo Zero, as the paper says; Table S1 lists the feature planes of the three games.
- The only reward the paper defines is the game outcome at the terminal position, which is the ground for `reward: sparse`.
