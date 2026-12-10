---
type: paper
title: "Tightening Mutual Information-Based Bounds on Generalization Error"
authors: [Yuheng Bu, Shaofeng Zou, Venugopal V. Veeravalli]
year: 2020
venue: "IEEE Journal on Selected Areas in Information Theory, vol. 1, no. 1, pp. 121--130"
arxiv: "1901.04609"
doi: 10.1109/JSAIT.2020.2991139
summary: "Bounds the generalization error by the mutual information between each training example and the output, shows this is never worse than the whole-sample bound, and applies it where that bound is infinite."
review: draft
---

## What it shows

- States a decoupling estimate that assumes a bound on the cumulant generating function of the loss at an independent pair of hypothesis and example, rather than for every hypothesis, and derives from it a generalization bound in terms of the individual sample mutual informations (Theorem 1, Theorem 2).
- Shows that for a sub-Gaussian loss the bound is the average over the examples of the square root of twice the squared parameter times the information of that example about the output, and that it is always no worse than the bound in terms of the information between the whole sample and the output, by the chain rule for mutual information and Jensen's inequality (Proposition 1, Proposition 2).
- Gives two learning problems whose input-output mutual information is infinite while the individual-sample information is finite and computable: estimating the mean of a Gaussian vector by empirical risk minimization, and a Gaussian process indexed by a direction on the circle (Section 4).
- Bounds the generalization error of stochastic gradient Langevin dynamics by the individual-sample information, and reports that the bound is tighter by a factor of the square root of the logarithm of the sample size than the one from the sample-output information under a without-replacement sampling scheme (Section 5, Proposition 3).
- Reports an empirical estimate of the bound for logistic regression, using a nearest-neighbour mutual information estimator, and compares it with the measured generalization error (Section 6).

## Limits

- The bound is in expectation over the sample and the randomness of the algorithm; the paper does not derive high-probability bounds from the individual-sample information.
- The examples in Section 4 are simple models, and the paper reports that for estimating the mean the bound decays as the inverse square root of the sample size while the true generalization error decays as its inverse.
- The empirical estimate in Section 6 needs many independent training runs and a mutual information estimator whose error grows with the dimension of the weights and of one example.
