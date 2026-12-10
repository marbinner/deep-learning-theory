---
type: paper
title: "Emergent Linear Representations in World Models of Self-Supervised Sequence Models"
authors: [Neel Nanda, Andrew Lee, Martin Wattenberg]
year: 2023
venue: arXiv preprint
arxiv: "2309.00941"
summary: Shows that the board state of an Othello-playing transformer is linearly encoded relative to the current player, and that adding the probe directions to the residual stream changes the model's predicted moves.
review: draft
---

## What it shows

- Trains linear probes on the residual stream of OthelloGPT, an 8-layer transformer trained only to predict legal moves, and finds that the board state is recovered linearly with high accuracy when each tile is encoded as Mine, Yours or Empty relative to the current player.
- Reports that a linear probe for the absolute colours Black, White and Empty recovers the board state much less accurately than the probe for the relative colours, which the paper reads as evidence that the model encodes the board relative to the player.
- Intervenes by adding the probe directions to the residual stream and reports that this changes the model's predictions to those legal in the edited board state, as accurately as the gradient-based editing of the earlier work.
- Uses the linear representation to interpret further parts of the computation, including how empty tiles are derived and which pieces are flipped.

## Limits

The evidence is one 8-layer transformer trained on Othello move sequences, with probes trained per layer on 3,500,000 game sequences. The paper does not prove that the board state is linearly represented, and it does not explain why linear representations emerge; it says that the question is left to future work. It notes that probing is correlational rather than causal, and reports its interventions as the evidence that the probe directions are the ones the model uses.
