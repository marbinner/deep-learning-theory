---
type: paper
title: "Hierarchical Deep Reinforcement Learning: Integrating Temporal Abstraction and Intrinsic Motivation"
authors: ["Tejas D. Kulkarni", "Karthik R. Narasimhan", "Ardavan Saeedi", "Joshua B. Tenenbaum"]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016), pp. 3675-3683"
arxiv: "1604.06057"
summary: "Introduces h-DQN, a meta-controller over intrinsic goals and a controller over actions, with goals over entities and relations, its model reaching about +400 reward per episode in joint training on Montezuma's Revenge, where DQN scores 0."
review: draft
---

## What it shows

- A hierarchical value function for intrinsically motivated exploration: a meta-controller picks a goal from the state by maximizing expected future extrinsic reward, and a controller takes actions until the goal is reached, maximizing expected future intrinsic reward; the two value functions are deep Q-networks trained at different time scales, the meta-controller's transitions running slower than the controller's (Section 3, Eq. (1)-(2)).
- The internal critic, defined over triples of an entity, a relation and another entity, checks whether the goal is reached and gives the intrinsic reward; on Montezuma's Revenge the goals are parameterized by entity candidates provided by a custom pipeline built for the paper, and the agent still has to learn which of the candidates are worth pursuing as goals (Section 3 and Section 4.2 Setup).
- A two-phase training procedure: the controller is pre-trained on actions while the meta-controller's exploration parameter is set to 1, then both are trained jointly (Section 4.2 Model Architecture and Training).
- Experiments: on a discrete stochastic decision process, hierarchical Q-estimators reach a mean episode reward of about 0.13 where Q-learning converges to a sub-optimal 0.01 (Section 4.1); on the ATARI game Montezuma's Revenge, where a plain DQN scores 0 and Gorila DQN averages 4.16, the two-phase h-DQN's model starts gradually learning to reach the key and open the door to a reward of around +400 per episode in joint training, learning the simpler goals first and the key and bottom ladders later (Section 4.2 Results, Figure 4 of the NIPS 2016 version, Figure 6 of arXiv v2).

> [!notation]
> - $g$ — a goal of the meta-controller: for the controller, a condition on the state that the internal critic checks.

## Limits

The paper reports experiments only; it proves no theorem. The entity candidates on Montezuma's Revenge are provided by a custom pipeline built for the paper rather than discovered from video, and the paper lists as missing to scale up to solve the entire game: automatic discovery of objects from videos to aid the goal parameterization considered, a flexible short-term memory, and the ability to intermittently terminate ongoing options (Section 4.2 Results). The paper does not compare against count-based or curiosity bonuses.