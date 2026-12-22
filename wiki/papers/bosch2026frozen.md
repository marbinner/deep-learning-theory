---
type: paper
title: "A Frozen Gaussian Comparison for High-Dimensional Training Dynamics"
authors: [David Bosch]
year: 2026
venue: arXiv preprint
arxiv: "2612.20275"
summary: Compares gradient descent on Gaussian data with its mean-field limit at an error of one over the square root of the sample size for a fixed number of steps, and gives a condition under which the limit holds at all later times.
review: draft
---

## What it shows

- Studies the training of one weight vector on a fixed Gaussian data matrix, with a loss on each example and a penalty on each weight. Labels and initial weights are independent of the data matrix (Sections 3 and 7.1).
- Writes the whole trajectory as a stationary point and interpolates between the Gaussian matrix and a simpler comparison problem whose order parameters are frozen at the values of [[Dynamical mean-field theory]] (Section 5, Theorem 5.4).
- Proves that for a fixed number of steps of full-batch gradient descent the correlations and responses are within a constant over $\sqrt{n}$ of their mean-field values, for losses and penalties that need not be convex (Theorem 7.5).
- Proves the same for SGD whose batches are a fixed fraction of the examples, and for steps that see only some of the input coordinates, as with dropout on the inputs (Theorem 7.10).
- Proves that if, after some fixed step, the run is in a region where the objective is strongly convex and has a small enough gradient, then gradient descent converges at a rate that does not depend on the dimension, and the limits of long time and of large dimension can be exchanged (Theorem 8.1). It gives a test of this condition on the mean-field solution (Proposition 8.3).
- Treats gradient flow in continuous time for convex losses (Sections 9 and 10).
- Every theorem, lemma, proposition and corollary is formalized in Lean 4, according to the author, except facts taken from the literature.

## Limits

- The constants grow with the number of steps, so the error bound does not cover a number of steps that grows with the dimension.
- Labels that depend on the data through anything but a linear teacher are not covered (Section 11.2).
- The predictor has one weight vector. Networks with several units are not treated.
- The condition of the long-time theorem is an assumption on the run. The paper checks it numerically in one example. In a second its test fails although the run is stable, and in a third the condition itself seems to fail as the dimension grows (Remark 8.4).
- The author states that large language models were used extensively in the derivations, the text and the formalization. This note does not check the formal proof.
