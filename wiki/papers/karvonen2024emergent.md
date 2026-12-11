---
type: paper
title: "Emergent World Models and Latent Variable Estimation in Chess-Playing Language Models"
authors: [Adam Karvonen]
year: 2024
venue: COLM 2024
arxiv: "2403.15498"
summary: Trains GPT models on 16 million human chess games, recovers the board and the players' skill with linear probes, and edits both in the activations to change the moves and the playing strength.
review: draft
---

## What it shows

- Trains 8-layer and 16-layer GPT models, of 25 and 50 million parameters, on 16 million human chess games from the Lichess database, as character-level next-token prediction over PGN strings, with no knowledge of the rules (Section 2).
- Reports that both models play legal moves in $99.6\%$ and $99.8\%$ of cases, and beat Stockfish level 0 in $46\%$ and $64\%$ of games (Section 2.2).
- Reports that linear probes on the residual stream recover the state of each square among 13 states with $99.1\%$ and $99.6\%$ accuracy, using the Mine, Yours, Empty encoding of [[nanda2023emergent]] (Section 3.1, Table 1).
- Reports that a linear probe classifies the players' Elo as below 1550 or above 2050 with $90.5\%$ accuracy in the 16-layer model, against $69.3\%$ for a randomly initialized model, and that adding or subtracting the resulting skill vector raises and lowers the model's win rate (Sections 3.2 and 4.3).
- Reports that subtracting the probe direction of a piece from the residual stream makes the model play moves legal on the board with that piece removed in $92.0\%$ of cases, against $40.5\%$ without the intervention (Section 4.2, Table 2).

## Limits

Chess is a rule-based game, and the paper says so: it does not show that the same holds for natural language (Section 6). The probes are trained and tested on held-out games from the same distribution. The best board intervention reaches $92\%$, and the paper reports that it makes the positions of other pieces less distinct (Figure 5). The intervention on player skill has a larger effect on boards initialized with random moves than on standard boards (Table 3).
