---
type: paper
title: "The Arcade Learning Environment: An Evaluation Platform for General Agents"
authors: ["Marc G. Bellemare", "Yavar Naddaf", "Joel Veness", "Michael Bowling"]
year: 2013
venue: "Journal of Artificial Intelligence Research, Vol. 47, pages 253-279"
arxiv: "1207.4708"
doi: 10.1613/jair.3912
summary: "Introduces the Arcade Learning Environment, a software framework that turns Atari 2600 games into reinforcement learning environments, and benchmarks learning and planning agents on it."
review: draft
---

## What it shows

- **The platform.** The Arcade Learning Environment (ALE) is a C++ framework built on the Stella emulator that presents each Atari 2600 game as a reinforcement learning problem: by default the observation is a game screen of 160 by 210 pixels with 7-bit pixel values, the action space is the 18 discrete actions of the joystick, the reward is typically the change in the game's score, and an episode runs from a reset until the game ends or a frame limit is reached (Section 2.2). It also saves and restores the state of the emulator, so that the emulator can serve as a generative model for planning (Section 2.2).
- **An evaluation methodology.** The paper proposes tuning an agent on a small set of training games and evaluating it once on unseen test games, and uses five training games and fifty test games (Section 3.1.2). It reports benchmarks for SARSA with linear function approximation, replacing traces and epsilon-greedy exploration, over five feature sets (Section 3.1), and for breadth-first search and UCT planning with the emulator as the model (Section 3.2).
- **Metrics.** It defines normalized scores from a score range, their average, median and distribution, and paired tests over games, because raw scores are not comparable across games (Section 4).

## Limits

- The benchmark agents are baselines of traditional techniques, not deep networks: SARSA($\lambda$) with hand-designed features, and two search methods. The paper reports that learning agents beat the baseline agents in 40 of 55 games, and that the search methods beat both learning agents and baselines in 49 of 55 games (Sections 3.1.3 and 3.2.3).
- The human scores are five-episode averages of one beginner on selected games, and the paper says they are not an exhaustive or accurate human-level benchmark (Section 3.1.2).
- The paper describes the 2013 interface. Later versions of the platform and later game sets are not part of what it states.
