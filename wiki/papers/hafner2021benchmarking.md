---
type: paper
title: "Benchmarking the Spectrum of Agent Capabilities"
authors: [Danijar Hafner]
year: 2021
venue: "International Conference on Learning Representations (ICLR) 2022"
arxiv: "2109.06780"
summary: "Introduces Crafter, an open-world survival game with pixel observations and 22 achievements that evaluates a wide range of general agent abilities in a single environment."
review: draft
---

## What it shows

- Crafter is an open-world survival game that evaluates a wide range of general agent abilities within a single environment, through 22 achievements that agents unlock during episodes.
- Agents with a provided reward signal (DreamerV2, PPO, Rainbow) reach scores of at most 10.0%, against 50.5% for human experts, so the environment is of appropriate difficulty to drive future research.
- Training DreamerV2 with the reward signal for 50M steps, the paper observes emergent behaviours such as building tunnel systems, bridges and plantations; the abstract also names houses (Section 4.3).

## Limits

- The paper reports baseline scores for the agents it trains — DreamerV2, PPO and Rainbow with rewards, and Plan2Explore, RND and a random agent without (Sections 4.1 and 4.2) — and says that future research is needed to achieve high performance (Section 4.1).
