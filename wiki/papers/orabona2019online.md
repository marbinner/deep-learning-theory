---
type: paper
title: "Online Learning: A Modern Introduction Using Convex Optimization"
authors: [Francesco Orabona]
year: 2019
arxiv: "1912.13213"
summary: A book on online learning as regret minimization, whose chapter on online linear classification states the perceptron algorithm, a mistake bound in the separable case, and a regret bound against a competitor's hinge loss otherwise.
review: draft
---

## What it shows

- Sets up online linear classification as the problem of predicting the sign of an inner product between the input and a weight vector, for a sequence of inputs and labels in $\{-1, 1\}$, and measures an algorithm by its regret against a fixed competitor (Chapter 8).
- States the perceptron algorithm: start from the zero weight vector, predict the class of the sign of the current inner product, and on a mistake add the current input multiplied by its label to the weight vector (Algorithm 2).
- Proves a mistake bound for any sequence whose inputs have norm at most a bound: the number of mistakes minus the cumulative hinge loss of any competitor is bounded by a quantity that depends on the bound on the inputs, the norm of the competitor and that cumulative loss (Theorem 8.2). When some competitor has zero cumulative hinge loss, the number of mistakes is at most the squared bound on the inputs times the squared norm of the smallest such competitor.
- Explains the bound in terms of the margin: the norm of the smallest competitor with zero cumulative hinge loss is inversely proportional to the minimum distance from the points to the separating hyperplane, which the paper calls the margin, so a small margin allows more mistakes (Section 8.2).
- Notes that the perceptron's mistakes do not depend on the scale of the update, that the algorithm does not minimize the family of losses it is compared against (its proof writes it as online subgradient descent on linear losses), and that its convergence proof in the separable case is given in Block (1962) and Novikoff (1963), the cleanest being Novikoff's, though the paper notes that many others proved it before them (Sections 8.2 and 8.3).

## Limits

- The book is a preprint of a final version to be published by Cambridge University Press; the version read is v10 of 2026 on arXiv. The venue and the year of publication are therefore not fixed by the record.
- The chapter is about online classification with a linear predictor and gives worst-case mistake bounds. It does not analyse the perceptron as a statistical estimator: it gives no generalization bound in terms of a data distribution, no capacity calculation, and no statement about what the algorithm converges to on data that is not separable beyond the regret bound. The book has a chapter on online-to-batch conversion, which this page does not use and does not describe.
- The algorithm in the book has no bias term and starts from the zero weight vector; the analysis is for an arbitrary sequence, not for independent samples from a distribution.
- The source writes the weight vector as `x_t` and the input as `z_t`, and this note describes them in words to keep the wiki's letters for the same objects.
