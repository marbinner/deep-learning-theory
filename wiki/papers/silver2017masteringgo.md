---
type: paper
title: "Mastering the game of Go without human knowledge"
aliases: [silvermasteringgo]
authors: [David Silver, Julian Schrittwieser, Karen Simonyan, Ioannis Antonoglou, Aja Huang, Arthur Guez, Thomas Hubert, Lucas Baker, Matthew Lai, Adrian Bolton, Yutian Chen, Timothy Lillicrap, Fan Hui, Laurent Sifre, George van den Driessche, Thore Graepel, Demis Hassabis]
year: 2017
venue: "Nature 550, 354–359 (2017)"
doi: 10.1038/nature24270
summary: Introduces AlphaGo Zero, which learns to play Go from self-play alone, with a single policy and value network and a Monte Carlo tree search, starting from random play and without human data.
review: draft
---

## What it shows

- Introduces [[AlphaGo Zero]], a Go program trained solely by reinforcement learning from self-play, starting from random play and using only the black and white stones as input, with no human data, guidance or domain knowledge beyond the rules of the game (Abstract; Methods, "Domain knowledge").
- The program uses a single neural network that outputs both move probabilities and a value, instead of the separate policy and value networks of AlphaGo, and a simpler Monte Carlo tree search that uses the network to evaluate positions and sample moves, without Monte Carlo rollouts (main text, "Reinforcement learning in AlphaGo Zero").
- The network is a residual tower of 20 or 40 blocks of $3 \times 3$ convolutions with 256 filters, batch normalization and rectifier nonlinearities; the input is a $19 \times 19 \times 17$ stack of binary feature planes, and the policy head outputs $19 \times 19 + 1 = 362$ move logits (Methods, "Neural network architecture").
- The network is trained by stochastic gradient descent with momentum on the loss of equation (1), a mean-squared error on the game outcome plus a cross-entropy to the search probabilities plus an $L_2$ penalty with coefficient $10^{-4}$ (main text, "Reinforcement learning in AlphaGo Zero"; Methods, "Optimization").
- The 20-block instance trained for approximately three days, generating 4.9 million games of self-play with 1,600 MCTS simulations per move; the 40-block instance trained for approximately 40 days, generating 29 million games (main text, "Empirical analysis of AlphaGo Zero training"; "Final performance of AlphaGo Zero").
- After 72 hours the 20-block AlphaGo Zero defeated AlphaGo Lee, the version that defeated Lee Sedol, by 100 games to 0 under the same match conditions; the 40-block instance defeated AlphaGo Master by 89 games to 11 in a 100-game match with 2-hour time controls (main text, "Empirical analysis of AlphaGo Zero training"; "Final performance of AlphaGo Zero").

## Limits

The paper reports no theoretical analysis: its claims about playing strength are Elo ratings and game counts against named programs, on Go alone. The paper says the approach is most directly applicable to zero-sum games of perfect information, and AlphaGo Zero is given the rules of the game, the set of legal moves and the grid structure of the board (Methods, "Self-play reinforcement learning in games"; "Domain knowledge"). The paper does not show that the same algorithm and architecture transfer to other domains without those provisions.
