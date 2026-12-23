---
type: paper
title: "No-Regret Learning in Games is Turing Complete"
authors: [Gabriel P. Andrade, Rafael Frongillo, Georgios Piliouras]
year: 2022
venue: "Proceedings of the 24th ACM Conference on Economics and Computation (EC 2023)"
arxiv: "2202.11871"
summary: "Proves that there is a matrix game on which the replicator dynamics, a standard learning rule, simulates every Turing machine, so that it can be undecidable whether learning reaches a given set of strategies."
review: draft
---

## What it shows

- **A game that computes (Theorem 1).** There is a payoff matrix for which the replicator dynamics can simulate any Turing machine. The machine halts if and only if the solution from a start that belongs to its input reaches a certain set.
- **Consequence (Corollary 2).** For such games it is undecidable whether the learning reaches a given set.
- **How.** A polynomial vector field on a sphere in 18 dimensions that simulates Turing machines was known from work on fluids. It is put into the replicator dynamics with the method of [[andrade2021learning]].
- **Steps of finite size (Theorem 2).** By the introduction, the multiplicative weights algorithm can simulate any Turing machine for a bounded time.

## Limits

- As in the earlier paper, the learning rule is not the gradient flow of one loss.
- What is said here was read in version 1 on arXiv: the abstract, Section 1, and Sections 3 and 4.1. The result on fluids that it uses was not read.
