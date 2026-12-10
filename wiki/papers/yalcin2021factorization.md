---
type: paper
title: "Factorization Approach for Low-complexity Matrix Completion Problems: Exponential Number of Spurious Solutions and Failure of Gradient Methods"
authors: [Baturalp Yalcin, Haixiang Zhang, Javad Lavaei, Somayeh Sojoudi]
year: 2021
venue: "arXiv preprint"
arxiv: "2110.10279"
summary: Constructs matrix completion instances with a unique global solution and exponentially many spurious local minima in the factorized objective, on which gradient methods fail with high probability.
review: draft
---

## What it shows

- Defines a class of low-complexity matrix completion problems, induced by a block measurement pattern from a connected non-bipartite graph, whose positive semidefinite rank-$r$ ground truth is the unique global solution and can be recovered in polynomial time by graph-theoretic algorithms (Definitions 1 and 2, Proposition 1, Section 2.1).
- Proves that for a connected non-bipartite graph with a maximal independent set of $s$ vertices, each of which has a self-loop, some instance in that class has at least $2^s - 2$ spurious local minima in the Burer–Monteiro factorization with the squared loss; since $s$ can be the number of vertices minus one, an instance can have $2^{D-1} - 2$ of them (Theorem 1 and Corollary 1, Section 2.3).
- Shows that the construction extends to rank $r$, with at least $2^{D-2r} - 1$ equivalence classes of spurious solutions for some instance, and that an instance can have a spurious local minimum even when all but $2r$ entries are observed (Theorem 2 and Corollary 3, Section 2.4).
- Proves that for the rank-one case most gradient-based methods from a random initialization converge to a spurious local minimum with probability at least one minus a constant times $2^{-D/2}$ (Theorem 4, Section 5).

> [!notation]
> - $D$ — the side length of the matrix.
> - $s$ — the number of vertices in a maximal independent set of the graph that induces the observation pattern.
> - $r$ — the rank of the ground truth matrix.

## Limits

The instances are constructed, and the result is a statement that the factorization approach can fail, not that it fails on every problem outside the restricted isometry property. The constructions are for a deterministic measurement pattern and a positive semidefinite ground truth; the paper states that its instances satisfy the incoherence condition with a constant parameter. The number of spurious local minima is a property of the objective, and the statement about gradient methods is proved for the rank-one case and observed in experiments for higher rank.
