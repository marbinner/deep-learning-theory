---
type: paper
title: "Nonparametric regression using deep neural networks with ReLU activation function"
authors: [Johannes Schmidt-Hieber]
year: 2020
venue: "Annals of Statistics 48 (4), 1875–1897; with Rejoinder 1916–1921"
arxiv: "1708.06633"
doi: 10.1214/19-AOS1875
summary: Proves that a deep ReLU network estimator with few active parameters attains the minimax rate, up to log factors, for targets that are compositions of low-dimensional smooth functions, and that wavelet estimators cannot.
review: draft
---

## What it shows

- Upper bound (Theorem 1, with Corollary 1): an estimator that takes values in the class of ReLU networks with all parameters bounded by one and at most a fixed number of active parameters, and that nearly minimizes the empirical least-squares risk, has prediction error at most the compositional rate of the target class times the depth times a squared logarithm of the sample size; with the depth of the order of the logarithm of the sample size this is the compositional rate times a cubed logarithm.
- Oracle inequality (Theorem 2): the risk of any estimator in the class is, up to constants and a remainder term, bounded by the best approximation error in the class plus the gap between its empirical risk and the minimum over the class.
- Minimax lower bound (Theorem 3): no estimator achieves, uniformly over the compositional class, a rate better than a constant times the compositional rate, when the input design has a Lebesgue density bounded above and below and the numbers of active variables of the composition satisfy the source's nesting condition.
- Examples (Section 4): additive models, generalized additive models and sparse tensor decompositions are instances of the compositional class, with rates that do not carry the input dimension.
- Suboptimality of wavelet estimators (Theorem 4): on a single-index target that is a Hölder-smooth function of the sum of the coordinates, every wavelet series estimator has worst-case risk at least of a polynomial order that carries the dimension, which is polynomially slower than the network rate.

## Limits

The upper bounds are for estimators whose empirical risk is close to the minimum over the class; they say nothing about whether stochastic gradient descent reaches such a point, and the source discusses the link to the loss landscape only as a heuristic. The bounds are non-asymptotic but the constants are not optimized, and the source notes that deep learning outperforms other methods only at large sample sizes. The lower bound holds for designs with a bounded density and for the regime in which no deeper layer adds dimensions; outside it the minimax rate is not known and another composition can give a faster rate. The network is fully connected with ReLU activation and scalar output; convolutional, recurrent and residual networks are outside the analysis, and the target is a regression function, not a classifier.