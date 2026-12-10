---
type: paper
title: "Risk and parameter convergence of logistic regression"
authors: [Ziwei Ji, Matus Telgarsky]
year: 2019
venue: Proceedings of the Thirty-Second Conference on Learning Theory (COLT 2019), PMLR 99:1772-1798, under the title "The implicit bias of gradient descent on nonseparable data"
arxiv: "1803.07300"
summary: Shows that gradient descent on logistic regression follows a ray whose direction is the maximum-margin predictor of a maximal linearly separable subset of the data, separable or not.
review: draft
---

## What it shows

- The data determines a maximal linearly separable subset and its maximum-margin predictor, and the remaining data determine a bounded optimum over a subspace.
- Gradient descent on the logistic or exponential loss from the zero initialization, with inputs of norm at most one, follows a ray in the direction of that predictor: the normalized iterates converge to it at a rate logarithmic in the number of steps, and the projection onto the subspace converges to the bounded optimum.
- In the separable case this is the maximum-margin classifier, and the $O(\log\log t/\log t)$ rate holds for every separable dataset; for almost every dataset the source of [[soudry2018implicit]] improves it to $O(1/\log t)$.
- The risk converges at rate $O((\log t)^2/t)$ for a constant step size, and at $O((\log t)^2/\sqrt{t})$ for step size $1/\sqrt{t+1}$.

## Limits

The analysis is for logistic regression: a linear predictor, the logistic or exponential loss, and step sizes that the theorem names. The paper does not treat a general network.
