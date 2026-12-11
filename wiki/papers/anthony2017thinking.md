---
type: paper
title: "Thinking Fast and Slow with Deep Learning and Tree Search"
authors: [Thomas Anthony, Zheng Tian, David Barber]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1705.08439"
summary: Introduces Expert Iteration, which alternates imitation of a tree-search expert by a neural network with using that network to improve the search, and beats REINFORCE and MoHex 1.0 in Hex.
review: draft
---

## What it shows

- Introduces [[Expert iteration]] (ExIt), which separates planning from generalisation: a tree search plans, a deep neural network imitates the plans, and the new network is used to guide the next search (Section 3, Algorithm 1).
- In Hex on a $9 \times 9$ board, with both networks warm-started from the Section 4 network and without value networks, ExIt learns stronger policies faster than the policy gradient of Silver et al. ([[REINFORCE]]), and its online form, which aggregates the datasets of all iterations, substantially outperforms the batch form (Section 6.1).
- With tree-policy targets, the network is $50 \pm 13$ Elo stronger than with chosen-action targets although the two have similar top-1 and top-3 prediction errors (Section 4.3).
- A policy network in the search wins $97\%$ of games against the plain Monte Carlo tree search it is compared with, and a value network improves the expert further; value-and-policy ExIt significantly outperforms policy-only ExIt (Sections 5.1, 5.2 and 6.2).
- ExIt, run with 10,000 iterations per move and trained tabula rasa, won $75.3\%$ of games against MoHex 1.0 with 10,000 iterations per move on default settings, $59.3\%$ against 100,000 iterations with MoHex using only its MCTS, and $55.6\%$ against 4 seconds per move with MoHex's parallel solver switched on (Section 6.3, Appendix E).

## Limits

- Every experiment is the board game Hex on a $9 \times 9$ board, with a convolutional network of 13 layers (Appendix D) and a Monte Carlo tree search; the paper reports no theoretical guarantee for the algorithm.
- The comparisons are against MoHex 1.0, REINFORCE and the paper's own baseline Monte Carlo tree search; the paper says that it cannot tell whether ExIt exceeds the state of the art on the larger $11 \times 11$ and $13 \times 13$ boards of tournament play, which it leaves to future work (Appendix E).
- The source says that AlphaGo Zero is an independently developed version of the same algorithm, and Appendix A lists the differences between the two implementations (Section 7, Appendix A).
