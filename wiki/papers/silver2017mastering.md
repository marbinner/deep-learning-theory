---
type: paper
title: "Mastering Chess and Shogi by Self-Play with a General Reinforcement Learning Algorithm"
authors: [David Silver, Thomas Hubert, Julian Schrittwieser, Ioannis Antonoglou, Matthew Lai, Arthur Guez, Marc Lanctot, Laurent Sifre, Dharshan Kumaran, Thore Graepel, Timothy Lillicrap, Karen Simonyan, Demis Hassabis]
year: 2017
venue: "Science 362(6419):1140-1144 (2018), doi:10.1126/science.aar6404"
arxiv: "1712.01815"
doi: 10.1126/science.aar6404
summary: Introduces AlphaZero, a general algorithm that trains one deep network on the policy, the value and the game rules of a game by reinforcement learning from self-play, and reaches superhuman play in chess, shogi and Go within 24 hours.
review: draft
---

## What it shows

The note describes the arXiv preprint of the paper, arXiv:1712.01815; the published version, *A general reinforcement learning algorithm that masters chess, shogi, and Go through self-play*, Science 362(6419):1140-1144 (2018), doi:10.1126/science.aar6404, is the same work under another title (the accepted manuscript, as deposited at UCL Discovery, eprint 10069050).

- Introduces [[AlphaZero]], a single reinforcement learning algorithm that replaces the handcrafted evaluation function and move-ordering heuristics of traditional game-playing programs by a deep neural network that outputs a policy over moves and a value, and a general-purpose Monte-Carlo tree search it guides, and reaches, tabula rasa, superhuman play in chess and shogi and Go (abstract).
- The network learns entirely from self-play, and its parameters are adjusted by gradient descent on a loss that sums a mean-squared error on the game outcome and a cross-entropy to the search probabilities, plus an $L_2$ weight regularisation term (Equation (1)).
- Trained on chess, shogi and Go with the same settings, it beat Stockfish, Elmo and a three-day AlphaGo Zero in 100-game matches at one minute per move, losing zero games to Stockfish and eight to Elmo; in the ratings at one second per move during training it outperformed Stockfish after 4 hours and Elmo after less than 2 hours, and outperformed AlphaGo Lee after 8 hours.

## Limits

The paper reports no theoretical analysis: every claim about strength is a self-play rating (Elo) or a game count against a named baseline program, and the experiments are three board games with perfect information.
