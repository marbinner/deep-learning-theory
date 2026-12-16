---
type: paper
title: "The committee machine: Computational to statistical gaps in learning a two-layers neural network"
authors: [Benjamin Aubin, Antoine Maillard, Jean Barbier, Florent Krzakala, Nicolas Macris, Lenka Zdeborová]
year: 2019
venue: "Journal of Statistical Mechanics: Theory and Experiment 2019 (124023); presented at NeurIPS 2018"
arxiv: "1806.05451"
doi: 10.1088/1742-5468/ab43d2
summary: "Proves the replica formula for the free entropy of the committee machine in the teacher-student setting, and designs an approximate message passing algorithm that exposes a computational-to-statistical gap."
review: draft
---

## What it shows

- A proof, by adaptive interpolation, that the free entropy of the committee machine in the teacher-student setting converges to the replica-symmetric formula of the statistical-physics literature, under a technical assumption.
- An approximate message passing (AMP) algorithm for the model, with a state evolution that tracks its overlap with the teacher; for many hidden neurons, in the regime where the sample complexity is of order $K$ — with AMP failing to reach the optimum at least for sample complexity below order $K^2$ — AMP stays at a plateau while the optimal error decays, which the authors read as evidence of a computational-to-statistical gap.

## Limits

- The proof rests on hypotheses (H1), (H2), (H3) and a technical Assumption 1; the paper's own footnote says that a later improvement of the adaptive interpolation method for finite-rank models circumvents this hypothesis (refs [35, 36]).
- The computational gap is argued from the failure of AMP, which is conjectured to be optimal among polynomial algorithms, not proved against all algorithms.
- The scaling $K/n = \Theta(1)$, the hidden layer of the same order as the input dimension, is left open, and the source says it is challenging even for the non-rigorous replica method.
