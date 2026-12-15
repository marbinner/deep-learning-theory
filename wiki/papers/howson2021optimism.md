---
type: paper
title: "Optimism and Delays in Episodic Reinforcement Learning"
authors: [Benjamin Howson, Ciara Pike-Burke, Sarah Filippi]
year: 2023
venue: "Proceedings of The 26th International Conference on Artificial Intelligence and Statistics (AISTATS 2023), PMLR 206:6061-6094"
arxiv: "2111.07615"
summary: Gives active and lazy updating meta-algorithms for optimistic model-based episodic reinforcement learning with delayed episode feedback, with an additive regret penalty in the expected delay.
review: draft
---

## What it shows

- Studies episodic finite-horizon MDPs in which the feedback from an episode returns to the base algorithm after a random number of episodes, where the delays are positive, independent, identically distributed with finite mean (Section 3, Assumption 2).
- Introduces active updating, which updates as soon as feedback arrives, and lazy updating, which waits for enough feedback before updating, for any optimistic model-based base algorithm whose exploration bonus bounds its estimation error (Section 1.2, Sections 4.1 and 4.2, Assumption 1).
- Proves that with high probability, for enough episodes and activity parameter at least one, lazy updating has regret at most a factor times the base algorithm's immediate-feedback regret plus an additive term quadratic in the horizon and proportional to the expected delay (Theorem 2).
- Reports experiments on the impact of delay distributions on the regret of optimistic algorithms, agreeing with the additive expected-delay penalty (Section 5).

## Limits

- Delayed feedback here means that the feedback from an episode reaches the learner later; the states, actions and rewards within each episode are not separated from the outcome by intervening decisions as in delayed reinforcement.
- The bounds require optimistic model-based base algorithms and i.i.d. finite-mean delays; the paper gives no lower bound showing the additive delay term is necessary.
- The theorem is stated for episodic finite-horizon MDPs with known bounded rewards; it does not study state dimension or action relevance in a long interval of intervening decisions.
