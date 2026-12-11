---
type: paper
title: "A statistical model for tensor PCA"
authors: [Andrea Montanari, Emile Richard]
year: 2014
venue: "Neural Information Processing Systems (NIPS) 2014"
arxiv: "1411.1076"
summary: Introduces the spiked tensor model and shows that the spike is recoverable from a constant signal-to-noise ratio with unbounded computation, while unfolding, power iteration and message passing need a ratio that grows with the dimension.
review: draft
---

## What it shows

The paper introduces the **spiked tensor model**: an observed $k$-th order tensor $T = \beta (v^\star)^{\otimes k} + Z$, with $v^\star$ an unknown unit vector and $Z$ a symmetric Gaussian noise tensor whose entries have variance of order $1/d$, and it asks for which signal-to-noise ratio $\beta$ the vector $v^\star$ can be recovered. It writes the dimension `n`.

- Proves that no estimator recovers the spike when the signal-to-noise ratio is at most the square root of $k/10$: every estimator has expected loss at least $1/32$ (Theorem 1).
- Proves that the maximum likelihood estimator, the maximizer of the inner product of the tensor with the $k$-th power of a unit vector, recovers it when the ratio is at least the limiting operator norm $\mu_k$ of the noise tensor, with a loss of order $\mu_k/\beta$ and probability at least one minus an exponentially small term in the dimension (Theorem 2 and Lemma 2.1). The information-theoretic threshold is therefore a constant in the dimension, and $\mu_k = \sqrt{k\log k}(1+o_k(1))$ for large $k$.
- Proves that tensor unfolding — matrix PCA on the matricization of the tensor, taken as square as possible — recovers the vectorized planted tensor when the ratio is at least a constant times $\sqrt{k}$ times $d^{\gamma}$, with $\gamma = (\lceil k/2\rceil - 1)/2$, and gives a loss bound of order $k d^{2\gamma}/\beta^2$ (Theorem 4). For $k = 3$ this is a ratio of order $d^{1/2}$, while the paper argues heuristically that the sharp threshold of unfolding is $d^{(k-2)/4}$, that is $d^{1/4}$ for $k = 3$ (Section 3).
- Establishes the same sharp threshold for even $k$ under asymmetric noise: below a constant fraction of $d^{(k-2)/4}$ the top right singular vector is orthogonal to the vectorized signal, which the source derives from random matrix theory (Section 3.2), and above it the loss of the recursive unfolding estimate tends to zero (Theorem 5).
- Proves that tensor power iteration converges once the ratio exceeds a multiple of the operator norm of the noise tensor and the initialization correlates with the spike (Theorem 6). With a uniformly random initialization this requires a ratio of order $d^{(k-1)/2}$, which the paper's heuristic argument lowers to $d^{(k-2)/2}$ (Section 4.1).
- Shows that approximate message passing fails for every bounded ratio, and characterizes the amount of side information about $v^\star$ that makes the iterative algorithms converge (Section 5).

> [!notation]
> - $T$ — the observed tensor of the spiked tensor model.
> - $\beta$ — the signal-to-noise ratio.
> - $v^\star$ — the planted unit vector.
> - $Z$ — the symmetric Gaussian noise tensor.
> - $\mu_k$ — the limiting operator norm of the noise tensor of order $k$.
> - $\gamma$ — the exponent $(\lceil k/2\rceil - 1)/2$ at which tensor unfolding is proved to succeed.

## Limits

- The gap between the constant threshold of the maximum likelihood estimator and the growing threshold of the polynomial-time algorithms is not proved to be a limitation of all polynomial-time algorithms: the paper writes that it is "possibly related to a fundamental limitation of computationally tractable estimators for this problem", and its lower bounds are for the specific algorithms it analyses.
- The sharp threshold $d^{(k-2)/4}$ for unfolding is proved only for even $k$ under asymmetric noise (Theorem 5); for the symmetric noise of the model it is a conjecture, stated in Section 3.2 and Section 4.2.
- The analysis is asymptotic in the dimension: the theorems hold for $d$ large enough, with constants that are not made explicit, and the model has no sample size in the usual sense.
