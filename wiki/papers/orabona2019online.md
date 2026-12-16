---
type: paper
title: "Online Learning: A Modern Introduction Using Convex Optimization"
authors: [Francesco Orabona]
year: 2019
arxiv: "1912.13213"
aliases: [Orabona 2019]
summary: "A textbook on online learning as regret minimization, covering online gradient descent, online-to-batch conversion, lower bounds, expert advice and the perceptron."
review: draft
---

## What it shows

- Sets up online learning as a game against an adversarial sequence of losses and defines regret with respect to any fixed competitor (Chapter 1 and Section 2.1).
- States projected online gradient descent (Algorithm 1) and proves a regret bound for convex differentiable losses in terms of the diameter `D` of the feasible set and the step sizes (Theorem 2.13); Section 2.2 extends the analysis to subgradients.
- Proves an online-to-batch conversion: for i.i.d. samples, the weighted average of the iterates of any online algorithm has expected excess risk at most the expected regret divided by the total weight (Theorem 3.1).
- States a lower bound: on a bounded closed convex set of diameter `D`, any algorithm suffers regret at least `sqrt(2) L D sqrt(T) / 4` on some sequence of linear losses whose gradients have norm at most `L` (Theorem 5.1).
- Shows that randomization makes learning with expert advice convex, and that exponential weights with step size `sqrt(2 log d)/(L_infty sqrt(T))` has expected regret at most `(sqrt(2)/2) L_infty sqrt(T log d)` when the loss vector has infinity norm at most `L_infty` (Section 6.8).
- Sets up online linear classification as the problem of predicting the sign of an inner product between the input and a weight vector, for a sequence of inputs and labels in $\{-1, 1\}$, and measures an algorithm by its regret against a fixed competitor (Chapter 8).
- States the perceptron algorithm: start from the zero weight vector, predict the class of the sign of the current inner product, and on a mistake add the current input multiplied by its label to the weight vector (Algorithm 2).
- Proves a mistake bound for any sequence whose inputs have norm at most a bound: the number of mistakes minus the cumulative hinge loss of any competitor is bounded by a quantity that depends on the bound on the inputs, the norm of the competitor and that cumulative loss (Theorem 8.2). When some competitor has zero cumulative hinge loss, the number of mistakes is at most the squared bound on the inputs times the squared norm of the smallest such competitor.
- Explains the bound in terms of the margin: the norm of the smallest competitor with zero cumulative hinge loss is inversely proportional to the minimum distance from the points to the separating hyperplane, which the paper calls the margin, so a small margin allows more mistakes (Section 8.2).
- Notes that the perceptron's mistakes do not depend on the scale of the update, that the algorithm does not minimize the family of losses it is compared against (its proof writes it as online subgradient descent on linear losses), and that its convergence proof in the separable case is given in Block (1962) and Novikoff (1963), the cleanest being Novikoff's, though the paper notes that many others proved it before them (Sections 8.2 and 8.3).

## Limits

- The book is an arXiv preprint; the record calls it the final version to be published by Cambridge University Press, version v10 of 2026. The venue and the year of publication are therefore not fixed by the record.
- The perceptron chapter is about online classification with a linear predictor and gives worst-case mistake bounds. It does not analyse the perceptron as a statistical estimator: it gives no generalization bound in terms of a data distribution, no capacity calculation, and no statement about what the algorithm converges to on data that is not separable beyond the regret bound. The book's earlier chapters on online convex optimization, online-to-batch conversion, lower bounds and expert advice are separate from the perceptron chapter.
- The algorithm in the book has no bias term and starts from the zero weight vector; the analysis is for an arbitrary sequence, not for independent samples from a distribution.
- The source writes the weight vector as `x_t` and the input as `z_t`, and this note describes them in words to keep the wiki's letters for the same objects.
