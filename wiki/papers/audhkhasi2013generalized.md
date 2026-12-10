---
type: paper
title: "Generalized Ambiguity Decomposition for Understanding Ensemble Diversity"
authors: [Kartik Audhkhasi, Abhinav Sethy, Bhuvana Ramabhadran, Shrikanth S. Narayanan]
year: 2013
venue: "arXiv preprint"
arxiv: "1312.7463"
summary: Proves a decomposition of the loss of an averaged ensemble into the average loss of its members minus a diversity term, exact for squared loss and bounded for any twice-differentiable loss.
review: draft
---

## What it shows

- The **ambiguity decomposition** for squared loss: the squared error of a convex combination of experts equals the weighted average of the squared errors of the experts minus the weighted average of their squared deviations from the combination, pointwise for every input and label (Lemma 2, Eq. (15)).
- A **generalized ambiguity decomposition** for any loss twice-differentiable in the prediction: the ensemble loss is bounded by the weighted average of the members' losses minus a scaled diversity term, plus a curvature term that vanishes when the curvature of the loss is constant, as it is for squared error (Theorem 1, Eq. (28)).
- The decomposition for squared error, absolute error, logistic, exponential and hinge losses, with the curvature bounds `M_{l,\mathcal{B}}` and `m_{l,\mathcal{B}}` computed for each (Section III).
- Simulation and experiments on standard regression and classification data sets that measure how well the generalized decomposition approximates the ensemble loss (Sections IV and V).

## Limits

The ambiguity decomposition is an identity for squared loss, and the generalized version is an upper bound, not an identity, for the other losses; the paper measures the gap between the two on simulations and on five data sets of the UCI repository, reports the gap as zero for squared loss and nonzero for the others, and reports its own bound on the gap as not tight (Sections IV-B and V). The result is about a fixed ensemble of experts; it says nothing about how the experts were trained or why independently trained networks disagree. The paper presents the squared-error case as the ambiguity decomposition of earlier work (Lemma 2) and proves it before extending it.