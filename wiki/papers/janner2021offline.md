---
type: paper
title: "Offline Reinforcement Learning as One Big Sequence Modeling Problem"
authors: [Michael Janner, Qiyang Li, Sergey Levine]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.02039"
doi:
summary: "Models the joint distribution of states, actions and rewards as a Transformer sequence model over discretized trajectory tokens, and plans with a beam search that scores candidates by cumulative reward."
review: draft
---

## What it shows

- Introduces the Trajectory Transformer: a Transformer decoder trained by teacher forcing on interleaved, autoregressively discretized sequences of states, actions and rewards (Sections 3 and 3.1).
- Plans with beam search over the model: likelihood-maximizing for imitation, anti-causally conditioned on a future goal state for goal-reaching, and with transitions scored by cumulative reward plus a Monte Carlo reward-to-go estimate for offline RL (Section 3.2).
- Reports that the model is a more reliable long-horizon predictor than a feedforward Gaussian dynamics model ensemble, even with a Markovian context window in fully-observed environments (Section 4.1).
- Reports performance on par with or better than prior offline RL methods on D4RL locomotion, and, combined with an IQL Q-function as a search heuristic, outperforming all prior methods on sparse-reward AntMaze (Section 4.2, Tables 1 and 2).

## Limits

- The authors note that prediction with the Transformer is slower and more resource-intensive than with single-step models, which precludes real-time control and makes online RL unwieldy, and that discretizing continuous data in principle bounds the prediction precision (Section 5).
