---
type: paper
title: "The committee machine: Computational to statistical gaps in learning a two-layer neural network"
authors: [Benjamin Aubin, Antoine Maillard, Jean Barbier, Florent Krzakala, Nicolas Macris, Lenka Zdeborová]
year: 2019
venue: "Journal of Statistical Mechanics: Theory and Experiment 2019(12) 124023"
arxiv: "1806.05451"
doi: 10.1088/1742-5468/ab43d2
summary: "Proves the replica formula for the generalization error of a committee machine teacher-student problem under a technical assumption, and finds a hard phase where approximate message passing cannot reach the information-theoretic error."
review: draft
---

The number of samples per input dimension is $\alpha = m/n$, and the teacher and the student each have $K$ hidden units of the committee machine.

## What it shows

- A proof of the replica free-entropy formula for the committee machine in the teacher-student scenario, by the adaptive interpolation method, under a technical unproven assumption (Theorem 3.1 and Assumption 1; the assumption was later removed for finite-rank models).
- An AMP-type algorithm that achieves the optimal generalization error in the large-dimension limit for a wide range of parameters, tracked by state evolution (Sections 1, 4).
- A large hard phase for the committee machine with many hidden neurons: in the regime $\alpha = \Theta(K)$ the generalization error decays asymptotically as $1.25K/\alpha$ information-theoretically, while approximate message passing stays at a poor plateau, and the gap extends to $\alpha < \Theta(K^2)$ (Sections 1, 4, Figure 3).

> [!notation]
> - $\alpha$ — the number of samples per input dimension, $m/n$; the source writes it as `\alpha`. Here it is a ratio of sizes, not a time.

## Limits

- The proof of the replica formula rests on a technical unproven assumption (Assumption 1); that no polynomial-time algorithm closes the gap where approximate message passing fails is "strongly suggested", not proved (Sections 1, 4).
- The teacher is a committee machine (sign activations) with noiseless labels, and the student matches the teacher; the proof does not extend easily to a student with a different number of hidden units, and the regime in which the hidden-layer size grows with the input dimension is left to future work (Section 6).