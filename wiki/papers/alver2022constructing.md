---
type: paper
title: "Constructing a Good Behavior Basis for Transfer using Generalized Policy Updates"
authors: [Safa Alver, Doina Precup]
year: 2022
venue: "ICLR 2022"
arxiv: "2112.15025"
summary: "Shows that under deterministic transitions and independent features, a set of as many policies as features suffices for generalized policy improvement on every linear reward."
review: draft
---

## What it shows

- Formalizes generalized policy evaluation and improvement with successor features for a family of tasks whose rewards are linear in a fixed feature vector (Section 2, Equations (1) to (5)).
- Defines a set of independent features, requiring each feature to be zero at initial transitions and reachable along a trajectory that visits no other feature, and a set of independent policies whose trajectories keep every other feature at its initial value (Section 3, Definitions 1 and 2).
- Proves that if the transition function is deterministic, the features are independent, and the policies are a set of independent policies, then generalized policy improvement with that set of as many policies as features maximizes the expected total reward for every linear task (Section 3, Theorem 1 and Appendix A).
- Gives an iterative algorithm that learns one policy per feature and reports experiments in a two-dimensional item-collection environment, including a nonlinear downstream task (Sections 4 and 5).

## Limits

The theorem assumes deterministic transitions and independent features; the source notes that sets of independent policies need not exist with stochastic transitions, and that the objective is the expected total reward of Equation (6), which the source says cannot capture the optimality of the generalized policy improvement policy in every respect. The guarantee is for rewards in the linear span of the features.
