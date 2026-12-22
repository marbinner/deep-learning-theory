---
type: paper
title: "Efficient Active Learning of Halfspaces: An Aggressive Approach"
authors: [Alon Gonen, Sivan Sabato, Shai Shalev-Shwartz]
year: 2013
venue: "Proceedings of the 30th International Conference on Machine Learning (PMLR 28(1):480-488); the journal version appeared in the Journal of Machine Learning Research, 14(79):2583-2615, 2013, though the arXiv record of this preprint gives its journal reference as 14(Sep):2487-2519, 2013 — the two records disagree about the pages; this wiki quotes the arXiv preprint (arXiv:1208.3561), which is the full version"
arxiv: "1208.3561"
doi:
summary: Makes the aggressive approach to pool-based active learning of halfspaces efficient and practical, with approximation guarantees when the pool is separable with a margin and cases of much better label complexity than the mellow approach.
review: draft
---

## What it shows

- Formalises the aggressive approach to pool-based active learning of halfspaces, in which the learner requests the label only of the instance on which the current candidate hypotheses disagree the most, and gives an approximation guarantee for every approximately greedy learner that outputs an approximate majority vote (Theorem 5), an example on thresholds of an approximately greedy learner without that vote for which no such guarantee holds (Theorem 6; the exact greedy rule is not subject to it, by Theorem 18), and a margin-dependent guarantee for the halfspace algorithm ALuMA (Lemma 7, Lemma 8, Corollary 9, Section 4).
- Shows that the aggressive approach can be made efficient and practical, and that a simple heuristic allows using the same algorithm successfully for pools with low error as well.
- Proves that there are cases in which the aggressive approach results in significantly better label complexity compared to the mellow approach, and demonstrates experimentally substantial improvements in label complexity for both realizable and low-error settings.

## Limits

The theoretical guarantees are stated for the realizable setting: the pool is separable, with a margin in the analysis; the low-error case is treated by a heuristic without formal guarantees. The experiments also run on non-separable (noisy) data — the MNIST digit pairs projected to 25 dimensions and the W1A data set — where ALuMA is compared to IWAL and the passive soft-SVM, but the paper proves no guarantees for that regime.