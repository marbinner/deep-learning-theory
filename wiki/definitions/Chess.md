---
type: definition
kind: object
family: environment
summary: "The two-player board game on an 8 × 8 board as an environment of self-play: the board position as observation, one of 4,672 moves, and the game outcome as reward."
axis: data
source: "[[silver2017mastering]]"
locator: "Methods, Representation and Domain Knowledge; main text, the paragraph on training"
action-space: discrete
observation: state
multi-agent: true
reward: sparse
review: draft
---

**Chess** is the two-player board game on an $8 \times 8$ board that [[AlphaZero]] plays as an environment of self-play. The agent observes the board position, oriented to the perspective of the player to move, encoded as planes that mark the pieces of each player in the current position and the seven positions before it, together with planes for the repetition count, the colour to move, the total move count, the castling rights of both players and the number of moves without progress. Its actions are the legal moves, encoded as an $8 \times 8 \times 73$ stack of planes that gives a probability to each of $8 \cdot 8 \cdot 73 = 4672$ possible moves: the first 56 planes are the moves of one to seven squares along the eight directions, as a queen moves, the next 8 are the knight moves, and the last 9 are the underpromotions of a pawn to knight, bishop or rook, a pawn that reaches the last rank otherwise promoting to a queen. Illegal moves are masked out. The reward is the game outcome at the terminal position, $+1$ for a win, $0$ for a draw and $-1$ for a loss, and a game that exceeds a maximum number of steps is terminated and assigned a drawn outcome. In self-play the moves of both players are chosen by the same search.

```quote
At the end of the game, the terminal position $s_{T}$ is scored according to the rules of the game to compute the game outcome $z$: $-1$ for a loss, $0$ for a draw, and $+1$ for a win. [...] The input to the neural network is an $N\times N\times(MT+L)$ image stack that represents state using a concatenation of $T$ sets of $M$ planes of size $N\times N$. Each set of planes represents the board position at a time-step $t-T+1,...,t$, and is set to zero for time-steps less than 1. The board is oriented to the perspective of the current player. [...] A move in chess may be described in two parts: selecting the piece to move, and then selecting among the legal moves for that piece. We represent the policy $\pi(a|s)$ by a $8\times 8\times 73$ stack of planes encoding a probability distribution over 4,672 possible moves. [...] Illegal moves are masked out by setting their probabilities to zero, and re-normalising the probabilities for remaining moves.
```

## Remarks

- The paper does not restate the rules of chess. It records the game as AlphaZero represents it, and uses knowledge of the rules during the search, to simulate the positions that follow a sequence of moves, to determine when the game ends and to score a simulation that reaches a terminal state (Methods, Domain Knowledge).
- The input is encoded as planes matched to the grid of the board in the three games, and the actions as planes in chess and shogi; the policy in Go is a flat distribution over $19 \times 19 + 1$ moves (Methods, Representation; Tables S1 and S2). The first set of input features is repeated for each of the eight positions of the history, and counts are represented by a single real-valued plane while the other features are one-hot (Table S1).
- The only reward the paper defines is the game outcome at the terminal position, which is the ground for `reward: sparse`. A game that exceeds a maximum number of steps, determined by the typical length of a game, is terminated and assigned a drawn outcome (Methods, Domain Knowledge), so the outcome is $0$ there.
- The paper does not say how many legal moves a chess position typically has; it uses that number to scale the exploration noise at the root of the search (Methods, Configuration).
