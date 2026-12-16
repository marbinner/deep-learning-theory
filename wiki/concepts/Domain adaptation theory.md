---
type: concept
summary: "Bounds on the error under a new distribution by a divergence between the two distributions and the error of the best joint predictor."
home: "[[Generalization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A classifier trained on a source domain has target error bounded by its source error, a divergence between the source and target input distributions, and the combined error of the best hypothesis for both domains; for a class of finite VC dimension the divergence can be estimated from unlabeled samples of the two domains.

**Domain adaptation theory** studies the error of a predictor on a target distribution when labeled data come from a different source distribution ([[Ben-David et al. 2010]], Section 1). The setting is a pair of domains, each an input distribution together with a labeling function, and the learner has many labeled source examples and little or no labeled target data. The central question of the theory is when and by how much the target error can exceed the source error. [[Ben-David et al. 2010]] answer it for binary classification with a bound in terms of the source error, a classifier-induced divergence estimated from unlabeled data, and the error of the best single hypothesis on both domains. [[mansour2009domain]] give a parallel bound for general losses through a discrepancy distance between the two distributions. This page states those bounds, the conditions under which they hold, and the limits that their assumptions impose.

## Intuition

A classifier fit on the source domain has small error there by construction, but the target domain weighs inputs differently. A shift of the input distribution changes the expected error by at most a term that measures how much the two distributions can disagree on events that a hypothesis in the class can single out ([[Ben-David et al. 2010]], Section 4.1). This is the role of the [[H-divergence|$\mathcal{F}$-divergence]]: it is twice the supremum over the class of the difference between the probability that a hypothesis labels an input one in the two distributions. For a class of finite VC dimension it can be approximated uniformly from finite unlabeled samples, unlike the $L_1$ divergence over all measurable sets ([[Ben-David et al. 2010]], Section 4).

The divergence alone is not enough. If no hypothesis in the class performs well on both domains, a classifier with tiny source error can still have large target error. The bound therefore carries the error of the [[Ideal joint hypothesis|ideal joint hypothesis]], the hypothesis in the class that minimizes the sum of its source and target errors; when that combined error is large, no classifier can do well on both domains and source training need not transfer ([[Ben-David et al. 2010]], Section 4.2). When the ideal joint hypothesis does have small combined error, the source error, the divergence and the combined error jointly control the target error.

[[mansour2009domain]] obtain a related decomposition for a general loss by replacing the classifier-induced divergence with the [[Discrepancy distance|discrepancy distance]], the largest difference in expected loss between two hypotheses of the class across the two distributions. Their bound for a symmetric loss obeying the triangle inequality compares the target error of a hypothesis with the best target hypothesis, its source loss against the best source hypothesis, the discrepancy and the loss between the two best hypotheses. [[mansour2009domain]] compare this bound with an earlier adaptation bound and note that the two are incomparable in general: the bound of Theorem 8 has one error term involving the target function, while the earlier bound has three (Section 4.1).

## The smallest model that shows it

The smallest setting in which the bounds are stated is binary classification on a shared input space with two domains $(\mathcal{D}_0, g_0)$ and $(\mathcal{D}_1, g_1)$: each domain is an input distribution and a labeling function that may be fractional, and a hypothesis maps inputs to two labels ([[Ben-David et al. 2010]], Section 3). The hypothesis class has finite VC dimension, and the learner observes unlabeled samples from both domains and labeled examples only from the source. No assumption relates the two input distributions or their labeling functions beyond whatever the bound measures; the labelings may differ, and the bound accounts for their difference through the ideal joint hypothesis ([[Ben-David et al. 2010]], Section 3).

In this model the first bound of [[Ben-David et al. 2010]], Theorem 1, controls the target error by the source error, the $L_1$ divergence and the smaller expected difference between the two labeling functions. The $L_1$ divergence is too strict for finite-sample estimation and too large for a restricted class, so the main bound replaces it by the divergence of the symmetric-difference class and replaces the labeling difference by the combined error of the best joint hypothesis. For general losses the analogous smallest model has a hypothesis class and an arbitrary loss; if the loss is symmetric and obeys the triangle inequality, [[mansour2009domain]] prove the discrepancy bound without assuming that the labeling functions coincide.

## Formal statement

A domain is a distribution together with a labeling function, and the source and target domains share the input space ([[Ben-David et al. 2010]], Section 3).

![[Source and target domains]]

![[Absolute-difference error on a domain]]

The divergence that bounds how much a hypothesis class can distinguish the two input distributions is defined next ([[Ben-David et al. 2010]], Section 4.1).

![[H-divergence]]

The error of the best single hypothesis on both domains enters the main bound as a benchmark; when it is large, no classifier in the class performs well on both domains, so training only on the source cannot be expected to find a good target hypothesis ([[Ben-David et al. 2010]], Section 4.2).

![[Ideal joint hypothesis]]

The first bound uses the $L_1$ divergence and the difference between the two labeling functions ([[Ben-David et al. 2010]], Section 4).

![[Target error is bounded by source error, L1 divergence and labeling difference]]

The main result of [[Ben-David et al. 2010]] replaces those two terms by the empirical symmetric-difference divergence and the combined error $\omega$ of the ideal joint hypothesis. It holds uniformly over the class with confidence $1-\delta$ for unlabeled samples of equal size $n$ when the class has VC dimension $v$.

![[Target error is bounded by source error, H-divergence and joint error]]

For a general loss, [[mansour2009domain]] define the divergence between the two distributions through the largest difference in expected loss between hypotheses of the class, and prove a bound under a condition on the loss alone.

![[Discrepancy distance]]

![[Target error of a symmetric loss is bounded by discrepancy and best hypotheses]]

The condition used by the second bound is that the loss is symmetric and obeys the triangle inequality ([[mansour2009domain]], Theorem 8); the analogous condition for the first bound is the absolute-difference error on a domain ([[Ben-David et al. 2010]], Section 3).

## Evidence and limits

Both bounds are relative to a benchmark hypothesis. In the bound of [[Ben-David et al. 2010]], Theorem 2, the term $\omega$ is the combined error of the ideal joint hypothesis; when no classifier in the class performs well on both domains, the inequality does not show that source training transfers. The source states this explicitly: when the combined error is large, there is no classifier that does well on both domains, and small combined error is the case relevant to adaptation ([[Ben-David et al. 2010]], Section 4.2). The bound also depends on the VC dimension $v$ and on unlabeled samples of size $n$ from both domains; Section 9 of the source leaves tighter data-dependent estimates of the divergence and algorithms that choose among multiple sources as open problems.

The bound of [[mansour2009domain]], Theorem 8, applies to a loss that is symmetric and obeys the triangle inequality, and compares the target error to the best target hypothesis, the source error of the hypothesis against the best source hypothesis, the discrepancy distance and the cross-domain error between the two best hypotheses. The same paper also gives a pointwise guarantee for regularization algorithms in a reproducing kernel Hilbert space under the section's assumptions that the class contains the target labeling function, that the loss is convex in each argument, a positive-definite bounded kernel, an admissible loss, and agreement of the labeling functions on the source sample, and estimates the discrepancy by Rademacher complexities under a bounded loss or bounded hypotheses ([[mansour2009domain]], Sections 3 and 4.2). For the 0-1 loss the discrepancy coincides with the source's `d_A` distance for `A = H Delta H`, which is half the symmetric-difference divergence $\Delta_{\mathcal{F}\Delta\mathcal{F}}$ of [[H-divergence]] ([[mansour2009domain]], Section 3).

[[Ben-David et al. 2010]] approximate the bound by training a domain classifier to estimate the divergence and evaluate it on sentiment classification over Amazon review domains (Section 7); the approximation is described in the source as a lower bound on the empirical symmetric-difference divergence (Section 7.2). [[mansour2009domain]] report preliminary experiments on shifted Gaussians with ridge regression, and give algorithms that minimize empirical discrepancy for the 0-1 loss, in one dimension, and for the square loss with bounded linear hypotheses (Sections 5 and 6). The main bound of [[Ben-David et al. 2010]], Theorem 2, is for binary classification with the absolute-difference error and a class of finite VC dimension, and the bounds assume independent samples from each domain; the theory does not derive the divergence from a model of how the shift arose.

## Relation to other ideas

[[Distribution shift]] is the more general phenomenon of a mismatch between training and test data. The special case of [[Covariate shift]] keeps the conditional distribution of the label given the input fixed while moving the input distribution, and the theory on that page computes the exact test error in a linear model. Domain adaptation theory does not require the two labeling functions to agree: it allows them to differ and charges their difference to the ideal joint hypothesis. This is one of two ways in which [[Ben-David et al. 2010]] say their work differs from covariate shift, the other being that their divergence can be estimated from finite unlabeled samples (Section 2).

[[Out-of-distribution generalization]] studies predictors that must work under shifts of a spurious correlation across environments and bounds worst-case risk over a set of environments. The bounds here are for one source and one target domain and are stated for a fixed hypothesis class, with the target distribution known only through unlabeled samples. [[Transfer learning risk]] and [[Fine-tuning theory]] concern the transfer of a learned representation or pretrained model to a new task, a different setting from the two-domain classification bound stated on this page; the discrepancy bound of [[mansour2009domain]] instead compares hypotheses on the same input space under different distributions.

> [!open]
> Whether the divergence admits estimates tighter than those given by VC dimension, and how to choose a combination of several source domains that minimizes the resulting bound, are open in [[Ben-David et al. 2010]], Section 9. The bounds of this page are for a fixed hypothesis class and are stated for a single source and target domain.
