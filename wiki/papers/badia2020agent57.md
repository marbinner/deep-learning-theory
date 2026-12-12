---
type: paper
title: "Agent57: Outperforming the Atari Human Benchmark"
authors: ["Adrià Puigdomènech Badia", "Bilal Piot", "Steven Kapturowski", "Pablo Sprechmann", "Alex Vitvitskyi", "Zhaohan Daniel Guo", "Charles Blundell"]
year: 2020
venue: "International Conference on Machine Learning 2020 (PMLR 119:507-517)"
arxiv: "2003.13350"
summary: "Introduces Agent57, the first deep RL agent that outperforms the human benchmark on all 57 Atari games, by a family of policies with an adaptive choice of which to prioritise."
review: draft
---

## What it shows

- Agent57 outperforms the standard human benchmark on all 57 Atari games of the Arcade Learning Environment, the first deep RL agent to do so, with a capped mean human normalized score of $100.00$ and more games above the human than the model-based MuZero and the model-free [[R2D2]] (Abstract, Section 4, Table 1).
- The agent is an improvement over Never Give Up (NGU): it keeps NGU's family of policies with different discount factors and its intrinsic reward, but splits the Q-network into separate extrinsic and intrinsic parts and replaces the uniform choice of policy with a per-actor meta-controller (Sections 1, 3.1 and 3.2).
- The Q-network is parameterised as the sum of an extrinsic and an intrinsic part, two recurrent networks of identical architecture each trained on its own transformed Retrace loss but sharing one greedy target policy; this split lets each network adapt to the scale and the variance of its own reward (Sections 3.1 and 4).
- A per-actor non-stationary bandit, solved with a simplified sliding-window upper-confidence-bound method on the undiscounted extrinsic episode return, chooses which policy each actor follows at the start of each episode (Section 3.2).
- The benchmark is beaten in a long-tailed fashion: the first $5$ billion frames pass the human benchmark on $51$ games, the hard exploration games such as Montezuma's Revenge, Pitfall! and Private Eye come after that, and Agent57 passes Skiing, a problem of long-term credit assignment, after $78$ billion frames (Section 4, Fig. 3).

## Limits

- The evaluation is on 57 Atari games with the human benchmark as the reference; the paper does not evaluate beyond this benchmark, and the Agent57 results are means over six seeds with large variance on some games (Sections 4 and 5).
- Agent57 uses a great amount of computation and scales with it, as NGU does; the paper does not report the wall-clock cost against the baselines and points to data efficiency as an open direction (Section 5).
- The paper reports ablations of each improvement — the separate-network parameterisation, the longer backprop window and the meta-controller — but on a ten-game challenging set rather than on all 57 games (Sections 4.2 to 4.4).