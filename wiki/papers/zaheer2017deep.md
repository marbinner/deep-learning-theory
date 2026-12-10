---
type: paper
title: "Deep Sets"
authors: ["Manzil Zaheer", "Satwik Kottur", "Siamak Ravanbakhsh", "Barnabas Poczos", "Ruslan Salakhutdinov", "Alexander Smola"]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1703.06114"
summary: "Characterizes permutation-invariant functions on sets as a sum of per-element features followed by an output map, and builds the Deep Sets architecture on that form."
review: draft
---

## What it shows

- A function on sets whose elements come from a countable universe is permutation invariant if and only if it is a sum of per-element features followed by an output map (Theorem 2).
- For a fixed set size and elements in a compact subset of a Euclidean space, every continuous permutation-invariant function is approximated arbitrarily well by the same form with continuous maps (Theorem 9 of Appendix A).
- A linear layer that is permutation equivariant must have all off-diagonal weights tied and all diagonal weights equal (Lemma 3).

## Limits

- The decomposition of Theorem 2 uses maps that need not be continuous, and the paper itself only proves the uncountable case for sets of fixed size; for sets of all sizes it states a conjecture rather than a theorem (Appendix A). [[wagstaff2019limitations]] shows that the countable-case construction cannot in general be made continuous.
- The results are about which functions are representable; the paper does not show that training finds the decomposition.
- The experiments on population statistics, point clouds, set expansion and outlier detection are empirical demonstrations, not consequences of the theorems.
