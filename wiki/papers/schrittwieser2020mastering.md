---
type: paper
title: "Mastering Atari, Go, chess and shogi by planning with a learned model"
authors: [Julian Schrittwieser, Ioannis Antonoglou, Thomas Hubert, Karen Simonyan, Laurent Sifre, Simon Schmitt, Arthur Guez, Edward Lockhart, Demis Hassabis, Thore Graepel, Timothy Lillicrap, David Silver]
year: 2020
venue: "Nature 588(7839):604-609 (2020), doi:10.1038/s41586-020-03051-4"
arxiv: "1911.08265"
doi: 10.1038/s41586-020-03051-4
summary: Introduces MuZero, a model-based algorithm that plans with a tree search over a learned model of the policy, the value and the reward, and reaches a new state of the art on 57 Atari games and superhuman play in Go, chess and shogi.
review: draft
---

## What it shows

- Introduces [[MuZero]], a model-based reinforcement learning algorithm that combines a tree-based search with a learned model and achieves superhuman performance in challenging, visually complex domains, without any knowledge of their underlying dynamics (abstract).
- The model has three functions trained end to end: a representation function that maps past observations to a hidden state, a deterministic dynamics function that maps a hidden state and a candidate action to an immediate reward and a new hidden state, and a prediction function that maps a hidden state to a policy and a value (Section 3, Figure 1).
- The hidden state has no semantics of environment state: it is trained only to predict the policy, the value and the reward, and need not reconstruct the observations or match the true state (Section 1).
- Training is by search-based policy iteration: the parameters minimise a sum over $K$ hypothetical steps of the errors of the reward, the value and the policy against the observed reward, an $n$-step bootstrapped value target and the search policy, plus an $L_2$ penalty on the parameters (Equation (1)).
- On 57 Atari games MuZero set a new state of the art in both the mean and the median human-normalised score, in both the large- and the small-data settings of Table 1, outperforming the model-free [[R2D2]] in 42 of the 57 games (Section 4, Table 1); in Go, chess and shogi it matched the superhuman performance of the AlphaZero that was given the game rules, with a representation function of 16 residual blocks per evaluation instead of AlphaZero's 20 (Section 4, Figure 2).

## Limits

The paper reports no theory: every claim about strength is an Elo rating against a named program or a human-normalised score on the Arcade Learning Environment, and the experiments are three board games and 57 Atari games. The dynamics function is deterministic; the extension to stochastic transitions is left to future work (Section 3). The Atari results use 50 simulations per move and an $n$-step return of $n=10$; in the Reanalyze variant the $n$-step return is reduced to $n=5$ (Appendices C, G and H). Every game is played with discrete actions and the paper states no experiment on continuous actions (Sections 3 and 4).
