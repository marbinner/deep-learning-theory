---
type: definition
kind: object
axis: [data, target]
summary: Chess games written as PGN strings of characters, with the next character as the target.
source: "[[karvonen2024emergent]]"
locator: "Sections 2.1 and 2.2"
review: draft
---

The **chess move-prediction task** is next-token prediction on [[Chess|chess]] games written in algebraic notation, as strings of characters. The input is a PGN string, at most 1023 characters long and drawn from the 32 characters that a PGN string uses; the target at each position is the character that follows. The games are human games from the Lichess database, and the model is given no description of the rules of chess.

```quote
We download 16 million games from the public Lichess chess games database, 120 times the size of the original Othello human game dataset. [...] The input to the model is a chess PGN string (1.e4 e5 2.Nf3 …) of a maximum length of 1023 characters, with each character representing an input token. The model’s vocabulary consists of the 32 characters necessary to construct chess PGN strings. [...] The model is initialized with random weights and is given no a priori knowledge of the game or its rules. It is solely trained on an autoregressive next token prediction task. For a given sequence of characters, the model must predict the next character.
```

## Remarks

The target is a character, not a move: the model predicts the notation one character at a time, and the move is what those characters spell. The model's input is the PGN string of the game, one character per token, and it is given no description of the board or the rules (Section 2.2).

The source writes the number of characters as `32` and the maximum length as `1023`. It trains two models on this task: an 8-layer and a 16-layer GPT model with a 512-dimensional hidden space.
