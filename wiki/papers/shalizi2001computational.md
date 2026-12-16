---
type: paper
title: "Computational Mechanics: Pattern and Prediction, Structure and Simplicity"
authors: ["Cosma Rohilla Shalizi", "James P. Crutchfield"]
year: 2001
venue: "Journal of Statistical Physics 104:816-879"
arxiv: "cond-mat/9907176"
doi: "10.1023/A:1010388907793"
summary: "Defines causal states as equivalence classes of pasts with the same conditional distribution of futures and proves they form the unique minimal sufficient statistic for predicting a stationary stochastic process."
review: draft
---

## What it shows

- Defines a process's causal states as the equivalence classes of past histories that induce the same conditional distribution over all future sequences, and shows the past and future are conditionally independent given the causal state (Definition 5 and Lemma 2).
- Proves that the causal states are maximally prescient among all rival state partitions: for every rival state and every horizon, the conditional entropy of the future is no smaller than given the causal state (Theorem 1), and hence the causal states are sufficient statistics for predicting futures of any length (Corollary 1).
- Proves that among prescient rivals the causal states have minimal statistical complexity (Theorem 2), that they are minimal sufficient statistics in the usual sense of being a function of every other sufficient statistic (Remark 3), and that any prescient rival with the same statistical complexity is related to the causal states by an almost surely invertible relabeling on histories of positive measure (Theorem 3).
- Introduces the statistical complexity of a process as the entropy of its causal state and interprets it as the average historical memory the optimal predictor must store (Definition 12).

## Limits

- The framework is stated for discrete-valued, discrete-time stationary stochastic processes (Section III.1); the causal state set can be finite, countably infinite, a continuum, or more complicated, and is not assumed finite (Definition 5).
- The results concern the minimal predictive state of a known process, not whether finite-sample next-token training recovers it.
- The paper does not give a general finite-sample learning guarantee for recovering causal states from data.
