---
type: paper
title: "Fundamental limits of weak recovery with applications to phase retrieval"
authors: [Marco Mondelli, Andrea Montanari]
year: 2019
venue: Foundations of Computational Mathematics 19(3), 703–773
arxiv: "1708.05932"
doi: 10.1007/s10208-018-9395-y
summary: Proves an information-theoretic lower bound on the number of Gaussian measurements needed for weak recovery in a generalized linear model, and shows that in real phase retrieval it is one half per dimension, matched by a spectral estimator.
review: draft
---

## What it shows

- For a generalized linear model with Gaussian sensing vectors, gives an information-theoretic threshold on the number of measurements per dimension: below it, the minimum mean-square error of every estimator equals the variance of the trivial estimator that ignores the data (Theorem 1 in the complex case, Theorem 3 in the real case).
- For real phase retrieval, with measurements that are the squared projection of the signal on Gaussian sensing vectors plus Gaussian noise, proves that the threshold tends to one half as the noise vanishes, so below one half measurement per dimension no estimator can weakly recover the signal (Remark 1, Eq. (40)–(41)).
- Gives a matching spectral estimator: above one half measurement per dimension, the principal eigenvector of a weighted empirical covariance matrix is positively correlated with the signal as the noise vanishes (Remark 2, Eq. (47)–(49)).
- Shows that the spectral threshold is optimal among spectral methods, and compares it with the threshold of message passing (Section 6).

## Limits

- The lower bound is for Gaussian sensing vectors and for a signal uniform on the sphere; the upper bound drops the uniformity of the signal but keeps Gaussian sensing vectors.
- Weak recovery means a positive correlation with the signal, not exact recovery; the paper is explicit that it is a weaker requirement than solving the problem.
- The phase retrieval thresholds are stated in the limit of vanishing noise, taken after the limit in which the number of measurements and the dimension go to infinity.
- The lower bound is information-theoretic and says nothing about which algorithms run in polynomial time.
