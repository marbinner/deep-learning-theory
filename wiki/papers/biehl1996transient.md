---
type: paper
title: "Transient dynamics of on-line learning in two-layered neural networks"
authors: [Michael Biehl, Peter Riegler, Christian Wöhler]
year: 1996
venue: "Journal of Physics A: Mathematical and General 29(16), 4769-4780"
doi: 10.1088/0305-4470/29/16/005
summary: "Derives the length of the plateau of online gradient descent in two-layer teacher-student networks from the linearized equations of the overlaps, with its logarithmic dependence on the start and on the input dimension."
review: draft
---

## What it shows

- Studies online gradient descent in two-layer networks that learn a network of the same kind, through the closed equations of the overlaps for a large input dimension (Section 1, Eq. (4)).
- Linearizes the equations at the plateau. The length of the plateau is the inverse of the largest growth rate times the logarithm of a constant over the initial deviation. Two starts differ in this length by the logarithm of the ratio of their deviations over the growth rate (Eqs. (11) and (12)).
- The overlaps of random weights with the teacher are of the order of one over the root of the input dimension. So the plateau gets longer with half the logarithm of the dimension over the growth rate (Eqs. (17) and (18)). The limit of infinite dimension taken first misses this (Section 2.2.2).
- Finds several plateau states and how they depend on the learning rate (Section 3).

## Limits

- A derivation in the style of physics with simulations in dimension 1,000, averaged over 25 runs, and single runs in dimension 2,000. No bound on the error.
- The dimension enters through the start only. The noise of the steps, and the law of the length over runs, are not treated.

## Remarks

- Read in the preprint WUE-ITP-96-003 of the University of Würzburg, from which the equation numbers are taken.
