---
type: paper
title: "Mastering the game of Go with deep neural networks and tree search"
authors: [David Silver, Aja Huang, Chris J. Maddison, Arthur Guez, Laurent Sifre, George van den Driessche, Julian Schrittwieser, Ioannis Antonoglou, Veda Panneershelvam, Marc Lanctot, Sander Dieleman, Dominik Grewe, John Nham, Nal Kalchbrenner, Ilya Sutskever, Timothy Lillicrap, Madeleine Leach, Koray Kavukcuoglu, Thore Graepel, Demis Hassabis]
year: 2016
venue: "Nature 529, 484–489 (2016)"
doi: 10.1038/nature16961
summary: Introduces AlphaGo, a Go program that combines policy and value networks, trained by supervised learning from human games and by reinforcement learning from self-play, with a Monte Carlo tree search they guide.
review: draft
---

## What it shows

- Introduces [[AlphaGo]], a Go program that uses a policy network to select moves and a value network to evaluate positions, combined in a Monte Carlo tree search (APV-MCTS), and trains the networks by supervised learning from human expert games and by reinforcement learning from games of self-play (Abstract; Methods, "Search algorithm").
- The supervised learning (SL) policy network is a 13-layer convolutional network trained on 30 million positions from the KGS Go Server, and predicts expert moves on a held-out test set with an accuracy of 57.0% using all input features (Methods, "Policy network: classification"; Extended Data Table 3).
- The reinforcement learning (RL) policy network is initialized from the SL policy network and trained by policy gradient on games of self-play against a randomly selected earlier iteration; it won more than 80% of games against the SL policy network and 85% against Pachi with no search (Methods, "Policy network: reinforcement learning").
- The value network is trained by regression on 30 million positions, each from a separate game of self-play, and reaches a mean squared error of 0.226 on the training set and 0.234 on the test set (Methods, "Value network: regression").
- In the search, each edge of the tree stores an action value, a visit count and a prior probability; a leaf is evaluated by mixing the value network with the outcome of a rollout, and after the search AlphaGo plays the most visited move at the root (Methods, "Search algorithm"; Extended Data Table 5 fixes the mixing parameter at 0.5).
- Single-machine AlphaGo won 494 of 495 games (99.8%) against other Go programs, and the distributed version won 77% of games against single-machine AlphaGo and 100% against other programs (main text, "Evaluating the playing strength of AlphaGo"; Extended Data Table 6).
- AlphaGo beat the European Go champion Fan Hui, a professional 2 dan, 5 games to 0 in a formal five-game match, which the paper reports as the first time a computer Go program defeated a human professional player without handicap in the full game of Go (main text, "Evaluating the playing strength of AlphaGo"; Extended Data Table 1).

## Limits

The paper reports no theoretical analysis: the strength of the program is measured by Elo ratings and game counts against named programs, over Go alone. Its policy and value networks take handcrafted Go features as input, and its rollout policy is a linear softmax over handcrafted Go patterns (Methods, "Features for policy/value network", "Rollout policy"); the paper does not show that the method transfers to other games.
