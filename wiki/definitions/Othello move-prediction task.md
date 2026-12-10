---
type: definition
kind: object
axis: [data, target]
summary: Sequences of legal Othello moves, drawn uniformly, with the next legal move as the target.
source: "[[nanda2023emergent]]"
locator: "Section 2.2"
review: draft
---

The **Othello move-prediction task** is a next-token prediction task on the game of Othello. The board is an $8 \times 8$ grid that starts with four tiles filled, and a game is a sequence of moves; at each step the model reads the preceding moves and predicts the next legal move. The training sequences are games in which the legal moves are chosen uniformly at random, and the model is given no description of the rules of the game.

```quote
Othello is a two player game played on a 8x8 grid. [...] Note that no a priori knowledge of the game nor its rules are provided to the model. Rather, the model is only given move sequences with a training objective to predict next valid moves. Further note that these valid moves are uniformly chosen, and this training objective differs from that of models like AlphaZero (Silver et al., 2018), which are trained to play strategic moves to win games.
```

## Remarks

The source calls the model trained on this task OthelloGPT: an 8-layer transformer with 8 attention heads and a 512-dimensional residual stream. This note fixes the task, not the model; the model is named in the statements that hold for it, and in [[Transformers]].

The task is a controlled substitute for a language-model pretraining task: the sequence is made of tokens from a vocabulary of 60 moves, and the model is never told that the board exists.
