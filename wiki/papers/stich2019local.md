---
type: paper
title: "Local SGD Converges Fast and Communicates Little"
authors: ["Sebastian U. Stich"]
year: 2019
venue: "International Conference on Learning Representations (ICLR) 2019"
arxiv: "1805.09767"
summary: Proves that local SGD, which averages the iterates of parallel workers only every so many steps, converges at the rate of minibatch SGD on smooth strongly convex objectives.
review: draft
---

## What it shows

- Defines local SGD as `K` parallel sequences that each take a stochastic gradient step, with all sequences replaced by their average at the steps in a synchronization set, and defines the gap of that set as the largest number of steps between two synchronizations (Section 2, Eq. (4) and Definition 2.1).
- Proves that for an `L`-smooth and `\mu`-strongly convex objective, with bounded gradient variance and bounded second moment of the stochastic gradient, using decreasing stepsizes `4/[\mu(a+t)]` with `a>\max\{16L/\mu,H\}`, the average of the local iterates has the error bound of Eq. (5) in terms of the number of workers `K`, the number of steps `T` and the gap `H` (Theorem 2.2).
- Reads the rate of that bound: local SGD achieves a linear speedup in the number of workers `K` and the per-worker batch size `b`, and needs `H=O(\sqrt{T/(Kb)})` to keep it, which reduces the communication rounds by a factor `O(\sqrt{T/(Kb)})` against parallel minibatch SGD (Section 2.2, after Corollary 2.3).
- States the same result for an asynchronous implementation in which workers synchronize with the server at different times (Theorem 5.1).
- Reports a numerical experiment on binary logistic regression with an l2 penalty on the w8a dataset, measuring the speedup of local SGD against SGD on one machine for several numbers of workers and gaps (Section 4).

## Limits

- The theorem assumes strong convexity, which the training objectives of deep networks do not have.
- The rate is stated for one objective that every worker estimates by sampling from the same training set; it assumes no disagreement between workers' objectives (Theorem 2.2 and its variance condition).
- The theorem does not recover one-shot averaging, the case `H=T`; the paper says so and notes that convergence holds only for `H=o(T)`, at a lower rate (Section 2.2, "Extreme Cases").
- The constants in Eq. (5) are not optimized, and the paper states the asymptotic consequence separately (Corollary 2.3).
