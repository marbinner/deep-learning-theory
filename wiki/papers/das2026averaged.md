---
type: paper
title: "Averaged Annealed Markov Chains Achieve the Algorithmic Threshold for Tensor PCA, Part I: Glauber Dynamics"
authors: ["Aniket Das", "Tselil Schramm"]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.16705"
summary: "Shows that a local Markov chain that is annealed and averaged over time finds a planted tensor from a random start at the signal at which the best known polynomial-time methods work."
review: draft
---

## What it shows

One noisy tensor with a planted sign vector is given. Glauber dynamics runs first at a high temperature, where the average of the visited states points weakly to the planted vector. This average is then the start of a run at a lower temperature. The method finds the planted vector in polynomial time above the threshold of the known polynomial-time algorithms.

## What it leaves open

- **Section 1.3** asks whether annealing alone, without the average over time, can reach this threshold under a suitable temperature schedule. The authors believe that it cannot. They write that a proof appears to be beyond the existing lower-bound arguments.

## Limits

- The guarantee needs a signal above the threshold by a large enough constant factor.
- The method uses the whole tensor in every step. It is not a method that sees each example once.
