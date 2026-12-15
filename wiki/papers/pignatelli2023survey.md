---
type: paper
title: "A Survey of Temporal Credit Assignment in Deep Reinforcement Learning"
authors: [Eduardo Pignatelli, Johan Ferret, Matthieu Geist, Thomas Mesnard, Hado van Hasselt, Olivier Pietquin, Laura Toni]
year: 2024
venue: "Transactions on Machine Learning Research"
arxiv: "2312.01072"
summary: Surveys temporal credit assignment in deep reinforcement learning, including delayed reinforcement and the difficulty of ignoring irrelevant decisions between a remote action and its delayed outcome.
review: draft
---

## What it shows

- Organises temporal credit assignment by properties of the decision process, including depth, density and breadth, and surveys reward redistribution, eligibility traces, value-based and model-based methods (Sections 3 to 6).
- Distinguishes two sources of delayed effects: a long causal chain of later actions that leads to the outcome, and delayed reinforcement, where the outcome is observed after a long horizon and later decisions do not significantly influence it (Section 5.1).
- States that the main challenge of delayed reinforcement is to ignore the series of irrelevant decisions between the remote action and the delayed outcome and assign credit to the action responsible for it (Section 5.1).
- Notes that most credit-assignment methods rely on temporal recency and that there is no formal agreement in the literature on how to diagnose delayed effects (Section 5.1).

## Limits

- The survey reviews and organises existing methods; it does not give a sample-complexity theorem for delayed reinforcement as a function of the number of intervening irrelevant decisions.
- Its distinction between delayed effects and other credit-assignment obstacles is qualitative, and it states that there is no formal agreement in the literature on how to diagnose the presence of delayed effects.
