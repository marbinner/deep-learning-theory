---
type: paper
title: "Information-theoretic analysis of generalization capability of learning algorithms"
authors: [Aolin Xu, Maxim Raginsky]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1705.07809"
summary: "Bounds the expected generalization error of a learning algorithm by the mutual information between its training set and its output, with a high-probability version and an application to the Gibbs algorithm."
review: draft
---

## What it shows

- Bounds the expected generalization error of any learning algorithm by the mutual information between the training sample and the output hypothesis, by the square root of that information times twice the squared sub-Gaussian parameter of the loss over the sample size, when the loss on one example is sub-Gaussian for every hypothesis (Theorem 1, Eq. (10)).
- Recovers and extends the bound of Russo and Zou, which uses the mutual information between the output and the vector of empirical risks of all hypotheses, and shows that this vector carries at most as much information about the output as the whole sample does, so that Theorem 1 follows from Theorem 2 (Theorem 2, Eq. (13)).
- Turns the expected bound into a high-probability statement: a sample complexity polynomial in the inverse accuracy and logarithmic in the inverse confidence suffices when the input-output information is bounded (Theorem 3, Corollary 1), and bounds the expected absolute generalization error by the same information (Theorem 4).
- Shows that regularizing the empirical risk by the divergence of the algorithm from a prior gives the Gibbs algorithm, whose input-output mutual information is at most twice its inverse temperature, so that its generalization error is at most that inverse temperature over twice the sample size for a loss in the unit interval (Theorem 5, Eq. (28)).
- Applies the bound to a countable hypothesis space through the entropy of the output, and to a two-stage empirical cover for binary classification, where the conditional information is bounded by the VC dimension through Sauer's lemma (Sections 4.1 and 4.2).

## Limits

- The bound is on the expected generalization error over the draw of the sample and the randomness of the algorithm; the high-probability version is stated separately and needs a stronger sample complexity.
- Every statement assumes the loss on one example is sub-Gaussian under the data distribution for every hypothesis, which excludes losses with heavy tails; the paper notes that a bounded loss satisfies it.
- The bound is vacuous when the input-output mutual information is infinite, as it can be for a deterministic algorithm on continuous data whose output has a continuous distribution; the paper does not address that case.
