---
type: paper
title: "Learning One Representation to Optimize All Rewards"
authors: [Ahmed Touati, Yann Ollivier]
year: 2021
venue: "NeurIPS 2021"
arxiv: "2103.07945"
summary: "Introduces forward-backward representations of reward-free dynamics that encode an optimal policy for every bounded reward, with existence in finite spaces and error bounds."
review: draft
---

## What it shows

- Defines a forward-backward representation as a forward map and a backward map together with a family of policies indexed by a task vector, such that the action-value function for any reward comes from the inner product of the forward map and the reward vector obtained from the backward map (Section 3, Definition 1).
- Proves that a forward-backward representation yields an optimal policy and optimal action-value function for every bounded reward function, and gives an approximation bound proportional to the successor-measure error (Section 3, Theorem 2; Appendix B, Theorems 8 and 9).
- Proves that exact forward-backward representations exist for finite state and action spaces when the representation dimension is at least the number of state-action pairs, and constructs ones of lower dimension for goal-reaching on toric grids (Appendix B.2, Proposition 6 and following example).
- Proposes an unsupervised temporal-difference training loss and reports experiments on discrete and continuous mazes, pixel-based MsPacman and the FetchReach arm (Sections 4 and 5).

## Limits

The exact guarantee requires an exact forward-backward representation, which in finite spaces needs a representation dimension at least the number of state-action pairs in general; with smaller dimension or imperfect training, the source bounds suboptimality by the approximation error of the successor measure rather than eliminating it. The objective and dynamics are fixed; rewards are bounded and the results concern MDPs with discount below one.
