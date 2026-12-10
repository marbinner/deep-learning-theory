---
type: paper
title: "Approximation by superpositions of a sigmoidal function"
authors: ["G. Cybenko"]
year: 1989
venue: "Mathematics of Control, Signals, and Systems"
doi: 10.1007/BF02551274
summary: "Proves that finite sums of a continuous sigmoidal activation of affine functions are dense in the continuous functions on the unit cube."
review: draft
---

## What it shows

- **Theorem 1.** If the activation is continuous and discriminatory, then finite sums of an output weight times the activation of an affine function of the input are dense in the continuous functions on the unit cube in the supremum norm.
- **Lemma 1.** Every bounded measurable sigmoidal activation is discriminatory, and so every continuous sigmoidal activation is.
- **Theorem 2.** If the activation is any continuous sigmoidal function, then finite sums of that form are dense in the continuous functions on the unit cube.
- **Theorem 3.** For the decision function of any finite measurable partition of the unit cube, a finite sum of that form agrees with it except on a set of arbitrarily small measure.

## Limits

- The results are existence statements: the proof chooses the weights and thresholds, and says nothing about how many terms are needed or whether training finds them. The discussion names the number of terms and the properties of the target that decide it as questions that remain open.
- The approximation is on the unit cube, in the supremum norm; the paper does not state a rate.
- The activation is continuous and sigmoidal; the paper notes that monotonicity is not required.
