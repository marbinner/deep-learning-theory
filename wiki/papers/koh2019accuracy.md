---
type: paper
title: "On the Accuracy of Influence Functions for Measuring Group Effects"
authors: [Pang Wei Koh, Kai-Siang Ang, Hubert H. K. Teo, Percy Liang]
year: 2019
venue: "Advances in Neural Information Processing Systems 32"
arxiv: "1905.13289"
summary: Compares the estimated effect of removing a group with retraining and asks when an influence estimate can rank groups despite large errors in magnitude.
review: draft
---

## What it shows

- Section 2 distinguishes a fixed test prediction or loss, for which the first-order estimates add across examples, from the loss on the removed group itself, for which the evaluation set changes with the group.
- Section 3 compares the estimates with retraining for seven ways of constructing groups. The ranks agree closely in Figure 1 even where the estimated sizes are inaccurate.
- Section 4 examines how removing a group changes the curvature of the objective. Section 5 studies groups that arise from labeling functions and from individual annotators.

## Limits

The rank correlations in Figure 1 are measurements for regularized linear classifiers. The paper gives no guarantee that the largest estimated effect identifies the most influential group, or that a similar correlation holds for a deep network.
