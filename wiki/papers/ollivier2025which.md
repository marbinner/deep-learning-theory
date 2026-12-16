---
type: paper
title: "Which Features are Best for Successor Features?"
authors: [Yann Ollivier]
year: 2025
venue: "arXiv preprint"
arxiv: "2502.10790"
summary: "Characterizes the features maximizing expected regularized successor-feature return for three downstream reward models under large KL regularization."
review: draft
---

## What it shows

- Sets up regularized successor features with a fixed feature map and a reference policy, and defines the regularized return with a KL penalty of a temperature parameter (Section 2, Definitions 1 and 4).
- Defines three models of downstream rewards: random Gaussian rewards, random goal-reaching rewards, and scattered random sparse rewards (Section 3).
- Expresses the expected regularized return of successor features in terms of the advantage kernel of the reference policy, for all three reward models up to error of order one over temperature squared (Section 5, Theorem 8).
- Shows that the features maximizing expected regularized return are the same for the three reward models: the largest eigenfunctions of the advantage kernel weighted by the stationary distribution (Section 5, Corollary 9), and gives explicit forms in deterministic environments for the discount and its limits (Theorems 10 and 12, Proposition 11).
- Shows that the average Bellman gap norm of successor features depends only on the number of independent features and is uninformative about which features are best (Section 4, Proposition 6).

## Limits

All optimality statements hold up to an error of order one over temperature squared under large KL regularization. The source provides no algorithm to learn the optimal features and notes that successor features rely on a linear projection of the reward onto a fixed subspace, so they are exact only on a linear subspace of rewards and do not generalize across environments or dynamics.
