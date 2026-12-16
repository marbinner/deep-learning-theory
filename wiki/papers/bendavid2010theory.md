---
type: paper
title: "A theory of learning from different domains"
aliases: ["Ben-David et al. 2010"]
authors: [Shai Ben-David, John Blitzer, Koby Crammer, Alex Kulesza, Fernando Pereira, Jennifer Wortman Vaughan]
year: 2010
venue: "Machine Learning 79, 151-175"
doi: 10.1007/s10994-009-5152-4
summary: Bounds a classifier's target error by its source error, the domain divergence and the best joint hypothesis's error, and bounds training on combined source and target data.
review: draft
---

## What it shows

- Section 3 defines a domain as an input distribution and a labeling function, and the error of a hypothesis as its expected absolute difference from the labeling function, which may take fractional values in `[0, 1]`.
- Section 4.1, Definition 1: the `H`-divergence `d_H(D, D') = 2 sup_{h in H} |Pr_D[I(h)] - Pr_{D'}[I(h)]|`, and Lemma 1 bounds its empirical estimate for a class of finite VC dimension.
- Section 4.2, Definitions 2 and 3: the ideal joint hypothesis minimizes the sum of the two domain errors, with combined error `lambda`; the symmetric difference class `H Delta H` contains the disagreements of two hypotheses.
- Section 4.2, Theorem 2: for a class of VC dimension `d` and unlabeled samples of size `m'` from both domains, with probability at least `1 - delta` every hypothesis `h` has target error at most its source error plus half the empirical symmetric-difference divergence, a finite-sample term and `lambda`.
- Section 4, Theorem 1: an earlier bound replaces the classifier-induced divergence by the `L1` divergence and the error of the best joint hypothesis by the smaller expected difference of the two labeling functions.
- Section 5, Theorem 3: a learner that minimizes a convex combination of empirical source and target error has a target-error bound with a sample-complexity term, an empirical divergence and a factor `(1 - alpha)`; Section 6 gives the mixing weight that minimizes the bound.
- Section 7 approximates the bound and applies it to sentiment classification over Amazon review domains.

## Limits

- The bounds are for binary classification with the absolute-difference error and a hypothesis class of finite VC dimension.
- The bound of Theorem 2 is relative to the combined error of the ideal joint hypothesis: when no hypothesis performs well on both domains, the bound does not show that source training transfers.
- The experiments approximate the divergence by a domain classifier, which the paper describes as a lower bound on the empirical symmetric-difference divergence (Section 7.2).
- Section 9 lists two open problems: whether the divergence admits tighter data-dependent bounds than VC dimension gives, and algorithms that choose a combination of multiple sources to minimize the bound.
