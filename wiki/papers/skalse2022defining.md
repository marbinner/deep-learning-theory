---
type: paper
title: "Defining and Characterizing Reward Hacking"
authors: [Joar Skalse, Nikolaus H. R. Howe, Dmitrii Krasheninnikov, David Krueger]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2209.13085"
summary: Gives a formal definition of reward hacking as a pair of reward functions that order two policies differently, and shows that non-trivial unhackable proxies exist only on policy sets that contain no open set.
review: draft
---

## What it shows

- A pair of reward functions is **hackable** relative to a policy set and an environment when two policies in the set are ordered one way by one reward and the other way by the other reward (Definition 1, Section 4.2). Unhackability is symmetric and not transitive; the constant reward is unhackable with respect to every reward.
- A **simplification** is the asymmetric case in which one reward only collapses distinctions of the other, replacing inequalities by equalities and never reversing them (Definition 2, Section 4.2).
- If a policy set contains an open set of policies, any pair of reward functions that are unhackable and non-trivial on it are equivalent on it (Theorem 1, Section 5.1). Since the set of all stationary policies contains the policies that take every action with positive probability, which is open, the same holds for the set of all stationary policies (Corollary 1).
- The same conclusion holds for the sets of nearly optimal policies, those within a fixed value of the optimum, and of nearly deterministic policies, those that take some action with probability at least a fixed threshold in every state; both sets contain open sets (Corollary 2).
- On a finite policy set, by contrast, a non-trivial unhackable partner always exists: for any finite policy set with two policies that differ in their state-action visit counts, and any reward function, there is a non-trivial reward that is unhackable with it and not equivalent to it (Theorem 2, Section 5.2). Necessary and sufficient conditions for a non-trivial simplification are given by the dimension of the span of the differences of visit counts within the level sets of the reward (Theorem 3).
- The paper's motivating example is a cleaning robot with three rooms whose reward is a vector over the rooms; overlooking a room or a detail of the reward gives a proxy that is hackable unless the omitted details are never worth as much together as a detail that is kept (Section 2).

## Limits

- The analysis is for finite Markov decision processes and Markov reward functions (Section 4.1 and Section 6.1).
- Hackability is a strict, symmetric condition: it counts a pair of policies as hacking evidence in both directions, including the unconcerning one in which a policy has low proxy reward and high true reward, and it says nothing about how likely an optimizer is to find the pair. The authors say that hackability is far from a guarantee of hacking and that empirical work is needed on when hacking occurs (Section 6.1).
- The characterization of infinite policy sets is incomplete: the paper gives examples of infinite sets that do and do not admit non-trivial simplifications without characterizing them in general (Section 5.3 and Section 6.1).
- The results say nothing about the path an optimizer takes through policy space; the authors make no assumption about it (Section 1).
- The NeurIPS 2022 proceedings publish the paper as "Defining and Characterizing Reward Gaming"; this note follows the title and identifier of the arXiv version, which this page cites.
