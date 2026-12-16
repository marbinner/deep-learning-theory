---
type: paper
title: "Towards Provable Emergence of In-Context Reinforcement Learning"
authors: [Jiuqi Wang, Rohan Chandra, Shangtong Zhang]
year: 2025
venue: "Advances in Neural Information Processing Systems (NeurIPS) 2025"
arxiv: "2509.18389"
summary: "Studies a linear transformer pretrained for policy evaluation by multi-task temporal-difference or Monte Carlo updates, showing that in-context TD parameters converge to the true value and minimize the expected-update loss."
review: draft
---

## What it shows

- Studies policy evaluation in an infinite-horizon discounted Markov decision process (reduced to a Markov reward process by fixing the policy) with a linear transformer that uses linear self-attention and a sparse parameterisation, including a looped transformer whose layers share one parameter pair (Sections 3 and 5).
- Proves that with the in-context TD parameters and a prompt built from enumerated states, expected next features and rewards, the deep transformer's prediction converges to the true value of the query state as depth goes to infinity (Section 4, Theorem 1).
- Proves that the in-context TD parameters make the norm of expected update loss tend to zero, so they are a global minimizer in the limit of depth, for multi-task TD and for multi-task Monte Carlo pretraining (Theorem 2 and Corollary 1).
- Reports experiments on Boyan's chain where the mean squared value error falls with context length and trained parameters approach the in-context TD parameters for both pretraining methods (Section 6).

## Limits

- The analysis assumes linear attention and a prompt that enumerates all states and their expected next features, which the authors note is hard to realise in continuous-state environments (Section 7).
- The experiments are small-scale, and the paper studies policy evaluation rather than control (Sections 6 and 7).
