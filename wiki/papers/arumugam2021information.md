---
type: paper
title: "An Information-Theoretic Perspective on Credit Assignment in Reinforcement Learning"
authors: [Dilip Arumugam, Peter Henderson, Pierre-Luc Bacon]
year: 2021
venue: "Workshop on Biological and Artificial Reinforcement Learning (NeurIPS 2020)"
arxiv: "2103.06224"
summary: Argues that reward sparsity is not the cause of hard credit assignment and defines information sparsity through the mutual information between actions and returns given states.
review: draft
---

## What it shows

- Argues that adding a constant to a sparse reward leaves the optimal policy and the credit-assignment difficulty unchanged, so reward sparsity is not itself a hardness measure (Section 1).
- Defines the information between the action and the return conditioned on the state as an expectation over state-action pairs of a Kullback-Leibler divergence, and calls an MDP information-sparse when this quantity is at most a small threshold for every initial policy (Section 3, Definition 1).
- Proposes information-theoretic quantities for measuring the credit of a state-action pair, including conditional mutual information between the return and a single step given the rest of the trajectory (Proposition 1) and given the past trajectory (Proposition 2) (Section 4).

## Limits

- The paper gives definitions and proposals for measuring credit; it does not prove a sample-complexity bound, an algorithm with a regret guarantee, or a result as a function of delay length.
- The information-sparsity definition concerns the whole MDP and current policy class, not the number of intervening decisions between a remote action and its reward.
