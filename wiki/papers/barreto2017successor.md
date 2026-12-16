---
type: paper
title: "Successor Features for Transfer in Reinforcement Learning"
authors: [André Barreto, Will Dabney, Rémi Munos, Jonathan J. Hunt, Tom Schaul, Hado van Hasselt, David Silver]
year: 2017
venue: "NIPS 2017"
arxiv: "1606.05312"
summary: "Introduces successor features and generalized policy improvement, giving transfer bounds for reward families that are linear in fixed features."
review: draft
---

## What it shows

- Defines successor features of a policy for a reward family whose rewards are linear in a feature vector, so that the action-value function for every weight vector in the family is an inner product of the weight and the successor features (Section 3, Equations (2) and (3)).
- States and proves generalized policy improvement: greedily acting with respect to the maximum of approximate action-value functions of several policies is at least as good as every one of them up to a penalty of twice the approximation error over one minus the discount (Section 4.1, Theorem 1).
- Specializes this bound to a set of tasks in a linear reward family: the suboptimality in a new task is bounded by twice the distance between the new weight vector and the nearest weight vector of a trained task, plus approximation error, times the maximum feature norm over one minus the discount (Section 4.2, Theorem 2).
- Evaluates successor-feature transfer in a four-room navigation environment with changing object rewards and in a simulated two-joint reacher arm with twelve target regions, training on four (Section 5 and Appendix B).

## Limits

The guarantee of Theorem 2 is relative to the nearest trained weight vector and becomes exact only when the trained weight vectors cover the target weight or the approximation error vanishes. Successor features for a linear reward family are exact only for rewards in the linear span of the features; the theorem does not cover rewards outside that span or bound the number of tasks needed to cover a continuous weight set at a given tolerance.
