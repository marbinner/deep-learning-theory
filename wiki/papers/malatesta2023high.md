---
type: paper
title: "High-dimensional manifold of solutions in neural networks: insights from statistical physics"
authors: [Enrico M. Malatesta]
year: 2023
venue: "arXiv preprint"
arxiv: "2309.09240"
doi:
summary: "Pedagogic notes on the replica method in the perceptron: the Gardner volume, the replica-symmetric saddle point, the SAT/UNSAT transition, and the geometry of the space of solutions."
review: draft
---

## What it shows

- The Gardner volume of the spherical and binary perceptron on random Gaussian patterns, and the replica computation of its quenched log-volume: the replica trick, the average over the patterns, the overlap matrix as order parameter, and the saddle-point evaluation (Sections 2.1 to 2.4).
- The replica-symmetric ansatz and the entropy that follows from it, with the saddle-point equations for the spherical and binary perceptrons (Section 2.5).
- The SAT/UNSAT transition of the spherical perceptron at zero margin, where the critical load is twice the input dimension, and the formula for general margin obtained by the limit in which the overlap of two replicas goes to one; the notes record that the zero-margin value was proved rigorously by Cover and that the replica-symmetric result fails for the binary perceptron, where a one-step breaking is needed (Section 2.6).
- The local entropy and the Franz-Parisi entropy of the solution space, their computation by the replica method, and what they say about the flatness of the landscape and the onset of algorithmic hardness (Sections 3 and 4).

## Limits

- The notes are a review and a set of lectures, not a proof: the replica computation is presented as a heuristic saddle-point method, and the notes say where the result has been proved and where the replica-symmetric ansatz is wrong (Sections 2.4 to 2.6).
- The setting is synthetic: random Gaussian patterns, the storage problem or a teacher-student setup, and the limit of a large input dimension with the number of patterns per input dimension finite (Sections 1 and 2).
- The later sections report the local-entropy calculations of other papers and their numerical evidence; the notes do not prove the connection between the local-entropy transition and algorithmic hardness (Section 3.2).