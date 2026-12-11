---
type: paper
title: "Never Give Up: Learning Directed Exploration Strategies"
authors: ["Adrià Puigdomènech Badia", "Pablo Sprechmann", "Alex Vitvitskyi", "Zhaohan Daniel Guo", "Bilal Piot", "Steven Kapturowski", "Olivier Tieleman", "Martín Arjovsky", "Alexander Pritzel", "Andew Bolt", "Charles Blundell"]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "2002.06038"
summary: "Introduces Never Give Up, an exploration bonus that multiplies an episodic k-nearest-neighbour novelty by a life-long novelty from random network distillation, and a family of policies learned on it with one shared network."
review: draft
---

## What it shows

- An intrinsic reward that combines an episodic and a life-long novelty, so that the exploration bonus does not vanish as the environment becomes familiar; the episodic part is a pseudo-count of the current controllable state among its $k$ nearest neighbours in an episodic memory, and the life-long part multiplies it by a factor from the error of a random network distillation predictor, clipped above at five (Section 2, Eqs. (1), (2) and (3)).
- The controllable state is the output of an embedding network trained with a self-supervised inverse dynamics objective, to predict from two consecutive observations the action taken between them, so that the novelty signal ignores the parts of the observation that the agent cannot control (Section 2, "Embedding network").
- A family of $32$ policies is learned with one universal value function approximator, each policy maximising the augmented reward with its own weight of the intrinsic reward and its own discount factor, so that the exploitative policy, whose weight is zero, shares its weights with the exploratory ones (Section 3, "Proposed architecture"; Appendix A).
- On the six hard exploration games of the Arcade Learning Environment the agent is on par with or above the best published baselines, and it is the first method without privileged information to obtain a positive score on Pitfall!, with the single-policy agent with random network distillation reaching $15{,}200$ (Section 4.2, Table 1).
- Over all 57 Atari games the agent reaches a median human normalised score of $1354.4\%$ and is above the human benchmark on 51 of them, while the base agent R2D2 reaches $1920.6\%$; the abstract gives the median as $1344.0\%$ (Abstract; Section 4.2, "Results on all Atari 57 games").
- In the Random Disco Maze, where the colour of every wall fragment changes at every step, the agent with a learned embedding explores far more of the maze than the same agent with a fixed random projection or than a random network distillation baseline, and its policy resembles depth-first search (Section 4.1, Fig. 2).

## Limits

- The paper's main comparison on all 57 games is a median human normalised score, which is lower than that of R2D2; the agent is worse than R2D2 on some dense reward games, among them Breakout and Beam Rider (Section 4.2, Table 2).
- The agent consumes a large amount of simulated experience, several days of wall-clock time, which the paper names as the price of its performance and leaves data efficiency to future work (Section 5).
- The exploration bonus assumes that the controllable state can be learned from two consecutive observations; the paper notes that this may fail where the consequences of an action take more than two steps to appear (Section 5).
- The weight of the intrinsic reward depends on the scale of the extrinsic reward, so that environments with different reward scales may need different values, and the paper does not adapt it (Section 5).
