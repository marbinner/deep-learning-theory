---
type: paper
title: "Introduction to Online Convex Optimization"
authors: [Elad Hazan]
year: 2022
venue: "MIT Press, Second Edition"
arxiv: "1909.05207"
aliases: [Hazan 2019]
summary: "A textbook on online convex optimization: regret against an adversarial sequence of convex losses, online gradient descent and its matching lower bound, and the reduction of online convex optimization to statistical learning."
review: draft
---

## What it shows

- Sets up online convex optimization as a game in which a player chooses a point in a convex feasible set, a convex cost function is revealed, and the player is measured by regret against the best fixed point in hindsight (Chapter 1, and Section 2.1 for the bounded convex set of diameter `D` and the bound `G` on subgradients).
- States the Hedge algorithm for prediction with expert advice and proves a regret bound in terms of the number of experts and of steps when losses are non-negative (Section 1.3.3, Theorem 1.5).
- States online gradient descent with step sizes `D/(G sqrt(t))` and proves a regret bound of order `D G sqrt(T)` (Chapter 3, Theorem 3.1), and states a matching worst-case lower bound of order `D G sqrt(T)` for any online convex optimization algorithm (Theorem 3.2).
- Gives the online-to-batch reduction: a low-regret online convex optimization algorithm run on i.i.d. examples produces an averaged hypothesis whose error exceeds that of the best hypothesis in the class by the average regret plus a concentration term, with high probability (Chapter 9, Algorithm 29 and Theorem 9.5).

## Limits

- The lower bound of Theorem 3.2 is stated for arbitrary convex costs in the worst case, and the text gives a proof sketch and leaves the details as exercises (Section 3.2). The theorem adds that it holds even when the cost functions are drawn from a fixed stationary distribution.
- The high-probability bound of Theorem 9.5 assumes a convex hypothesis class, a convex loss, and a loss bounded in $[0, 1]$; the boundedness is stated at the start of the proof (Section 9.2.2).
- The manuscript carries an arXiv note that its text overlaps with arXiv:1909.03550; the notes in this wiki take statements from it as the record of arXiv:1909.05207 shows it.
