---
type: paper
title: "Convergence of Gradient Descent on Separable Data"
authors: [Mor Shpigel Nacson, Jason D. Lee, Suriya Gunasekar, Pedro Henrique Pamplona Savarese, Nathan Srebro, Daniel Soudry]
year: 2019
venue: Proceedings of the Twenty-Second International Conference on Artificial Intelligence and Statistics, PMLR 89:3420-3428
arxiv: "1803.01905"
summary: Studies which tails of the loss make gradient descent converge to the maximum-margin separator on separable data, and how the rate depends on the tail and the step size.
review: draft
---

## What it shows

- For analytic, strictly monotone losses with a super-polynomial, asymptotically convex and non-oscillatory tail (Assumption 1), gradient descent with any bounded sequence of step sizes on a linear network of any depth, for almost all linearly separable datasets and almost all initializations, converges in direction to the $L_2$ maximum-margin separator, under the conditions that the iterates minimize the loss, converge in direction to a separator with positive margin, and that their gradients converge in direction.
- For a power-law tail the limit need not be the maximum-margin separator: the paper works out two data points and a loss that decreases like the inverse of the margin beyond a margin of one, and the ratio of the two weights tends to a constant that differs from the ratio in the maximum-margin vector.
- Among super-polynomial tails, the exponential tail gives the optimal rate of margin convergence with a fixed step size, $O(1/\log t)$; a heavier tail is no faster.
- For the exponential loss, normalized gradient descent with step size $1/\sqrt{t+1}$ converges at rate $\log(t)/\sqrt{t}$.

## Limits

The non-convergence example is a computation in the limit of the learning rate going to zero, for two data points and one loss. The paper does not claim that every polynomial-tail loss fails on every dataset.
