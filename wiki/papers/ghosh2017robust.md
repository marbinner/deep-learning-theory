---
type: paper
title: "Robust Loss Functions under Label Noise for Deep Neural Networks"
authors: [Aritra Ghosh, Himanshu Kumar, P. S. Sastry]
year: 2017
venue: "AAAI Conference on Artificial Intelligence (AAAI 2017)"
arxiv: "1712.09482"
summary: Gives sufficient conditions on a multiclass loss for risk minimization to be tolerant to label noise, and shows that the mean absolute error satisfies them.
review: draft
---

## What it shows

- Defines a symmetric loss as one whose values over the classes sum to the same constant for every input and every classifier, and defines a loss as noise tolerant when its minimizer under noisy labels misclassifies with the same probability as its minimizer under clean labels (Sections 2 and 3). See [[Symmetric loss function]] and [[Noise tolerance of a loss function]].
- Theorem 1: a symmetric loss is noise tolerant under symmetric or uniform label noise when the noise level is below $(k-1)/k$, for $k$ classes, and this does not depend on the data distribution (Theorem 1 and Remark 1). See [[A symmetric loss is noise tolerant under uniform label noise]].
- Theorem 2 extends the result to simple non-uniform noise when the minimum risk is zero, with a bound on the noisy risk otherwise, and Theorem 3 to class-conditional noise under a diagonal-dominance condition (Theorems 2 and 3).
- Shows that the mean absolute error is symmetric, while the categorical cross-entropy and the mean squared error are not, and reports experiments on image and text datasets in which the mean absolute error keeps its accuracy as the noise grows (Sections 3 and 4, Table 2).

## Limits

The theorems are about the minimizer of the risk, not about the parameters that stochastic gradient descent reaches on a finite sample; Theorem 4 adds a consistency statement for empirical risk minimization over a class of finite VC dimension. The experiments are on the datasets and small networks of Table 1, with symmetric noise and with a randomly drawn class-conditional noise matrix that is kept diagonal dominant. The paper does not prove that a deep network trained with a symmetric loss reaches the noise-tolerant minimizer.
