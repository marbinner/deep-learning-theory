---
type: concept
summary: In the board games where it has been measured, a sequence model trained only to predict the next token computes an internal representation of the process's state that probes can read and interventions can change.
home: "[[Interpretability]]"
prerequisites: ["[[Linear representation hypothesis]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A sequence model trained only to predict the next token of a process's output can compute an internal representation of the state of that process, and in the board games where this has been measured the representation can be read from the activations by a probe and changed by an intervention that changes the model's predictions.

**Emergent world representations** are internal states of a sequence model that stand for the state of the process that generated its training sequences: the position of a board, the pieces on it, and in one case the skill of the players. The term is the title of a paper by [[li2023emergent]], who trained a transformer on Othello move sequences with no description of the rules and found that the board state could be recovered from its activations. The claim is not that the model stores the rules or can state them; it is that the activations carry the state on which the next-token prediction depends, and that the model uses that state. Two questions are kept apart throughout: whether the state is *present* in the activations, which a probe tests, and whether the model *uses* it, which an intervention tests.

The question is the one that [[li2023emergent]] put first: whether the apparent competence of a sequence model is a collection of surface statistics or a representation of the process that produced its sequences. A board game is a case in which the state that such a representation would stand for is known exactly, so that a probe's accuracy can be compared with the truth and the representation can be read and written.

## Intuition

To predict the next move of an Othello game from the list of moves so far, a model has to know the board. The board is a deterministic function of the move list, but a nonlinear one: whether a move is legal depends on which tiles are occupied, which are empty, and which of the opponent's discs would be flipped, and each of those depends on the whole history ([[li2023emergent]], Section 3). [[li2023emergent]] argue that a model which only remembers the transcripts will fail on a position it has not seen, while one that computes the board will not. That is why a board game is a good testbed: the quantity that the model would have to compute is known, and a program can compute it exactly.

The evidence then comes in two steps. A **probe** is a classifier fitted to pairs of an activation and the true state, and its accuracy says whether the state is decodable from the activation. A probe can succeed for a reason that has nothing to do with the model's computation, so the second step is an **intervention**: change the activation in the direction that the probe says carries the state, and see whether the model's prediction changes to the one that the edited state makes correct. [[li2023emergent]] introduce both steps for this setting, and [[nanda2023emergent]] repeat them with a linear probe.

What the probe is asked to decode is a choice, and it changes the answer. [[li2023emergent]] ask for the absolute colour of each tile, Black, White or Empty, and find that a linear probe fails while a two-layer probe succeeds. [[nanda2023emergent]] ask instead for the colour relative to the player whose turn it is, Mine, Yours or Empty, and find that a linear probe succeeds. The board is the same in both cases; what differs is the description of it, and the second description is the one in which the representation is linear.

## The smallest model that shows it

The setting in which the effect was first measured, and the smallest of those on this page, is Othello, and the model is small enough to describe completely. The board is an $8 \times 8$ grid that starts with four tiles filled; a game is a sequence of moves, each a tile, and the vocabulary is the 60 tiles that can be played. The model is an 8-layer transformer with 8 attention heads and a 512-dimensional residual stream, trained by next-token prediction on 20 million games sampled uniformly from the Othello game tree ([[li2023emergent]], Section 2). It is given no board, no rules and no geometry: only the sequence of tile names.

Three measurements make the case.

First, the model learns the rules well enough to predict legal moves: its top-1 prediction is legal in all but $0.01\%$ of the positions of held-out synthetic games, and removing a quarter of the game tree from the training set leaves the error at $0.02\%$ on sequences the model has not seen ([[li2023emergent]], Section 2.3). Memorizing transcripts cannot explain that, which is what the first statement below records.

Second, the board state is in the activations. A two-layer probe on the residual stream recovers the colour of each tile with an error rate as low as $1.7\%$, while a linear probe on the same activations never goes below about $20\%$; on a randomly initialized network the nonlinear probe reaches $25.4\%$ to $26.4\%$ ([[li2023emergent]], Section 3). That is the second statement.

Third, the representation is used. Editing the residual stream so that the probe reports a board state with one tile changed moves the model's predicted moves towards those legal in the edited state, including when the edited state cannot be reached by legal play ([[li2023emergent]], Section 4). The fourth statement records this. Between the second and the fourth stands the linear version of the same finding in [[nanda2023emergent]], which also shows that the direction is simple enough to add by vector arithmetic.

These three are the shape of the results on this page: the model predicts the process's next output, a probe reads the process's state, and an intervention on the state moves the prediction.

## Formal statement

The statements are empirical findings, not theorems: each reports an error rate or a fraction of cases measured on one trained model or a small family of them, and none of them proves that a model of this kind must represent its input's state.

The first says that the model predicts legal moves on sequences it has not seen, which is what makes the rest a claim about a computation rather than about memorization.

![[Othello-GPT predicts legal moves on sequences it was not trained on]]

The second says that the board state is recoverable from the residual stream, and that the probe which recovers it is nonlinear.

![[A nonlinear probe recovers the board state of Othello-GPT]]

The third is the linear reading of the same board: with the tiles encoded relative to the player, a linear probe is enough, and the probe's directions can be added to the residual stream to steer the model.

![[The board state of OthelloGPT is linearly encoded relative to the player]]

The fourth is the intervention on the nonlinear probe, which is the evidence that the state read by the probe is the state the model uses, and which reaches board states that no legal game reaches.

![[Editing the probed board state changes the moves Othello-GPT predicts]]

## Evidence and limits

The setting has been extended from synthetic Othello to human chess games, and the extension adds a second kind of state. [[karvonen2024emergent]] trains 8-layer and 16-layer GPT models on 16 million human chess games, written as PGN strings and predicted one character at a time, and finds that linear probes recover the piece on each square with $99.1\%$ and $99.6\%$ accuracy, and that subtracting a piece's probe direction makes the model play moves legal on the board with that piece removed in $92.0\%$ of cases against $40.5\%$ without the intervention.

![[A chess-playing language model linearly encodes the board state]]

The same models also carry a state that the board does not contain: the skill of the players. A linear probe classifies the players as below Elo 1550 or above 2050 with $90.5\%$ accuracy, against $69.3\%$ for a randomly initialized model, and adding or subtracting a skill vector from contrastive activations raises or lowers the model's win rate against Stockfish, by a factor of $2.6$ on boards initialized with random moves ([[karvonen2024emergent]], Sections 3.2 and 4.3). The paper reads this as the model estimating a latent variable of the game in order to predict the next character better.

![[A chess model's playing strength follows a skill vector in its activations]]

The evidence has limits that the papers state.

- **The probe is correlational.** A probe's accuracy shows that the state is decodable, not that the model computes with it; both papers say so and use the intervention as the evidence for use ([[li2023emergent]], Section 4; [[nanda2023emergent]], Section 4.1).
- **The intervention is not perfect.** The chess board intervention reaches $92\%$ and makes the positions of other pieces less distinct ([[karvonen2024emergent]], Section 4.2). The Othello interventions are measured as an average number of errors over predicted moves, not as the probability the model gives each move.
- **The board circuit is not the whole model.** In late Othello games the linear probe puts the correct board state in a later layer than the layer whose projection already predicts the legal moves, so the model sometimes predicts the moves without having computed the board first. [[nanda2023emergent]] call this MoveFirst and report that the board representation is still used there.

![[Othello-GPT sometimes predicts legal moves before it computes the board state]]

- **The board state, not the rules.** The probes are trained on the state of the board, and the papers do not test whether the model represents the rules that produce it. [[nanda2023emergent]] takes the linear representation further, reading which tiles are empty and which are flipped from the weights and the activations (Section 5).
- **The setting is a game.** Chess and Othello are rule-based and finite, and [[karvonen2024emergent]] says that chess does not capture the ambiguity of natural language. None of the papers here shows that a language model's representation of a text's subject has the same form.
- **Human Othello games were the hard case.** [[karvonen2024emergent]] reports that the earlier techniques gave poor results on a model trained on human Othello games, and says that it hypothesized the cause was the size of that dataset; it trains on 120 times as many human games.

## Relation to other ideas

[[nanda2023emergent]] presents its finding as evidence for the [[linear representation hypothesis]]: if a concept is a direction in activation space, then the board state of an Othello model is a set of directions, one per tile and colour, and adding a direction changes the concept. [[nanda2023emergent]] reads its result that way and says that a linear representation lets a linear function of the residual stream be decomposed into the contributions of the components that wrote it, which is what makes the board state traceable through the layers.

They are also a lesson about [[probing]]. The same activations yield a failed linear probe and a successful nonlinear one, and then a successful linear probe once the target is described relative to the player. [[nanda2023emergent]] says that a probing result depends on which features the interpreter looks for, so that what seems a natural target may not be the one the model uses (Section 6.1).

The intervention applies a [[Steering vectors|steering vector]] to a state whose true value is known, and the effect is scored by whether the model's move is legal in the edited board ([[karvonen2024emergent]], Section 4.2). The intervention edits the board, a high-level description of the computation, rather than the input tokens; [[li2023emergent]] build latent saliency maps of a prediction the same way (Section 5).

What remains open is why the representation is linear, and how far the picture reaches. [[nanda2023emergent]] leaves a complete explanation of why linear representations emerge to future work, and says that what counts as a natural feature may depend on the observer: a model that stored the square of a distance would be linear in the square and nonlinear in the distance (Section 6). The results here are about two games, one architecture family and a few probes, and the step to a language model's representation of a text is not taken by any of them.
